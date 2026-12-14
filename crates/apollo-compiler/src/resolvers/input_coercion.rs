use crate::ast::Type;
use crate::ast::Value;
use crate::collections::HashMap;
use crate::executable::Field;
use crate::executable::Operation;
use crate::parser::SourceMap;
use crate::parser::SourceSpan;
use crate::resolvers::execution::ExecutionContext;
use crate::resolvers::execution::LinkedPath;
use crate::resolvers::execution::PropagateNull;
use crate::response::GraphQLError;
use crate::response::JsonMap;
use crate::response::JsonValue;
use crate::schema::ExtendedType;
use crate::schema::FieldDefinition;
use crate::validation::SuspectedValidationBug;
use crate::validation::Valid;
use crate::Name;
use crate::Node;
use crate::Schema;

/// The maximum integer safely representable as an IEEE 754 double-precision float.
const MAX_SAFE_INT: i64 = (1_i64 << 53) - 1;

#[derive(Debug, Clone)]
pub(crate) enum InputCoercionError {
    SuspectedValidationBug(SuspectedValidationBug),
    // TODO: split into more structured variants?
    ValueError {
        message: String,
        location: Option<SourceSpan>,
    },
}

// Documented in `src/request.rs`
pub(crate) fn coerce_variable_values(
    schema: &Valid<Schema>,
    operation: &Operation,
    values: &JsonMap,
) -> Result<Valid<JsonMap>, InputCoercionError> {
    let mut coerced_values = JsonMap::new();
    let mut active_defaults = Vec::new();
    for variable_def in &operation.variables {
        let name = variable_def.name.as_str();
        if let Some((key, value)) = values.get_key_value(name) {
            let value = coerce_variable_value_inner(
                schema,
                &format_args!("variable {name}"),
                &variable_def.ty,
                value,
                &mut active_defaults,
            )?;
            coerced_values.insert(key.clone(), value);
        } else if let Some(default) = &variable_def.default_value {
            let description = format_args!("default value of variable {name}");
            let value = graphql_value_to_json(&description, default)?;
            let value = coerce_variable_value_inner(
                schema,
                &description,
                &variable_def.ty,
                &value,
                &mut active_defaults,
            )?;
            coerced_values.insert(name, value);
        } else if variable_def.ty.is_non_null() {
            return Err(InputCoercionError::ValueError {
                message: format!("missing value for non-null variable '{name}'"),
                location: variable_def.location(),
            });
        } else {
            // Nullable variable with no provided value nor explicit default.
            // Spec says nothing for this case, but for the similar case in input objects:
            //
            // > there is a semantic difference between the explicitly provided value null
            // > versus having not provided a value
        }
    }
    Ok(Valid(coerced_values))
}

