use crate::ast;
use crate::collections::HashMap;
use crate::collections::HashSet;
use crate::executable;
use crate::validation::diagnostics::DiagnosticData;
use crate::validation::diagnostics::VariableUsagePosition;
use crate::validation::value::validate_unique_input_object_fields;
use crate::validation::value::value_of_correct_type;
use crate::validation::value::VariablePosition;
use crate::validation::DepthCounter;
use crate::validation::DepthGuard;
use crate::validation::DiagnosticList;
use crate::validation::RecursionLimitError;
use crate::validation::SourceSpan;
use crate::ExecutableDocument;
use crate::Name;
use crate::Node;
use std::collections::hash_map::Entry;

pub(crate) fn validate_variable_definitions(
    diagnostics: &mut DiagnosticList,
    schema: Option<&crate::Schema>,
    variables: &[Node<ast::VariableDefinition>],
) {
    let mut seen: HashMap<Name, &Node<ast::VariableDefinition>> = HashMap::default();
    for variable in variables.iter() {
        super::directive::validate_directives(
            diagnostics,
            schema,
            variable.directives.iter(),
            ast::DirectiveLocation::VariableDefinition,
            // let's assume that variable definitions cannot reference other
            // variables and provide them as arguments to directives
            Default::default(),
        );

        if let Some(schema) = &schema {
            let ty = &variable.ty;
            let type_definition = schema.types.get(ty.inner_named_type());

            match type_definition {
                Some(type_definition) if type_definition.is_input_type() => {
                    if let Some(default) = &variable.default_value {
                        // Default values are "const", not allowed to refer to other variables:
                        let var_defs_in_scope = &[];
                        validate_unique_input_object_fields(diagnostics, default);
                        let position = VariablePosition {
                            position: VariableUsagePosition::VariableDefault(variable.name.clone()),
                            ty,
                            default_value: None,
                        };
                        value_of_correct_type(
                            diagnostics,
                            schema,
                            default,
                            var_defs_in_scope,
                            position,
                        );
                    }
                }
                Some(type_definition) => {
                    diagnostics.push(
                        variable.location(),
                        DiagnosticData::VariableInputType {
                            name: variable.name.clone(),
                            ty: ty.clone(),
                            describe_type: type_definition.describe(),
                        },
                    );
                }
                None => diagnostics.push(
                    variable.location(),
                    DiagnosticData::UndefinedDefinition {
                        name: ty.inner_named_type().clone(),
                    },
                ),
            }
        }

        match seen.entry(variable.name.clone()) {
            Entry::Occupied(original) => {
                let original_definition = original.get().location();
                let redefined_definition = variable.location();
                diagnostics.push(
                    redefined_definition,
                    DiagnosticData::UniqueVariable {
                        name: variable.name.clone(),
                        original_definition,
                        redefined_definition,
                    },
                );
            }
            Entry::Vacant(entry) => {
                entry.insert(variable);
            }
        }
    }
}

/// Call a function for every selection that is reachable from the given selection set.
///
/// This includes fields, fragment spreads, and inline fragments. For fragments, both the spread
/// and the fragment's nested selections are reported. For fields, nested selections are also
/// reported.
///
/// Named fragments are "deduplicated": only visited once even if spread multiple times *in
/// different locations*. This is only appropriate for certain kinds of validations, so reuser beware.
pub(super) fn walk_selections_with_deduped_fragments<'doc>(
    document: &'doc ExecutableDocument,
    selections: &'doc executable::SelectionSet,
    mut f: impl FnMut(&'doc executable::Selection),
) -> Result<(), RecursionLimitError> {
    fn walk_selections_inner<'doc>(
        document: &'doc ExecutableDocument,
        selection_set: &'doc executable::SelectionSet,
        seen: &mut HashSet<&'doc Name>,
        mut guard: DepthGuard<'_>,
        f: &mut dyn FnMut(&'doc executable::Selection),
    ) -> Result<(), RecursionLimitError> {
        for selection in &selection_set.selections {
            f(selection);
            match selection {
                executable::Selection::Field(field) => {
                    if let Some(selection_set) = &field.selection_set {
                        walk_selections_inner(
                            document,
                            selection_set,
                            seen,
                            guard.increment()?,
                            f,
                        )?;
                    }
                }
                executable::Selection::FragmentSpread(fragment) => {
                    let new = seen.insert(&fragment.fragment_name);
                    if !new {
                        continue;
                    }

                    if let Some(fragment_definition) =
                        document.fragments.get(&fragment.fragment_name)
                    {
                        walk_selections_inner(
                            document,
                            &fragment_definition.selection_set,
                            seen,
                            guard.increment()?,
                            f,
                        )?;
                    }
                }
                executable::Selection::InlineFragment(fragment) => {
                    walk_selections_inner(
                        document,
                        &fragment.selection_set,
                        seen,
                        guard.increment()?,
                        f,
                    )?;
                }
            }
        }
        Ok(())
    }

    // This has a much higher limit than comparable recursive walks, like the one in
    // `validate_fragment_cycles`, despite doing similar work. This is because this limit
    // was introduced later and should not break (reasonable) existing queries that are
    // under that pre-existing limit. Luckily the existing limit was very conservative.
    let mut depth = DepthCounter::new().with_limit(500);
    walk_selections_inner(
        document,
        selections,
        &mut HashSet::default(),
        depth.guard(),
        &mut f,
    )
}

