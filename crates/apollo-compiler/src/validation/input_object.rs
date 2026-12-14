use crate::ast;
use crate::collections::HashMap;
use crate::collections::IndexSet;
use crate::schema::validation::BuiltInScalars;
use crate::schema::ExtendedType;
use crate::schema::InputObjectType;
use crate::validation::diagnostics::DiagnosticData;
use crate::validation::CycleError;
use crate::validation::DiagnosticList;
use crate::validation::RecursionGuard;
use crate::validation::RecursionStack;
use crate::Name;
use crate::Node;
use std::collections::VecDeque;

// Implements [Circular References](https://spec.graphql.org/October2021/#sec-Input-Objects.Circular-References)
// part of the input object validation spec.
struct FindRecursiveInputValue<'a> {
    schema: &'a crate::Schema,
    explored: HashMap<Name, usize>,
}

impl FindRecursiveInputValue<'_> {
    fn input_value_definition(
        &mut self,
        seen: &mut RecursionGuard<'_>,
        def: &Node<ast::InputValueDefinition>,
    ) -> Result<(), CycleError<ast::InputValueDefinition>> {
        match &*def.ty {
            // NonNull type followed by Named type is the one that's not allowed
            // to be cyclical, so this is only case we care about.
            //
            // Everything else may be a cyclical input value.
            ast::Type::NonNullNamed(name) => {
                let depth = seen.len();
                if self
                    .explored
                    .get(name)
                    .is_some_and(|&explored_depth| depth <= explored_depth)
                {
                    return Ok(());
                }
                if !seen.contains(name) {
                    if let Some(object_def) = self.schema.get_input_object(name) {
                        self.input_object_definition(seen.push(name)?, object_def)
                            .map_err(|err| err.trace(def))?;
                        self.explored.insert(name.clone(), depth);
                    }
                } else if seen.first() == Some(name) {
                    return Err(CycleError::Recursed(vec![def.clone()]));
                }

                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn input_object_definition(
        &mut self,
        mut seen: RecursionGuard<'_>,
        input_object: &InputObjectType,
    ) -> Result<(), CycleError<ast::InputValueDefinition>> {
        for input_value in input_object.fields.values() {
            self.input_value_definition(&mut seen, input_value)?;
        }

        Ok(())
    }

    fn check(
        schema: &crate::Schema,
        input_object: &InputObjectType,
    ) -> Result<(), CycleError<ast::InputValueDefinition>> {
        let mut recursion_stack = RecursionStack::with_root(input_object.name.clone());
        FindRecursiveInputValue {
            schema,
            explored: HashMap::default(),
        }
        .input_object_definition(recursion_stack.guard(), input_object)
    }
}

pub(crate) fn validate_input_object_definition(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    built_in_scalars: &mut BuiltInScalars,
    input_object: &Node<InputObjectType>,
) {
    super::directive::validate_directives(
        diagnostics,
        Some(schema),
        input_object.directives.iter_ast(),
        ast::DirectiveLocation::InputObject,
        // input objects don't use variables
        Default::default(),
    );

    match FindRecursiveInputValue::check(schema, input_object) {
        Ok(_) => {}
        Err(CycleError::Recursed(trace)) => diagnostics.push(
            input_object.location(),
            DiagnosticData::RecursiveInputObjectDefinition {
                name: input_object.name.clone(),
                trace,
            },
        ),
        Err(CycleError::Limit(_)) => {
            diagnostics.push(
                input_object.location(),
                DiagnosticData::DeeplyNestedType {
                    name: input_object.name.clone(),
                    describe_type: "input object",
                },
            );
        }
    }

    // Fields in an Input Object Definition must be unique
    //
    // Returns Unique Definition error.
    let fields: Vec<_> = input_object
        .fields
        .values()
        .map(|c| c.node.clone())
        .collect();
    validate_input_value_definitions(
        diagnostics,
        schema,
        built_in_scalars,
        &fields,
        ast::DirectiveLocation::InputFieldDefinition,
        "an input object field",
    );

    // validate there is at least one input value on the input object type
    // https://spec.graphql.org/draft/#sel-HAHhBXDBABAB5BvgD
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

/// Validates GraphQL Section 3.10 Input Objects — Type Validation Rule 4:
/// no input object field default value may reference itself cyclically through
/// omitted nested fields during input coercion.
pub(crate) fn validate_input_object_default_cycles(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
) {
    struct DefaultFieldNode<'a> {
        type_name: &'a Name,
        field_name: &'a Name,
        field_def: &'a Node<ast::InputValueDefinition>,
    }

    let mut nodes: Vec<DefaultFieldNode<'_>> = Vec::new();
    let mut node_index: HashMap<(&Name, &Name), usize> = HashMap::default();

    for (type_name, ty) in &schema.types {
        if let ExtendedType::InputObject(input_obj) = ty {
            for (field_name, field_def) in &input_obj.fields {
                if field_def.default_value.is_some() {
                    let idx = nodes.len();
                    nodes.push(DefaultFieldNode {
                        type_name,
                        field_name,
                        field_def: &field_def.node,
                    });
                    node_index.insert((type_name, field_name), idx);
                }
            }
        }
    }

    if nodes.is_empty() {
        return;
    }

    // Build directed dependency graph: edge u -> v means coercing u's literal
    // default value requires expanding v's default value (because v is omitted).
    let mut adj: Vec<Vec<usize>> = Vec::with_capacity(nodes.len());
    for node in &nodes {
        let mut deps = IndexSet::default();
        if let Some(default_value) = &node.field_def.default_value {
            collect_default_dependencies(
                schema,
                &node_index,
                &node.field_def.ty,
                default_value,
                &mut deps,
                0,
            );
        }
        adj.push(deps.into_iter().collect());
    }

    // Find all nodes belonging to at least one cycle via iterative Tarjan SCC (O(V + E)).
    let scc_of = tarjan_sccs(&adj);
    let mut scc_sizes = vec![0usize; nodes.len()];
    for &scc in &scc_of {
        scc_sizes[scc] += 1;
    }

    for (u, node) in nodes.iter().enumerate() {
        let in_cycle = scc_sizes[scc_of[u]] > 1 || adj[u].contains(&u);
        if !in_cycle {
            continue;
        }
        let trace_indices = shortest_cycle_from(u, &adj, &scc_of);
        let trace = trace_indices
            .into_iter()
            .map(|idx| nodes[idx].field_def.clone())
            .collect();
        let loc = node
            .field_def
            .default_value
            .as_ref()
            .and_then(|v| v.location())
            .or_else(|| node.field_def.location());
        diagnostics.push(
            loc,
            DiagnosticData::RecursiveInputObjectFieldDefault {
                name: node.type_name.clone(),
                field: node.field_name.clone(),
                trace,
            },
        );
    }
}

const MAX_DEFAULT_AST_DEPTH: usize = 512;

fn collect_default_dependencies<'a>(
    schema: &'a crate::Schema,
    node_index: &HashMap<(&'a Name, &'a Name), usize>,
    ty: &ast::Type,
    value: &Node<ast::Value>,
    deps: &mut IndexSet<usize>,
    depth: usize,
) {
    if depth >= MAX_DEFAULT_AST_DEPTH || value.is_null() {
        return;
    }
    match ty {
        ast::Type::List(inner) | ast::Type::NonNullList(inner) => {
            if let Some(items) = value.as_list() {
                for item in items {
                    collect_default_dependencies(schema, node_index, inner, item, deps, depth + 1);
                }
            } else {
                // Singleton-to-list coercion expands the single value as a list element.
                collect_default_dependencies(schema, node_index, inner, value, deps, depth + 1);
            }
        }
        ast::Type::Named(ty_name) | ast::Type::NonNullNamed(ty_name) => {
            let Some(input_obj) = schema.get_input_object(ty_name) else {
                return;
            };
            let Some(entries) = value.as_object() else {
                return;
            };
            for (sub_name, sub_def) in &input_obj.fields {
                let mut provided = false;
                for (entry_key, entry_val) in entries {
                    if entry_key == sub_name {
                        provided = true;
                        collect_default_dependencies(
                            schema,
                            node_index,
                            &sub_def.ty,
                            entry_val,
                            deps,
                            depth + 1,
                        );
                    }
                }
                if !provided {
                    if let Some(&target) = node_index.get(&(&input_obj.name, sub_name)) {
                        deps.insert(target);
                    }
                }
            }
        }
    }
}

/// Iterative Tarjan's strongly connected components algorithm.
/// Returns `scc_id` per vertex in `0..adj.len()`.
fn tarjan_sccs(adj: &[Vec<usize>]) -> Vec<usize> {
    let n = adj.len();
    let mut index_counter = 0usize;
    let mut indices = vec![usize::MAX; n];
    let mut lowlink = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut tarjan_stack: Vec<usize> = Vec::new();
    let mut scc_of = vec![0usize; n];
    let mut scc_count = 0usize;

    // Explicit DFS stack of (vertex, next_neighbor_index) to avoid recursion stack overflow.
    let mut call_stack: Vec<(usize, usize)> = Vec::new();

    for start in 0..n {
        if indices[start] != usize::MAX {
            continue;
        }
        indices[start] = index_counter;
        lowlink[start] = index_counter;
        index_counter += 1;
        tarjan_stack.push(start);
        on_stack[start] = true;
        call_stack.push((start, 0));

        while let Some((v, next_edge)) = call_stack.last_mut() {
            let v = *v;
            if *next_edge < adj[v].len() {
                let w = adj[v][*next_edge];
                *next_edge += 1;
                if indices[w] == usize::MAX {
                    indices[w] = index_counter;
                    lowlink[w] = index_counter;
                    index_counter += 1;
                    tarjan_stack.push(w);
                    on_stack[w] = true;
                    call_stack.push((w, 0));
                } else if on_stack[w] && indices[w] < lowlink[v] {
                    lowlink[v] = indices[w];
                }
            } else {
                call_stack.pop();
                if let Some(&(parent, _)) = call_stack.last() {
                    if lowlink[v] < lowlink[parent] {
                        lowlink[parent] = lowlink[v];
                    }
                }
                if lowlink[v] == indices[v] {
                    while let Some(w) = tarjan_stack.pop() {
                        on_stack[w] = false;
                        scc_of[w] = scc_count;
                        if w == v {
                            break;
                        }
                    }
                    scc_count += 1;
                }
            }
        }
    }

    scc_of
}

/// Finds a shortest cycle starting and ending at `start` (excluding the repeated `start`
/// at the end, starting with `start` itself) restricted to `start`'s SCC.
fn shortest_cycle_from(start: usize, adj: &[Vec<usize>], scc_of: &[usize]) -> Vec<usize> {
    if adj[start].contains(&start) {
        return vec![start];
    }
    let target_scc = scc_of[start];
    let mut parent: Vec<Option<usize>> = vec![None; adj.len()];
    let mut visited = vec![false; adj.len()];
    let mut queue = VecDeque::new();

    for &next in &adj[start] {
        if scc_of[next] == target_scc && !visited[next] {
            visited[next] = true;
            parent[next] = Some(start);
            queue.push_back(next);
        }
    }

    while let Some(v) = queue.pop_front() {
        for &w in &adj[v] {
            if w == start {
                let mut path = vec![v];
                let mut cur = v;
                while let Some(p) = parent[cur] {
                    path.push(p);
                    if p == start {
                        break;
                    }
                    cur = p;
                }
                path.reverse();
                return path;
            }
            if scc_of[w] == target_scc && !visited[w] {
                visited[w] = true;
                parent[w] = Some(v);
                queue.push_back(w);
            }
        }
    }

    vec![start]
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
            // TODO: Validate default values in apollo-compiler 2.0
            // https://github.com/apollographql/apollo-rs/issues/928
            //
            // if let Some(default) = &input_value.default_value {
            //     let var_defs = &[];
            //     value_of_correct_type(diagnostics, schema, &input_value.ty, default, var_defs);
            // }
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