fn coerce_variable_value_inner<'a>(
    schema: &'a Valid<Schema>,
    description: &std::fmt::Arguments<'_>,
    ty: &'a Type,
    value: &JsonValue,
    active_defaults: &mut Vec<(&'a Name, &'a Name)>,
) -> Result<JsonValue, InputCoercionError> {
    if value.is_null() {
        if ty.is_non_null() {
            return Err(InputCoercionError::ValueError {
                message: format!("null value for {description} of non-null type {ty}"),
                location: None,
            });
        } else {
            return Ok(JsonValue::Null);
        }
    }
    let ty_name = match ty {
        Type::List(inner) | Type::NonNullList(inner) => {
            // https://spec.graphql.org/October2021/#sec-List.Input-Coercion
            return value
                .as_array()
                .map(Vec::as_slice)
                // If not an array, treat the value as an array of size one:
                .unwrap_or(std::slice::from_ref(value))
                .iter()
                .map(|item| {
                    coerce_variable_value_inner(schema, description, inner, item, active_defaults)
                })
                .collect();
        }
        Type::Named(ty_name) | Type::NonNullNamed(ty_name) => ty_name,
    };
    let Some(ty_def) = schema.types.get(ty_name) else {
        Err(SuspectedValidationBug {
            message: format!("undefined type {ty_name} for {description}"),
            location: ty_name.location(),
        })?
    };
    match ty_def {
        ExtendedType::Object(_) | ExtendedType::Interface(_) | ExtendedType::Union(_) => {
            Err(SuspectedValidationBug {
                message: format!("non-input type {ty_name} for {description}."),
                location: ty_name.location(),
            })?
        }
        ExtendedType::Scalar(_) => match ty_name.as_str() {
            "Int" => {
                // https://spec.graphql.org/October2021/#sec-Int.Input-Coercion
                if value
                    .as_i64()
                    .is_some_and(|value| i32::try_from(value).is_ok())
                {
                    return Ok(value.clone());
                }
            }
            "Float" => {
                // https://spec.graphql.org/October2021/#sec-Float.Input-Coercion
                if value.is_f64()
                    || value
                        .as_f64()
                        .is_some_and(|f| f.abs() < MAX_SAFE_INT as f64)
                {
                    return Ok(value.clone());
                }
            }
            "String" => {
                // https://spec.graphql.org/October2021/#sec-String.Input-Coercion
                if value.is_string() {
                    return Ok(value.clone());
                }
            }
            "Boolean" => {
                // https://spec.graphql.org/October2021/#sec-Boolean.Input-Coercion
                if value.is_boolean() {
                    return Ok(value.clone());
                }
            }
            "ID" => {
                // https://spec.graphql.org/October2021/#sec-ID.Input-Coercion
                if value.is_string() || value.is_i64() || value.is_u64() {
                    return Ok(value.clone());
                }
            }
            _ => {
                // Custom scalar
                // TODO: have a hook for coercion of custom scalars?
                return Ok(value.clone());
            }
        },
        ExtendedType::Enum(ty_def) => {
            // https://spec.graphql.org/October2021/#sec-Enums.Input-Coercion
            if let Some(str) = value.as_str() {
                if ty_def.values.keys().any(|value_name| value_name == str) {
                    return Ok(value.clone());
                }
            }
        }
        ExtendedType::InputObject(ty_def) => {
            // https://spec.graphql.org/October2021/#sec-Input-Objects.Input-Coercion
            if let Some(object) = value.as_object() {
                if let Some(key) = object
                    .keys()
                    .find(|key| !ty_def.fields.contains_key(key.as_str()))
                {
                    return Err(InputCoercionError::ValueError {
                        message: format!(
                            "Input object has key {} not in type {ty_name}",
                            key.as_str()
                        ),
                        location: None,
                    });
                }
                let mut object = object.clone();
                for (field_name, field_def) in &ty_def.fields {
                    if let Some(field_value) = object.get_mut(field_name.as_str()) {
                        *field_value = coerce_variable_value_inner(
                            schema,
                            &format_args!("input field {ty_name}.{field_name}"),
                            &field_def.ty,
                            field_value,
                            active_defaults,
                        )?
                    } else if let Some(default) = &field_def.default_value {
                        let key = (&ty_def.name, field_name);
                        if active_defaults.contains(&key) {
                            return Err(SuspectedValidationBug {
                                message: format!(
                                    "cyclical default value for input field {ty_name}.{field_name}"
                                ),
                                location: field_def.location(),
                            }
                            .into());
                        }
                        let field_description = format_args!("input field {ty_name}.{field_name}");
                        let default_json = graphql_value_to_json(&field_description, default)?;
                        active_defaults.push(key);
                        let coerced = coerce_variable_value_inner(
                            schema,
                            &field_description,
                            &field_def.ty,
                            &default_json,
                            active_defaults,
                        );
                        active_defaults.pop();
                        object.insert(field_name.as_str(), coerced?);
                    } else if field_def.ty.is_non_null() {
                        return Err(InputCoercionError::ValueError {
                            message: format!("Missing value for non-null input object field {ty_name}.{field_name}"),
                            location: None,
                        });
                    } else {
                        // Field not required
                    }
                }
                return Ok(object.into());
            }
        }
    }
    Err(InputCoercionError::ValueError {
        message: format!("could not coerce {description}: {value} to type {ty_name}"),
        location: None,
    })
}

