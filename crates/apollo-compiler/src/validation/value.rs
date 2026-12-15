use crate::ast;
use crate::collections::HashMap;
use crate::coordinate::TypeAttributeCoordinate;
use crate::parser::SourceSpan;
use crate::schema;
use crate::validation::diagnostics::DiagnosticData;
use crate::validation::diagnostics::VariableUsagePosition;
use crate::validation::DiagnosticList;
use crate::Name;
use crate::Node;

pub(crate) struct VariablePosition<'a> {
    pub(crate) position: VariableUsagePosition,
    pub(crate) ty: &'a Node<ast::Type>,
    pub(crate) default_value: Option<&'a Node<ast::Value>>,
}

fn unsupported_type(
    diagnostics: &mut DiagnosticList,
    value: &Node<ast::Value>,
    declared_type: &Node<ast::Type>,
) {
    diagnostics.push(
        value.location(),
        DiagnosticData::UnsupportedValueType {
            ty: declared_type.clone(),
            value: value.clone(),
            definition_location: declared_type.location(),
        },
    )
}

pub(crate) fn validate_argument_value(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    definition: &Node<ast::InputValueDefinition>,
    argument: &Node<ast::Argument>,
    var_defs: &[Node<ast::VariableDefinition>],
) {
    let position = VariablePosition {
        position: VariableUsagePosition::Argument(argument.name.clone()),
        ty: &definition.ty,
        default_value: definition.default_value.as_ref(),
    };
    value_of_correct_type(diagnostics, schema, &argument.value, var_defs, position);
}

/// Implements the Input Object Field Uniqueness validation.
/// https://spec.graphql.org/September2026/#sec-Input-Object-Field-Uniqueness
pub(crate) fn validate_unique_input_object_fields(
    diagnostics: &mut DiagnosticList,
    value: &Node<ast::Value>,
) {
    match &**value {
        ast::Value::List(items) => {
            for item in items {
                validate_unique_input_object_fields(diagnostics, item);
            }
        }
        ast::Value::Object(fields) => {
            let mut seen = HashMap::<&Name, Option<SourceSpan>>::default();
            for (name, field_value) in fields {
                if let Some(&original_definition) = seen.get(name) {
                    let redefined_definition = name.location();
                    diagnostics.push(
                        redefined_definition,
                        DiagnosticData::UniqueInputObjectField {
                            name: name.clone(),
                            original_definition,
                            redefined_definition,
                        },
                    );
                } else {
                    seen.insert(name, name.location());
                }
                validate_unique_input_object_fields(diagnostics, field_value);
            }
        }
        _ => {}
    }
}

fn validate_variables_defined(
    diagnostics: &mut DiagnosticList,
    value: &Node<ast::Value>,
    var_defs: &[Node<ast::VariableDefinition>],
) {
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match &**value {
            ast::Value::Variable(name) if !var_defs.iter().any(|def| def.name == *name) => {
                diagnostics.push(
                    value.location(),
                    DiagnosticData::UndefinedVariable { name: name.clone() },
                );
            }
            ast::Value::List(items) => stack.extend(items.iter().rev()),
            ast::Value::Object(fields) => stack.extend(fields.iter().rev().map(|(_, v)| v)),
            _ => {}
        }
    }
}

