use crate::ast;
use crate::collections::HashMap;
use crate::collections::HashSet;
use crate::coordinate::TypeAttributeCoordinate;
use crate::parser::SourceSpan;
use crate::schema::validation::BuiltInScalars;
use crate::schema::ExtendedType;
use crate::schema::InputObjectType;
use crate::validation::diagnostics::DiagnosticData;
use crate::validation::diagnostics::VariableUsagePosition;
use crate::validation::value::value_of_correct_type;
use crate::validation::value::VariablePosition;
use crate::validation::DiagnosticList;
use crate::Name;
use crate::Node;

/// Finds the input objects for which no finite value can be constructed.
///
/// These are exactly the input objects for which `InputObjectHasUnbreakableCycle()`
/// returns true. The spec's depth-first search has to backtrack through every
/// field of every @oneOf, which is exponential in the length of the chain. This
/// instead propagates constructibility from the input objects that need nothing
/// else, visiting each field once.
pub(crate) fn unconstructible_input_objects(schema: &crate::Schema) -> HashSet<Name> {
    let mut remaining = HashMap::default();
    let mut dependents: HashMap<&Name, Vec<&Name>> = HashMap::default();
    let mut ready = Vec::new();

    for input_object in schema.types.values().filter_map(|ty| match ty {
        ExtendedType::InputObject(def) => Some(def),
        _ => None,
    }) {
        let (required, count) = required_input_objects(schema, input_object);
        for field_type in required {
            dependents
                .entry(field_type)
                .or_default()
                .push(&input_object.name);
        }
        if count == 0 {
            ready.push(&input_object.name);
        } else {
            remaining.insert(&input_object.name, count);
        }
    }

    while let Some(name) = ready.pop() {
        for &dependent in dependents.get(name).into_iter().flatten() {
            // Input objects leave `remaining` once they are constructible.
            let Some(count) = remaining.get_mut(dependent) else {
                continue;
            };
            *count -= 1;
            if *count == 0 {
                remaining.remove(dependent);
                ready.push(dependent);
            }
        }
    }
    remaining.into_keys().cloned().collect()
}

/// Returns the input objects that `input_object`'s fields depend on, and how
/// many of them must become constructible before `input_object` is.
///
/// A regular input object needs every non-null input object field. A @oneOf
/// only needs one field, and needs nothing if any field already has a value
/// without another input object.
fn required_input_objects<'a>(
    schema: &crate::Schema,
    input_object: &'a InputObjectType,
) -> (Vec<&'a Name>, usize) {
    let is_one_of = input_object.is_one_of();
    let mut required = Vec::new();
    // An empty @oneOf is reported separately as an empty input object.
    let mut has_escape = input_object.fields.is_empty();
    for field in input_object.fields.values() {
        if !is_one_of && !field.ty.is_non_null() {
            continue;
        }
        match unbreakable_field_type(schema, field) {
            Some(field_type) => required.push(field_type),
            None => has_escape = true,
        }
    }
    let count = if !is_one_of {
        required.len()
    } else if has_escape {
        0
    } else {
        1
    };
    (required, count)
}

/// Returns the input object a field requires a value of, if any. Lists can
/// always be empty, and scalars and enums always have a value, so neither can
/// be part of a cycle.
fn unbreakable_field_type<'a>(
    schema: &crate::Schema,
    field: &'a ast::InputValueDefinition,
) -> Option<&'a Name> {
    let (ast::Type::Named(name) | ast::Type::NonNullNamed(name)) = &*field.ty else {
        return None;
    };
    schema.get_input_object(name).map(|_| name)
}

/// Follows fields into non-constructible input objects until one repeats, to
/// show why `input_object` cannot be constructed. The trace is ordered from the
/// field that closes the cycle back to the field on `input_object`.
fn unbreakable_cycle_trace(
    schema: &crate::Schema,
    unconstructible: &HashSet<Name>,
    input_object: &InputObjectType,
) -> Vec<Node<ast::InputValueDefinition>> {
    let leads_to_cycle = |field: &&Node<ast::InputValueDefinition>| {
        unbreakable_field_type(schema, field).is_some_and(|name| unconstructible.contains(name))
    };
    let mut seen = HashSet::default();
    seen.insert(input_object.name.clone());
    let mut trace = Vec::new();
    let mut current = input_object;
    loop {
        let mut fields = current.fields.values();
        let next = if current.is_one_of() {
            fields.rfind(leads_to_cycle)
        } else {
            fields.find(|field| field.ty.is_non_null() && leads_to_cycle(field))
        };
        let Some(field) = next else { break };
        trace.push(field.clone());
        let name = field.ty.inner_named_type();
        if !seen.insert(name.clone()) {
            break;
        }
        let Some(next_object) = schema.get_input_object(name) else {
            break;
        };
        current = next_object;
    }
    trace.reverse();
    trace
}