fn graphql_value_to_json(
    description: &std::fmt::Arguments<'_>,
    value: &Node<Value>,
) -> Result<JsonValue, InputCoercionError> {
    match value.as_ref() {
        Value::Null => Ok(JsonValue::Null),
        Value::Variable(_) => {
            // TODO: separate `ContValue` enum without this variant?
            Err(InputCoercionError::SuspectedValidationBug(
                SuspectedValidationBug {
                    message: format!("variable in default value of {description}."),
                    location: value.location(),
                },
            ))
        }
        Value::Enum(value) => Ok(value.as_str().into()),
        Value::String(value) => Ok(value.as_str().into()),
        Value::Boolean(value) => Ok((*value).into()),
        // Rely on `serde_json::Number`’s own parser to use whatever precision it supports
        Value::Int(i) => Ok(JsonValue::Number(i.as_str().parse().map_err(|_| {
            InputCoercionError::ValueError {
                message: format!("int value overflow in {description}"),
                location: value.location(),
            }
        })?)),
        Value::Float(f) => Ok(JsonValue::Number(f.as_str().parse().map_err(|_| {
            InputCoercionError::ValueError {
                message: format!("float value overflow in {description}"),
                location: value.location(),
            }
        })?)),
        Value::List(value) => value
            .iter()
            .map(|value| graphql_value_to_json(description, value))
            .collect(),
        Value::Object(value) => value
            .iter()
            .map(|(key, value)| Ok((key.as_str(), graphql_value_to_json(description, value)?)))
            .collect(),
    }
}

/// <https://spec.graphql.org/October2021/#sec-Coercing-Field-Arguments>
pub(crate) fn coerce_argument_values(
    ctx: &mut ExecutionContext<'_>,
    path: LinkedPath<'_>,
    field_def: &FieldDefinition,
    field: &Field,
) -> Result<JsonMap, PropagateNull> {
    let mut coerced_values = JsonMap::new();
    for arg_def in &field_def.arguments {
        let arg_name = &arg_def.name;
        if let Some(arg) = field.arguments.iter().find(|arg| arg.name == *arg_name) {
            if let Value::Variable(var_name) = arg.value.as_ref() {
                if let Some(var_value) = ctx.variable_values.get(var_name.as_str()) {
                    if var_value.is_null() && arg_def.ty.is_non_null() {
                        ctx.errors.push(GraphQLError::field_error(
                            format!("null value for non-nullable argument {arg_name}"),
                            path,
                            arg_def.location(),
                            &ctx.document.sources,
                        ));
                        return Err(PropagateNull);
                    } else {
                        coerced_values.insert(arg_name.as_str(), var_value.clone());
                        continue;
                    }
                }
            } else if arg.value.is_null() && arg_def.ty.is_non_null() {
                ctx.errors.push(GraphQLError::field_error(
                    format!("null value for non-nullable argument {arg_name}"),
                    path,
                    arg_def.location(),
                    &ctx.document.sources,
                ));
                return Err(PropagateNull);
            } else {
                let coerced_value = coerce_argument_value(
                    ctx,
                    path,
                    &format_args!("argument {arg_name}"),
                    &arg_def.ty,
                    &arg.value,
                )?;
                coerced_values.insert(arg_name.as_str(), coerced_value);
                continue;
            }
        }
        if let Some(default) = &arg_def.default_value {
            let value = coerce_argument_value(
                ctx,
                path,
                &format_args!("argument {arg_name}"),
                &arg_def.ty,
                default,
            )?;
            coerced_values.insert(arg_def.name.as_str(), value);
            continue;
        }
        if arg_def.ty.is_non_null() {
            ctx.errors.push(GraphQLError::field_error(
                format!("missing value for required argument {arg_name}"),
                path,
                arg_def.location(),
                &ctx.document.sources,
            ));
            return Err(PropagateNull);
        }
    }
    Ok(coerced_values)
}

fn coerce_argument_value(
    ctx: &mut ExecutionContext<'_>,
    path: LinkedPath<'_>,
    description: &std::fmt::Arguments<'_>,
    ty: &Type,
    value: &Node<Value>,
) -> Result<JsonValue, PropagateNull> {
    let mut active_defaults = Vec::new();
    coerce_argument_value_inner(ctx, path, description, ty, value, &mut active_defaults)
}