pub(crate) fn value_of_correct_type(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    arg_value: &Node<ast::Value>,
    var_defs: &[Node<ast::VariableDefinition>],
    position: VariablePosition<'_>,
) {
    let ty = position.ty;
    let Some(type_definition) = schema.types.get(ty.inner_named_type()) else {
        return;
    };

    match &**arg_value {
        // When expected as an input type, only integer input values are
        // accepted. All other input values, including strings with numeric
        // content, must raise a request error indicating an incorrect
        // type. If the integer input value represents a value less than
        // -2^31 or greater than or equal to 2^31, a request error should be
        // raised.
        // When expected as an input type, any string (such as "4") or
        // integer (such as 4 or -4) input value should be coerced to ID
        ast::Value::Int(int) => match &type_definition {
            // Any value is valid for a custom scalar.
            schema::ExtendedType::Scalar(scalar) if !scalar.is_built_in() => {}
            schema::ExtendedType::Scalar(scalar) => match scalar.name.as_str() {
                // Any integer sequence is valid for an ID.
                "ID" => {}
                "Int" => {
                    if int.try_to_i32().is_err() {
                        diagnostics.push(
                            arg_value.location(),
                            DiagnosticData::IntCoercionError {
                                value: int.as_str().to_owned(),
                            },
                        )
                    }
                }
                "Float" => {
                    if int.try_to_f64().is_err() {
                        diagnostics.push(
                            arg_value.location(),
                            DiagnosticData::FloatCoercionError {
                                value: int.as_str().to_owned(),
                            },
                        )
                    }
                }
                _ => unsupported_type(diagnostics, arg_value, ty),
            },
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        // When expected as an input type, both integer and float input
        // values are accepted. All other input values, including strings
        // with numeric content, must raise a request error indicating an
        // incorrect type.
        ast::Value::Float(float) => match &type_definition {
            // Any value is valid for a custom scalar.
            schema::ExtendedType::Scalar(scalar) if !scalar.is_built_in() => {}
            schema::ExtendedType::Scalar(scalar) if scalar.name == "Float" => {
                if float.try_to_f64().is_err() {
                    diagnostics.push(
                        arg_value.location(),
                        DiagnosticData::FloatCoercionError {
                            value: float.as_str().to_owned(),
                        },
                    )
                }
            }
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        // When expected as an input type, only valid Unicode string input
        // values are accepted. All other input values must raise a request
        // error indicating an incorrect type.
        // When expected as an input type, any string (such as "4") or
        // integer (such as 4 or -4) input value should be coerced to ID
        ast::Value::String(_) => match &type_definition {
            schema::ExtendedType::Scalar(scalar) => {
                // specifically return diagnostics for ints, floats, and
                // booleans.
                // string, ids and custom scalars are ok, and
                // don't need a diagnostic.
                if scalar.is_built_in() && !matches!(scalar.name.as_str(), "String" | "ID") {
                    unsupported_type(diagnostics, arg_value, ty);
                }
            }
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        // When expected as an input type, only boolean input values are
        // accepted. All other input values must raise a request error
        // indicating an incorrect type.
        ast::Value::Boolean(_) => match &type_definition {
            schema::ExtendedType::Scalar(scalar) => {
                if scalar.is_built_in() && scalar.name.as_str() != "Boolean" {
                    unsupported_type(diagnostics, arg_value, ty);
                }
            }
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        ast::Value::Null => {
            if ty.is_non_null() {
                unsupported_type(diagnostics, arg_value, ty);
            }
        }
        ast::Value::Variable(var_name) => {
            if let Some(var_def) = var_defs.iter().find(|v| v.name == *var_name) {
                super::variable::validate_variable_usage(
                    diagnostics,
                    arg_value.location(),
                    var_def,
                    &position,
                );
            } else {
                diagnostics.push(
                    arg_value.location(),
                    DiagnosticData::UndefinedVariable {
                        name: var_name.clone(),
                    },
                );
            }
        }
        ast::Value::Enum(value) => match &type_definition {
            schema::ExtendedType::Scalar(scalar) if !scalar.is_built_in() => {
                // Accept enum values as input for custom scalars
            }
            schema::ExtendedType::Enum(enum_) => {
                if !enum_.values.contains_key(value) {
                    diagnostics.push(
                        value.location(),
                        DiagnosticData::UndefinedEnumValue {
                            value: value.clone(),
                            definition: enum_.name.clone(),
                            definition_location: enum_.location(),
                        },
                    );
                }
            }
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        // When expected as an input, list values are accepted only when
        // each item in the list can be accepted by the list’s item type.
        //
        // If the value passed as an input to a list type is not a list and
        // not the null value, then the result of input coercion is a list
        // of size one, where the single item value is the result of input
        // coercion for the list’s item type on the provided value (note
        // this may apply recursively for nested lists).
        ast::Value::List(li) => {
            let accepts_list = ty.is_list()
                // A named type can still accept a list if it is a custom scalar.
                || matches!(type_definition, schema::ExtendedType::Scalar(scalar) if !scalar.is_built_in());
            if !accepts_list {
                unsupported_type(diagnostics, arg_value, ty)
            } else {
                let item_type = if ty.is_list() {
                    ty.item_type().clone()
                } else {
                    ty.as_ref().clone().nullable()
                };
                let item_type = ty.same_location(item_type);
                if type_definition.is_input_type() {
                    for v in li {
                        let item_position = VariablePosition {
                            position: VariableUsagePosition::ListItem,
                            ty: &item_type,
                            default_value: None,
                        };
                        value_of_correct_type(diagnostics, schema, v, var_defs, item_position);
                    }
                } else {
                    unsupported_type(diagnostics, arg_value, &item_type);
                }
            }
        }
        ast::Value::Object(obj) => match &type_definition {
            schema::ExtendedType::Scalar(scalar) if !scalar.is_built_in() => {
                validate_variables_defined(diagnostics, arg_value, var_defs)
            }
            schema::ExtendedType::InputObject(input_obj) => {
                let undefined_field = obj
                    .iter()
                    .find(|(name, ..)| !input_obj.fields.contains_key(name));

                // Add a diagnostic if a value does not exist on the input
                // object type
                if let Some((name, value)) = undefined_field {
                    diagnostics.push(
                        value.location(),
                        DiagnosticData::UndefinedInputValue {
                            value: name.clone(),
                            definition: input_obj.name.clone(),
                            definition_location: input_obj.location(),
                        },
                    );
                }

                // @oneOf: exactly one key must be provided.
                // https://spec.graphql.org/September2026/#sec-OneOf-Input-Objects
                //
                // Per-field non-null / nullable-variable checks fall out of the recursion
                // below — @oneOf field positions are treated as non-null (coerced when
                // recursing), so the generic Null and Variable arms catch the violations.
                if input_obj.is_one_of() && obj.len() != 1 {
                    diagnostics.push(
                        arg_value.location(),
                        DiagnosticData::OneOfInputObjectFieldCount {
                            name: input_obj.name.clone(),
                            provided_fields: obj
                                .iter()
                                .map(|(name, _)| (name.clone(), name.location()))
                                .collect(),
                        },
                    );
                }

                input_obj.fields.iter().for_each(|(input_name, f)| {
                    let ty = &f.ty;
                    let is_missing = !obj.iter().any(|(value_name, ..)| input_name == value_name);
                    let is_null = obj
                        .iter()
                        .any(|(name, value)| input_name == name && value.is_null());

                    // If the input object field type is non_null, and no
                    // default value is provided, or if the value provided
                    // is null or missing entirely, an error should be
                    // raised.
                    if (ty.is_non_null() && f.default_value.is_none()) && (is_missing || is_null) {
                        diagnostics.push(
                            arg_value.location(),
                            DiagnosticData::RequiredField {
                                name: input_name.clone(),
                                coordinate: TypeAttributeCoordinate {
                                    ty: input_obj.name.clone(),
                                    attribute: input_name.clone(),
                                },
                                expected_type: ty.clone(),
                                definition_location: f.location(),
                            },
                        );
                    }

                    let used_val = obj.iter().find(|(obj_name, ..)| obj_name == input_name);

                    if let Some((_, v)) = used_val {
                        // @oneOf: coerce the field's declared nullable type to non-null
                        // so the generic Null and Variable arms reject `null` literals
                        // and nullable variables at this position.
                        let coerced;
                        let effective_ty = if input_obj.is_one_of() && !ty.is_non_null() {
                            coerced = ty.same_location(ty.as_ref().clone().non_null());
                            &coerced
                        } else {
                            ty
                        };
                        let field_position = VariablePosition {
                            position: VariableUsagePosition::InputField(input_name.clone()),
                            ty: effective_ty,
                            default_value: f.default_value.as_ref(),
                        };
                        value_of_correct_type(diagnostics, schema, v, var_defs, field_position);
                    }
                })
            }
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
    }
}