#[derive(Clone, Copy)]
struct DefaultedField<'a> {
    owner: &'a InputObjectType,
    field: &'a Node<ast::InputValueDefinition>,
    field_type: &'a InputObjectType,
    default: &'a Node<ast::Value>,
}

impl<'a> DefaultedField<'a> {
    fn new(
        schema: &'a crate::Schema,
        owner: &'a InputObjectType,
        field: &'a Node<ast::InputValueDefinition>,
    ) -> Option<Self> {
        Some(Self {
            owner,
            field,
            field_type: schema.get_input_object(field.ty.inner_named_type())?,
            default: field.default_value.as_ref()?,
        })
    }

    fn key(&self) -> (&'a Name, &'a Name) {
        (&self.owner.name, &self.field.name)
    }

    fn coordinate(&self) -> TypeAttributeCoordinate {
        TypeAttributeCoordinate {
            ty: self.owner.name.clone(),
            attribute: self.field.name.clone(),
        }
    }

    fn omitted_defaults(&self, schema: &'a crate::Schema) -> OmittedDefaults<'a> {
        OmittedDefaults {
            schema,
            pending: vec![(self.field_type, self.default)],
            object: None,
        }
    }
}

struct OmittedDefaults<'a> {
    schema: &'a crate::Schema,
    pending: Vec<(&'a InputObjectType, &'a Node<ast::Value>)>,
    object: Option<(&'a InputObjectType, HashSet<&'a Name>, usize)>,
}

impl<'a> OmittedDefaults<'a> {
    fn enter_object(
        &mut self,
        input_object: &'a InputObjectType,
        provided: &'a [(Name, Node<ast::Value>)],
    ) {
        let mut provided_names = HashSet::default();
        for (name, value) in provided {
            if !provided_names.insert(name) {
                continue;
            }
            let field_type = input_object
                .fields
                .get(name)
                .and_then(|field| self.schema.get_input_object(field.ty.inner_named_type()));
            if let Some(field_type) = field_type {
                self.pending.push((field_type, value));
            }
        }
        self.object = Some((input_object, provided_names, 0));
    }

    fn next_in_object(&mut self) -> Option<DefaultedField<'a>> {
        let (input_object, provided_names, index) = self.object.as_mut()?;
        while let Some((name, field)) = input_object.fields.get_index(*index) {
            *index += 1;
            if provided_names.contains(name) {
                continue;
            }
            if let Some(omitted) = DefaultedField::new(self.schema, input_object, field) {
                return Some(omitted);
            }
        }
        self.object = None;
        None
    }
}

impl<'a> Iterator for OmittedDefaults<'a> {
    type Item = DefaultedField<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(omitted) = self.next_in_object() {
                return Some(omitted);
            }
            let (input_object, value) = self.pending.pop()?;
            match &**value {
                ast::Value::List(items) => self
                    .pending
                    .extend(items.iter().map(|item| (input_object, item))),
                ast::Value::Object(provided) => self.enter_object(input_object, provided),
                _ => {}
            }
        }
    }
}

#[derive(Clone, Copy)]
enum DefaultSearch {
    InProgress,
    Finished,
}

type FieldKey<'a> = (&'a Name, &'a Name);

fn fields_leading_to_default_value_cycle<'a>(
    schema: &'a crate::Schema,
    roots: impl Iterator<Item = DefaultedField<'a>>,
) -> HashMap<FieldKey<'a>, DefaultedField<'a>> {
    let mut search = HashMap::default();
    let mut toward_cycle = HashMap::default();
    for root in roots {
        if search.contains_key(&root.key()) {
            continue;
        }
        search.insert(root.key(), DefaultSearch::InProgress);
        let mut path = vec![(root, root.omitted_defaults(schema))];
        while let Some((field, omitted)) = path.last_mut() {
            let field = *field;
            let Some(next) = omitted.next() else {
                search.insert(field.key(), DefaultSearch::Finished);
                path.pop();
                if let Some((parent, _)) = path.last() {
                    if toward_cycle.contains_key(&field.key()) {
                        toward_cycle.entry(parent.key()).or_insert(field);
                    }
                }
                continue;
            };
            match search.get(&next.key()) {
                None => {
                    search.insert(next.key(), DefaultSearch::InProgress);
                    path.push((next, next.omitted_defaults(schema)));
                }
                Some(DefaultSearch::InProgress) => {
                    toward_cycle.entry(field.key()).or_insert(next);
                }
                Some(DefaultSearch::Finished) => {
                    if toward_cycle.contains_key(&next.key()) {
                        toward_cycle.entry(field.key()).or_insert(next);
                    }
                }
            }
        }
    }
    toward_cycle
}