fn coerce_argument_value_inner(
    ctx: &mut ExecutionContext<'_>,
    path: LinkedPath<'_>,
    description: &std::fmt::Arguments<'_>,
    ty: &Type,
    value: &Node<Value>,
    active_defaults: &mut Vec<(Name, Name)>,
) -> Result<JsonValue, PropagateNull> {
    if value.is_null() {
        if ty.is_non_null() {
            ctx.errors.push(GraphQLError::field_error(
                format!("null value for non-null {description}"),
                path,
                value.location(),
                &ctx.document.sources,
            ));
            return Err(PropagateNull);
        } else {
            return Ok(JsonValue::Null);
        }
    }
    if let Some(var_name) = value.as_variable() {
        if let Some(var_value) = ctx.variable_values.get(var_name.as_str()) {
            if var_value.is_null() && ty.is_non_null() {
                ctx.errors.push(GraphQLError::field_error(
                    format!("null variable value for non-null {description}"),
                    path,
                    value.location(),
                    &ctx.document.sources,
                ));
                return Err(PropagateNull);
            } else {
                return Ok(var_value.clone());
            }
        } else if ty.is_non_null() {
            ctx.errors.push(GraphQLError::field_error(
                format!("missing variable for non-null {description}"),
                path,
                value.location(),
                &ctx.document.sources,
            ));
            return Err(PropagateNull);
        } else {
            return Ok(JsonValue::Null);
        }
    }
    let ty_name = match ty {
        Type::List(inner_ty) | Type::NonNullList(inner_ty) => {
            // https://spec.graphql.org/October2021/#sec-List.Input-Coercion
            return value
                .as_list()
                // If not an array, treat the value as an array of size one:
                .unwrap_or(std::slice::from_ref(value))
                .iter()
                .map(|item| {
                    coerce_argument_value_inner(
                        ctx,
                        path,
                        description,
                        inner_ty,
                        item,
                        active_defaults,
                    )
                })
                .collect();
        }
        Type::Named(ty_name) | Type::NonNullNamed(ty_name) => ty_name,
    };
    let Some(ty_def) = ctx.schema.types.get(ty_name) else {
        ctx.errors.push(
            SuspectedValidationBug {
                message: format!("undefined type {ty_name} for {description}"),
                location: value.location(),
            }
            .into_field_error(&ctx.document.sources, path),
        );
        return Err(PropagateNull);
    };
    match ty_def {
        ExtendedType::InputObject(ty_def) => {
            // https://spec.graphql.org/October2021/#sec-Input-Objects.Input-Coercion
            if let Some(object) = value.as_object() {
                if let Some((key, _value)) = object
                    .iter()
                    .find(|(key, _value)| !ty_def.fields.contains_key(key))
                {
                    ctx.errors.push(GraphQLError::field_error(
                        format!("input object has key {key} not in type {ty_name}",),
                        path,
                        value.location(),
                        &ctx.document.sources,
                    ));
                    return Err(PropagateNull);
                }
                #[allow(clippy::map_identity)] // `map` converts `&(k, v)` to `(&k, &v)`
                let object: HashMap<_, _> = object.iter().map(|(k, v)| (k, v)).collect();
                let mut coerced_object = JsonMap::new();
                for (field_name, field_def) in &ty_def.fields {
                    if let Some(field_value) = object.get(field_name) {
                        let coerced_value = coerce_argument_value_inner(
                            ctx,
                            path,
                            &format_args!("input field {ty_name}.{field_name}"),
                            &field_def.ty,
                            field_value,
                            active_defaults,
                        )?;
                        coerced_object.insert(field_name.as_str(), coerced_value);
                    } else if let Some(default) = &field_def.default_value {
                        let key = (ty_def.name.clone(), field_name.clone());
                        if active_defaults.contains(&key) {
                            ctx.errors.push(
                                SuspectedValidationBug {
                                    message: format!(
                                        "cyclical default value for input field {ty_name}.{field_name}"
                                    ),
                                    location: field_def.location(),
                                }
                                .into_field_error(&ctx.document.sources, path),
                            );
                            return Err(PropagateNull);
                        }
                        active_defaults.push(key);
                        let coerced = coerce_argument_value_inner(
                            ctx,
                            path,
                            &format_args!("input field {ty_name}.{field_name}"),
                            &field_def.ty,
                            default,
                            active_defaults,
                        );
                        active_defaults.pop();
                        coerced_object.insert(field_name.as_str(), coerced?);
                    } else if field_def.ty.is_non_null() {
                        ctx.errors.push(GraphQLError::field_error(
                            format!(
                                "Missing value for non-null input object field {ty_name}.{field_name}"
                            ),
                            path,
                            value.location(),
                            &ctx.document.sources,
                        ));
                        return Err(PropagateNull);
                    } else {
                        // Field not required
                    }
                }
                return Ok(coerced_object.into());
            }
        }
        _ => {
            // For scalar and enums, rely and validation and just convert between Rust types
            return graphql_value_to_json(description, value).map_err(|err| {
                ctx.errors
                    .push(err.into_field_error(path, &ctx.document.sources));
                PropagateNull
            });
        }
    }
    ctx.errors.push(GraphQLError::field_error(
        format!("could not coerce {description}: {value} to type {ty_name}"),
        path,
        value.location(),
        &ctx.document.sources,
    ));
    Err(PropagateNull)
}

