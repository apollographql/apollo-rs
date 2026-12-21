//! Checks input object default value cycle validation against a direct port of
//! the spec's
//! [`InputObjectDefaultValueHasCycle()`](https://spec.graphql.org/September2026/#InputObjectDefaultValueHasCycle()).
//! The compiler computes the same result with a different algorithm, so this
//! guards against the two drifting apart.

use apollo_compiler::Schema;
use proptest::prelude::*;

#[derive(Debug, Clone)]
enum FieldType {
    Scalar,
    Named(usize),
    List(usize),
}

impl FieldType {
    fn input_object(&self) -> Option<usize> {
        match self {
            FieldType::Scalar => None,
            FieldType::Named(index) | FieldType::List(index) => Some(*index),
        }
    }
}

#[derive(Debug, Clone)]
enum Shape {
    Null,
    Object(Vec<Option<Shape>>),
    List(Vec<Shape>),
}

#[derive(Debug, Clone)]
enum Value {
    Null,
    Int,
    Object(Vec<(usize, Value)>),
    List(Vec<Value>),
}

#[derive(Debug, Clone)]
struct Field {
    ty: FieldType,
    default: Option<Value>,
}

#[derive(Debug, Clone)]
struct InputObject {
    fields: Vec<Field>,
}

fn shape() -> impl Strategy<Value = Shape> {
    Just(Shape::Null).prop_recursive(3, 12, 3, |inner| {
        prop_oneof![
            prop::collection::vec(prop::option::of(inner.clone()), 0..=3).prop_map(Shape::Object),
            prop::collection::vec(inner, 0..=2).prop_map(Shape::List),
        ]
    })
}

fn input_objects() -> impl Strategy<Value = Vec<InputObject>> {
    (1..=5usize)
        .prop_flat_map(|count| {
            let field_type = prop_oneof![
                Just(FieldType::Scalar),
                (0..count).prop_map(FieldType::Named),
                (0..count).prop_map(FieldType::List),
            ];
            let field = (field_type, prop::option::of(shape()));
            prop::collection::vec(prop::collection::vec(field, 1..=3), count)
        })
        .prop_map(|types| {
            let field_types: Vec<Vec<FieldType>> = types
                .iter()
                .map(|fields| fields.iter().map(|(ty, _)| ty.clone()).collect())
                .collect();
            types
                .into_iter()
                .map(|fields| InputObject {
                    fields: fields
                        .into_iter()
                        .map(|(ty, default)| Field {
                            default: default.map(|shape| fit(&field_types, &ty, &shape)),
                            ty,
                        })
                        .collect(),
                })
                .collect()
        })
}

fn fit(types: &[Vec<FieldType>], ty: &FieldType, shape: &Shape) -> Value {
    match (ty, shape) {
        (_, Shape::Null) => Value::Null,
        (FieldType::Scalar, _) => Value::Int,
        (FieldType::List(index), Shape::List(items)) => Value::List(
            items
                .iter()
                .map(|item| fit(types, &FieldType::Named(*index), item))
                .collect(),
        ),
        (FieldType::Named(_), Shape::List(_)) => Value::Null,
        (FieldType::Named(index) | FieldType::List(index), Shape::Object(provided)) => {
            Value::Object(
                types[*index]
                    .iter()
                    .zip(provided)
                    .enumerate()
                    .filter_map(|(field_index, (field_type, shape))| {
                        Some((field_index, fit(types, field_type, shape.as_ref()?)))
                    })
                    .collect(),
            )
        }
    }
}

fn value_to_sdl(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Int => "1".to_string(),
        Value::Object(fields) => {
            let fields: Vec<_> = fields
                .iter()
                .map(|(index, value)| format!("f{index}: {}", value_to_sdl(value)))
                .collect();
            format!("{{{}}}", fields.join(", "))
        }
        Value::List(items) => {
            let items: Vec<_> = items.iter().map(value_to_sdl).collect();
            format!("[{}]", items.join(", "))
        }
    }
}