pub(crate) fn variables_in_value(
    value: &Node<ast::Value>,
) -> impl Iterator<Item = (&Name, Option<SourceSpan>)> + '_ {
    let mut value_stack = vec![value];
    std::iter::from_fn(move || {
        while let Some(value) = value_stack.pop() {
            match &**value {
                ast::Value::Variable(variable) => return Some((variable, value.location())),
                ast::Value::List(list) => value_stack.extend(list.iter().rev()),
                ast::Value::Object(fields) => {
                    value_stack.extend(fields.iter().rev().map(|(_, value)| value))
                }
                _ => (),
            }
        }
        None
    })
}

/// Implements the All Variable Uses Defined validation for every variable in `value`.
/// https://spec.graphql.org/September2026/#sec-All-Variable-Uses-Defined
pub(crate) fn validate_variable_uses_defined(
    diagnostics: &mut DiagnosticList,
    value: &Node<ast::Value>,
    var_defs: &[Node<ast::VariableDefinition>],
) {
    for (name, location) in variables_in_value(value) {
        if !var_defs.iter().any(|def| def.name == *name) {
            diagnostics.push(
                location,
                DiagnosticData::UndefinedVariable { name: name.clone() },
            );
        }
    }
}

fn variables_in_arguments(args: &[Node<ast::Argument>]) -> impl Iterator<Item = &Name> + '_ {
    args.iter()
        .flat_map(|arg| variables_in_value(&arg.value))
        .map(|(name, _)| name)
}

fn variables_in_directives(
    directives: &[Node<ast::Directive>],
) -> impl Iterator<Item = &Name> + '_ {
    directives
        .iter()
        .flat_map(|directive| variables_in_arguments(&directive.arguments))
}

// TODO add test:
// should NOT report a unused variable warning
// query ($var1: Boolean!, $var2: Boolean!) {
//   a: field (arg: $var1)
//   a: field (arg: $var2)
// }
pub(crate) fn validate_unused_variables(
    diagnostics: &mut DiagnosticList,
    document: &ExecutableDocument,
    operation: &executable::Operation,
) {
    // Start off by considering all variables unused: names are removed from this as we find them.
    let mut unused_vars: HashMap<_, _> = operation
        .variables
        .iter()
        .map(|var| {
            (
                &var.name,
                SourceSpan::recompose(var.location(), var.name.location()),
            )
        })
        .collect();

    // You're allowed to do `query($var: Int!) @dir(arg: $var) {}`
    for used in variables_in_directives(&operation.directives) {
        unused_vars.remove(used);
    }

    let walked =
        walk_selections_with_deduped_fragments(document, &operation.selection_set, |selection| {
            match selection {
                executable::Selection::Field(field) => {
                    for used in variables_in_directives(&field.directives) {
                        unused_vars.remove(used);
                    }
                    for used in variables_in_arguments(&field.arguments) {
                        unused_vars.remove(used);
                    }
                }
                executable::Selection::FragmentSpread(fragment) => {
                    if let Some(fragment_def) = document.fragments.get(&fragment.fragment_name) {
                        for used in variables_in_directives(&fragment_def.directives) {
                            unused_vars.remove(used);
                        }
                    }
                    for used in variables_in_directives(&fragment.directives) {
                        unused_vars.remove(used);
                    }
                }
                executable::Selection::InlineFragment(fragment) => {
                    for used in variables_in_directives(&fragment.directives) {
                        unused_vars.remove(used);
                    }
                }
            }
        });
    if walked.is_err() {
        diagnostics.push(None, DiagnosticData::RecursionError {});
        return;
    }

    for (unused_var, location) in unused_vars {
        diagnostics.push(
            location,
            DiagnosticData::UnusedVariable {
                name: unused_var.clone(),
            },
        )
    }
}

pub(crate) fn validate_variable_usage(
    diagnostics: &mut DiagnosticList,
    location: Option<SourceSpan>,
    var_def: &Node<ast::VariableDefinition>,
    var_usage: &VariablePosition<'_>,
) {
    if !is_variable_usage_allowed(var_def, var_usage) {
        diagnostics.push(
            location,
            DiagnosticData::DisallowedVariableUsage {
                variable: var_def.name.clone(),
                variable_type: (*var_def.ty).clone(),
                variable_location: var_def.location(),
                position: var_usage.position.clone(),
                position_type: (**var_usage.ty).clone(),
            },
        );
    }
}

fn is_variable_usage_allowed(
    variable_def: &ast::VariableDefinition,
    variable_usage: &VariablePosition<'_>,
) -> bool {
    // 1. Let variable_ty be the expected type of variable_def.
    let variable_ty = &variable_def.ty;
    // 2. Let location_ty be the expected type of the Argument,
    // ObjectField, or ListValue entry where variableUsage is
    // located.
    let location_ty = variable_usage.ty;
    // 3. if location_ty is a non-null type AND variable_ty is
    // NOT a non-null type:
    if location_ty.is_non_null() && !variable_ty.is_non_null() {
        // 3.a. let hasNonNullVariableDefaultValue be true
        // if a default value exists for variableDefinition
        // and is not the value null.
        let has_non_null_default_value = variable_def
            .default_value
            .as_ref()
            .is_some_and(|default| !default.is_null());
        // 3.b. Let hasLocationDefaultValue be true if a default
        // value exists for the Argument or ObjectField where
        // variableUsage is located.
        let has_location_default_value = variable_usage.default_value.is_some();
        // 3.c. If hasNonNullVariableDefaultValue is NOT true
        // AND hasLocationDefaultValue is NOT true, return
        // false.
        if !has_non_null_default_value && !has_location_default_value {
            return false;
        }

        // 3.d. Let nullable_location_ty be the unwrapped
        // nullable type of location_ty.
        return variable_ty.is_assignable_to(&location_ty.as_ref().clone().nullable());
    }

    variable_ty.is_assignable_to(location_ty)
}