impl From<SuspectedValidationBug> for InputCoercionError {
    fn from(value: SuspectedValidationBug) -> Self {
        Self::SuspectedValidationBug(value)
    }
}

impl InputCoercionError {
    pub(crate) fn into_field_error(
        self,
        path: LinkedPath<'_>,
        sources: &SourceMap,
    ) -> GraphQLError {
        match self {
            Self::SuspectedValidationBug(s) => s.into_field_error(sources, path),
            Self::ValueError { message, location } => {
                GraphQLError::field_error(message, path, location, sources)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::Valid;
    use crate::ExecutableDocument;
    use crate::Schema;

    fn schema_and_doc_with_float_arg() -> (Valid<Schema>, Valid<ExecutableDocument>) {
        let schema = Schema::parse_and_validate(
            r#"
                type Query {
                    foo(bar: Float!): Float!
                }
            "#,
            "sdl",
        )
        .unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &schema,
            "query ($bar: Float!) { foo(bar: $bar) }",
            "op.graphql",
        )
        .unwrap();
        (schema, doc)
    }

    #[test]
    fn coerces_float_to_float() {
        let float_beyond_integer_max = (MAX_SAFE_INT as f64) + 0.5;
        let variables = serde_json_bytes::json!({ "bar": float_beyond_integer_max });
        let (schema, doc) = schema_and_doc_with_float_arg();

        // When a float greater than MAX_SAFE_INT is provided, it should be accepted as a float.
        let _ = coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            variables.as_object().unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn coerces_int_to_float() {
        let variables = serde_json_bytes::json!({ "bar": 14 });
        let (schema, doc) = schema_and_doc_with_float_arg();

        // When an integer within the safe bounds is provided, it should be accepted as a float.
        let _ = coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            variables.as_object().unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn fails_to_coerce_int_to_float_beyond_precision_bound() {
        let variables = serde_json_bytes::json!({ "bar": i64::MAX });
        let (schema, doc) = schema_and_doc_with_float_arg();

        // When an integer cannot be finitely represented as a float, it should be rejected.
        let _ = coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            variables.as_object().unwrap(),
        )
        .unwrap_err();
    }

    #[test]
    fn fails_to_numeric_string_to_float() {
        let variables = serde_json_bytes::json!({ "bar": "14" });
        let (schema, doc) = schema_and_doc_with_float_arg();

        // Strings (even numeric ones) should not be coerced to Float in input positions.
        let _ = coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            variables.as_object().unwrap(),
        )
        .unwrap_err();
    }

    #[test]
    fn fails_to_coerce_inf_to_float() {
        let variables = serde_json_bytes::json!({ "bar": f64::INFINITY });
        let (schema, doc) = schema_and_doc_with_float_arg();

        // Infinity should not be accepted as a Float input value.
        let _ = coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            variables.as_object().unwrap(),
        )
        .unwrap_err();
    }

    #[test]
    fn fails_to_coerce_nan_to_float() {
        let variables = serde_json_bytes::json!({ "bar": f64::NAN });
        let (schema, doc) = schema_and_doc_with_float_arg();

        // NaN should not be accepted as a Float input value.
        let _ = coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            variables.as_object().unwrap(),
        )
        .unwrap_err();
    }