const MAX_DEFAULT_VALUE_CYCLE_TRACE: usize = 16;

fn default_value_cycle_trace<'a>(
    toward_cycle: &HashMap<FieldKey<'a>, DefaultedField<'a>>,
    first: DefaultedField<'a>,
) -> Vec<(TypeAttributeCoordinate, Option<SourceSpan>)> {
    let mut seen = HashSet::default();
    let mut trace = Vec::new();
    let mut current = Some(first);
    while let Some(field) = current {
        trace.push((field.coordinate(), field.default.location()));
        if !seen.insert(field.key()) || trace.len() > MAX_DEFAULT_VALUE_CYCLE_TRACE {
            break;
        }
        current = toward_cycle.get(&field.key()).copied();
    }
    trace
}

/// Reports the input objects that have default values forming a cycle.
///
/// These are exactly the input objects for which
/// [`InputObjectDefaultValueHasCycle()`](https://spec.graphql.org/September2026/#InputObjectDefaultValueHasCycle())
/// returns true. The spec's search starts over from every input object and
/// recurses through each default value. This instead searches the graph where
/// a field with a default value leads to every such field that its default
/// value omits, visiting each field once and keeping its own stack.
pub(crate) fn validate_input_object_default_value_cycles(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
) {
    let defaulted_fields = || {
        schema
            .types
            .values()
            .filter_map(|ty| match ty {
                ExtendedType::InputObject(def) => Some(def),
                _ => None,
            })
            .map(|input_object| {
                let fields = input_object.fields.values();
                let fields =
                    fields.filter_map(|field| DefaultedField::new(schema, input_object, field));
                (input_object, fields)
            })
    };
    let roots = defaulted_fields().flat_map(|(_, fields)| fields);
    let toward_cycle = fields_leading_to_default_value_cycle(schema, roots);
    for (input_object, mut fields) in defaulted_fields() {
        let Some(first) = fields.find(|field| toward_cycle.contains_key(&field.key())) else {
            continue;
        };
        diagnostics.push(
            input_object.location(),
            DiagnosticData::InputObjectDefaultValueCycle {
                name: input_object.name.clone(),
                trace: default_value_cycle_trace(&toward_cycle, first),
            },
        );
    }
}

pub(crate) fn validate_input_object_definition(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    built_in_scalars: &mut BuiltInScalars,
    unconstructible_input_objects: &HashSet<Name>,
    input_object: &Node<InputObjectType>,
) {
    super::directive::validate_directives(
        diagnostics,
        Some(schema),
        input_object.directives.iter(),
        ast::DirectiveLocation::InputObject,
        // input objects don't use variables
        Default::default(),
    );

    if unconstructible_input_objects.contains(&input_object.name) {
        diagnostics.push(
            input_object.location(),
            DiagnosticData::RecursiveInputObjectDefinition {
                name: input_object.name.clone(),
                trace: unbreakable_cycle_trace(schema, unconstructible_input_objects, input_object),
            },
        );
    }

    // @oneOf must not be provided by an input object type extension.
    // https://spec.graphql.org/September2026/#sec-Input-Object-Extensions
    for directive in &input_object.directives.0 {
        if directive.name == "oneOf" {
            if let Some(ext_id) = directive.extension_id() {
                diagnostics.push(
                    directive.location(),
                    DiagnosticData::OneOfDirectiveOnExtension {
                        type_name: input_object.name.clone(),
                        extension_location: ext_id.location(),
                    },
                );
            }
        }
    }

    // @oneOf input objects: all fields must be nullable and must not have default values.
    // https://spec.graphql.org/September2026/#sec-OneOf-Input-Objects
    if input_object.is_one_of() {
        for (field_name, field) in &input_object.fields {
            if field.ty.is_non_null() {
                diagnostics.push(
                    field.location(),
                    DiagnosticData::OneOfInputObjectFieldNonNull {
                        coordinate: TypeAttributeCoordinate {
                            ty: input_object.name.clone(),
                            attribute: field_name.clone(),
                        },
                        definition_location: field.location(),
                    },
                );
            }
            if field.default_value.is_some() {
                let default_location = field.default_value.as_ref().and_then(|v| v.location());
                diagnostics.push(
                    field.location(),
                    DiagnosticData::UnsupportedDefault {
                        coordinate: TypeAttributeCoordinate {
                            ty: input_object.name.clone(),
                            attribute: field_name.clone(),
                        },
                        default_location,
                    },
                );
            }
        }
    }

    // Fields in an Input Object Definition must be unique
    //
    // Returns Unique Definition error.
    let fields: Vec<_> = input_object.fields.values().cloned().collect();
    validate_input_value_definitions(
        diagnostics,
        schema,
        built_in_scalars,
        &fields,
        ast::DirectiveLocation::InputFieldDefinition,
        "an input object field",
    );

    // validate there is at least one input value on the input object type
    // https://spec.graphql.org/September2026/#sec-Input-Objects.Type-Validation
    if input_object.fields.is_empty() {
        diagnostics.push(
            input_object.location(),
            DiagnosticData::EmptyInputValueSet {
                type_name: input_object.name.clone(),
                type_location: input_object.location(),
                extensions_locations: input_object
                    .extensions()
                    .iter()
                    .map(|ext| ext.location())
                    .collect(),
            },
        );
    }
}