fn to_sdl(types: &[InputObject]) -> String {
    let mut sdl = String::from("type Query { f: Int }\n");
    for (index, ty) in types.iter().enumerate() {
        sdl.push_str(&format!("input T{index} {{"));
        for (field_index, field) in ty.fields.iter().enumerate() {
            let field_type = match field.ty {
                FieldType::Scalar => "Int".to_string(),
                FieldType::Named(target) => format!("T{target}"),
                FieldType::List(target) => format!("[T{target}]"),
            };
            sdl.push_str(&format!(" f{field_index}: {field_type}"));
            if let Some(default) = &field.default {
                sdl.push_str(&format!(" = {}", value_to_sdl(default)));
            }
        }
        sdl.push_str(" }\n");
    }
    sdl
}

fn input_object_default_value_has_cycle(
    types: &[InputObject],
    input_object: usize,
    default_value: Option<&Value>,
    visited_fields: &[(usize, usize)],
) -> bool {
    let empty = Value::Object(Vec::new());
    match default_value.unwrap_or(&empty) {
        Value::List(items) => items.iter().any(|item| {
            input_object_default_value_has_cycle(types, input_object, Some(item), visited_fields)
        }),
        Value::Object(default_value) => (0..types[input_object].fields.len()).any(|field| {
            input_field_default_value_has_cycle(
                types,
                (input_object, field),
                default_value,
                visited_fields,
            )
        }),
        Value::Null | Value::Int => false,
    }
}

fn input_field_default_value_has_cycle(
    types: &[InputObject],
    field: (usize, usize),
    default_value: &[(usize, Value)],
    visited_fields: &[(usize, usize)],
) -> bool {
    let (input_object, field_index) = field;
    let field_definition = &types[input_object].fields[field_index];
    let Some(named_field_type) = field_definition.ty.input_object() else {
        return false;
    };
    let provided = default_value
        .iter()
        .find(|(index, _)| *index == field_index);
    if let Some((_, field_default_value)) = provided {
        return input_object_default_value_has_cycle(
            types,
            named_field_type,
            Some(field_default_value),
            visited_fields,
        );
    }
    let Some(field_default_value) = &field_definition.default else {
        return false;
    };
    if visited_fields.contains(&field) {
        return true;
    }
    let mut next_visited_fields = visited_fields.to_vec();
    next_visited_fields.push(field);
    input_object_default_value_has_cycle(
        types,
        named_field_type,
        Some(field_default_value),
        &next_visited_fields,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    #[test]
    fn matches_spec_algorithm(types in input_objects()) {
        let sdl = to_sdl(&types);
        let errors = match Schema::parse_and_validate(&sdl, "schema.graphql") {
            Ok(_) => String::new(),
            Err(with_errors) => with_errors.errors.to_string(),
        };
        for index in 0..types.len() {
            let expected = input_object_default_value_has_cycle(&types, index, None, &[]);
            let reported = errors.contains(&format!(
                "`T{index}` input object has default values that form a cycle"
            ));
            prop_assert_eq!(reported, expected, "T{} in:\n{}\nerrors:\n{}", index, sdl, errors);
        }
    }
}

fn default_value_chain(size: usize, last: &str) -> String {
    let mut sdl = String::from("type Query { field(arg: T0): Int }\n");
    for index in 0..size {
        let next = index + 1;
        sdl.push_str(&format!("input T{index} {{ next: T{next} = {{}} }}\n"));
    }
    sdl.push_str(&format!("input T{size} {{ {last} }}\n"));
    sdl
}

#[test]
fn long_default_value_chains_are_checked_without_recursion() {
    let chain = default_value_chain(5000, "x: Int");
    Schema::parse_and_validate(chain, "chain.graphql").expect("chain ends without a cycle");

    let chain = default_value_chain(5000, "next: T4000 = {}");
    let errors = Schema::builder()
        .diagnostic_limit(usize::MAX)
        .parse(chain, "chain.graphql")
        .build_and_validate()
        .expect_err("chain ends in a cycle")
        .errors;
    assert_eq!(errors.len(), 5001);
}