    fn coerce_id_variable(
        value: serde_json_bytes::Value,
    ) -> Result<Valid<JsonMap>, InputCoercionError> {
        let schema = Schema::parse_and_validate("type Query { foo(id: ID!): ID! }", "sdl").unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &schema,
            "query ($id: ID!) { foo(id: $id) }",
            "op.graphql",
        )
        .unwrap();
        coerce_variable_values(
            &schema,
            doc.operations.anonymous.as_ref().unwrap(),
            serde_json_bytes::json!({ "id": value })
                .as_object()
                .unwrap(),
        )
    }

    #[test]
    fn coerces_integers_to_id() {
        for value in [
            serde_json_bytes::json!(i64::MIN),
            serde_json_bytes::json!(i64::MAX),
            serde_json_bytes::json!(u64::MAX),
        ] {
            let coerced = coerce_id_variable(value.clone()).unwrap();
            assert_eq!(coerced.get("id"), Some(&value));
        }
    }

    #[test]
    fn fails_to_coerce_float_to_id() {
        coerce_id_variable(serde_json_bytes::json!(1.5)).unwrap_err();
    }

    #[test]
    fn coerces_singleton_variable_default_to_list() {
        let schema = Schema::parse_and_validate(
            "type Query { hello(names: [String!], nested: [[String!]]): String }",
            "schema.graphql",
        )
        .unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &schema,
            r#"query($names: [String!] = "hello", $nested: [[String!]] = "world") {
                hello(names: $names, nested: $nested)
            }"#,
            "query.graphql",
        )
        .unwrap();
        let op = doc.operations.get(None).unwrap();
        let values = coerce_variable_values(&schema, op, &JsonMap::new()).unwrap();
        assert_eq!(
            values.get("names"),
            Some(&serde_json_bytes::json!(["hello"]))
        );
        assert_eq!(
            values.get("nested"),
            Some(&serde_json_bytes::json!([["world"]]))
        );
    }

    #[test]
    fn coerces_object_variable_default_with_field_defaults() {
        let schema = Schema::parse_and_validate(
            r#"
            input GreetingInput {
                name: String! = "hello"
            }
            type Query {
                hello(input: GreetingInput): String
            }
            "#,
            "schema.graphql",
        )
        .unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &schema,
            "query($input: GreetingInput = {}) { hello(input: $input) }",
            "query.graphql",
        )
        .unwrap();
        let op = doc.operations.get(None).unwrap();
        let values = coerce_variable_values(&schema, op, &JsonMap::new()).unwrap();
        assert_eq!(
            values.get("input"),
            Some(&serde_json_bytes::json!({"name": "hello"}))
        );
    }

    #[test]
    fn coerces_nested_input_field_defaults() {
        let schema = Schema::parse_and_validate(
            r#"
            input Inner {
                names: [[String!]] = "hello"
            }
            input Outer {
                inner: Inner = {}
            }
            type Query {
                hello(input: Outer): String
            }
            "#,
            "schema.graphql",
        )
        .unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &schema,
            "query($input: Outer) { hello(input: $input) }",
            "query.graphql",
        )
        .unwrap();
        let op = doc.operations.get(None).unwrap();
        let mut variables = JsonMap::new();
        variables.insert("input", serde_json_bytes::json!({}));
        let values = coerce_variable_values(&schema, op, &variables).unwrap();
        assert_eq!(
            values.get("input"),
            Some(&serde_json_bytes::json!({"inner": {"names": [["hello"]]}}))
        );
    }

    #[test]
    fn rejects_cyclic_input_field_defaults_and_allows_terminating_ones() {
        let cyclic_schemas = [
            // Direct self-cycle via omitted field default
            r#"
            input R { next: R = {} }
            type Query { q(r: R): String }
            "#,
            // Cycle through explicit outer object whose inner object omits the field
            r#"
            input R { next: R = { next: {} } }
            type Query { q(r: R): String }
            "#,
            // Cycle inside a non-empty list default
            r#"
            input R { items: [R!]! = [{}] }
            type Query { q(r: R): String }
            "#,
            // Cycle via singleton-to-list coercion on list default
            r#"
            input R { items: [R!]! = {} }
            type Query { q(r: R): String }
            "#,
            // Mutual cycle across two input objects
            r#"
            input A { b: B = {} }
            input B { a: A = {} }
            type Query { q(a: A): String }
            "#,
            // Two fields on the same input object cycling via each other
            r#"
            input Pair {
                a: Pair = { a: null }
                b: Pair = { b: null }
            }
            type Query { q(p: Pair): String }
            "#,
        ];
        for (idx, sdl) in cyclic_schemas.iter().enumerate() {
            assert!(
                Schema::parse_and_validate(*sdl, "cycle.graphql").is_err(),
                "expected cyclic schema #{idx} to fail validation"
            );
        }

        // Terminating recursive defaults must still validate and coerce cleanly.
        let terminating_null = Schema::parse_and_validate(
            r#"
            input R { next: R = { next: null } }
            type Query { q(r: R): String }
            "#,
            "ok_null.graphql",
        )
        .unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &terminating_null,
            "query($r: R = {}) { q(r: $r) }",
            "q.graphql",
        )
        .unwrap();
        let values = coerce_variable_values(
            &terminating_null,
            doc.operations.get(None).unwrap(),
            &JsonMap::new(),
        )
        .unwrap();
        assert_eq!(
            values.get("r"),
            Some(&serde_json_bytes::json!({"next": {"next": null}}))
        );

        let terminating_list = Schema::parse_and_validate(
            r#"
            input R { children: [R!]! = [] }
            type Query { q(r: R): String }
            "#,
            "ok_list.graphql",
        )
        .unwrap();
        let doc = ExecutableDocument::parse_and_validate(
            &terminating_list,
            "query($r: R = {}) { q(r: $r) }",
            "q.graphql",
        )
        .unwrap();
        let values = coerce_variable_values(
            &terminating_list,
            doc.operations.get(None).unwrap(),
            &JsonMap::new(),
        )
        .unwrap();
        assert_eq!(
            values.get("r"),
            Some(&serde_json_bytes::json!({"children": []}))
        );
    }

    #[test]
    fn handles_deep_branching_acyclic_default_dag_without_exponential_blowup() {
        let mut sdl = String::from("type Query { q(root: L0): String }\n");
        for i in 0..25 {
            let next = i + 1;
            sdl.push_str(&format!(
                "input L{i} {{ a: L{next} = {{}}, b: L{next} = {{}} }}\n"
            ));
        }
        sdl.push_str("input L25 { leaf: Int = 1 }\n");
        Schema::parse_and_validate(&sdl, "dag.graphql").unwrap();
    }

    #[test]
    fn reports_default_cycle_only_for_fields_in_the_cycle() {
        let sdl = r#"
            input Wrapper { r: R = {} }
            input R { next: R = {} }
            type Query { q(w: Wrapper): String }
        "#;
        let err = Schema::parse_and_validate(sdl, "wrapper.graphql").unwrap_err();
        let rendered = err.errors.to_string();
        assert!(
            rendered.contains("`R.next`"),
            "unexpected error: {rendered}"
        );
        assert!(
            !rendered.contains("`Wrapper.r`"),
            "wrapper outside cycle should not be reported: {rendered}"
        );
    }

    #[test]
    fn coerce_variable_values_guards_against_unvalidated_cyclic_defaults() {
        let schema = Schema::parse(
            r#"
            input R { next: R = {} }
            type Query { q(r: R): String }
            "#,
            "unvalidated.graphql",
        )
        .unwrap();
        let valid_schema = Valid::assume_valid(schema);
        let doc =
            ExecutableDocument::parse(&valid_schema, "query($r: R = {}) { q(r: $r) }", "q.graphql")
                .unwrap();
        let op = doc.operations.get(None).unwrap();
        let err = coerce_variable_values(&valid_schema, op, &JsonMap::new()).unwrap_err();
        assert!(matches!(err, InputCoercionError::SuspectedValidationBug(_)));
    }
}