pub(crate) fn validate_argument_definitions(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    built_in_scalars: &mut BuiltInScalars,
    input_values: &[Node<ast::InputValueDefinition>],
    directive_location: ast::DirectiveLocation,
) {
    validate_input_value_definitions(
        diagnostics,
        schema,
        built_in_scalars,
        input_values,
        directive_location,
        "an argument",
    );

    let mut seen: HashMap<Name, &Node<ast::InputValueDefinition>> = HashMap::default();
    for input_value in input_values {
        let name = &input_value.name;
        if let Some(prev_value) = seen.get(name) {
            let (original_definition, redefined_definition) =
                (prev_value.location(), input_value.location());

            diagnostics.push(
                original_definition,
                DiagnosticData::UniqueInputValue {
                    name: name.clone(),
                    original_definition,
                    redefined_definition,
                },
            );
        } else {
            seen.insert(name.clone(), input_value);
        }
    }
}

pub(crate) fn validate_input_value_definitions(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    built_in_scalars: &mut BuiltInScalars,
    input_values: &[Node<ast::InputValueDefinition>],
    directive_location: ast::DirectiveLocation,
    describe: &'static str,
) {
    for input_value in input_values {
        crate::schema::validation::validate_type_system_name(
            diagnostics,
            &input_value.name,
            describe,
        );
        super::directive::validate_directives(
            diagnostics,
            Some(schema),
            input_value.directives.iter(),
            directive_location,
            Default::default(), // No variables in an input value definition
        );
        // https://spec.graphql.org/September2026/#sec--deprecated
        // > The @deprecated directive must not appear on required (non-null
        // > without a default) arguments or input object field definitions.
        if input_value.ty.is_non_null() && input_value.default_value.is_none() {
            if let Some(deprecated) = input_value.directives.get("deprecated") {
                diagnostics.push(
                    deprecated.location(),
                    DiagnosticData::DeprecatedRequiredInputValue {
                        name: input_value.name.clone(),
                        describe,
                        definition_location: input_value.location(),
                    },
                );
            }
        }
        // Input values must only contain input types.
        let loc = input_value.location();
        let named_type = input_value.ty.inner_named_type();
        let is_built_in = built_in_scalars.record_type_ref(schema, named_type);
        if let Some(field_ty) = schema.types.get(named_type) {
            if !field_ty.is_input_type() {
                diagnostics.push(
                    loc,
                    DiagnosticData::InputType {
                        name: input_value.name.clone(),
                        describe_type: field_ty.describe(),
                        type_location: input_value.ty.location(),
                    },
                );
            }
            if schema.validate_default_values {
                if let Some(default) = &input_value.default_value {
                    let var_defs = &[];
                    let position = VariablePosition {
                        position: VariableUsagePosition::InputField(input_value.name.clone()),
                        ty: &input_value.ty,
                        default_value: None,
                    };
                    value_of_correct_type(diagnostics, schema, default, var_defs, position);
                }
            }
        } else if is_built_in {
            // `validate_schema()` will insert the missing definition
        } else {
            let loc = named_type.location();
            diagnostics.push(
                loc,
                DiagnosticData::UndefinedDefinition {
                    name: named_type.clone(),
                },
            );
        }
    }
}
