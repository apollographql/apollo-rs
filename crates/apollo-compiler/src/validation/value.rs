use crate::ast;
use crate::coordinate::TypeAttributeCoordinate;
use crate::schema;
use crate::validation::diagnostics::DiagnosticData;
use crate::validation::DiagnosticList;
use crate::Node;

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

pub(crate) fn validate_values(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    ty: &Node<ast::Type>,
    argument: &Node<ast::Argument>,
    var_defs: &[Node<ast::VariableDefinition>],
) {
    value_of_correct_type(diagnostics, schema, ty, &argument.value, var_defs);
}

pub(crate) fn value_of_correct_type(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    ty: &Node<ast::Type>,
    arg_value: &Node<ast::Value>,
    var_defs: &[Node<ast::VariableDefinition>],
) {
    let Some(type_definition) = schema.types.get(ty.inner_named_type()) else {
        return;
    };

    if matches!(arg_value.as_ref(), ast::Value::Null) {
        if ty.is_non_null() {
            unsupported_type(diagnostics, arg_value, ty);
        }
        return;
    }

    if let ast::Value::Variable(var_name) = arg_value.as_ref() {
        if let Some(var_def) = var_defs.iter().find(|v| v.name == *var_name) {
            match &type_definition {
                schema::ExtendedType::Scalar(_)
                | schema::ExtendedType::Enum(_)
                | schema::ExtendedType::InputObject(_) => {
                    // we don't have the actual variable values here, so just
                    // compare if two Types are the same
                    // TODO(@goto-bus-stop) This should use the is_assignable_to check
                    if var_def.ty.inner_named_type() != ty.inner_named_type() {
                        unsupported_type(diagnostics, arg_value, ty);
                    }
                }
                _ => unsupported_type(diagnostics, arg_value, ty),
            }
        } else {
            diagnostics.push(
                arg_value.location(),
                DiagnosticData::UndefinedVariable {
                    name: var_name.clone(),
                },
            );
        }
        return;
    }

    // A list value is checked item by item. A single value stays on this list type.
    if ty.is_list() {
        if let ast::Value::List(items) = arg_value.as_ref() {
            let item_type = ty.same_location(ty.item_type().clone());
            if !type_definition.is_input_type() {
                unsupported_type(diagnostics, arg_value, &item_type);
                return;
            }
            for item in items {
                value_of_correct_type(diagnostics, schema, &item_type, item, var_defs);
            }
            return;
        }
    }

    // A custom scalar definition accepts any literal.
    if let schema::ExtendedType::Scalar(scalar) = &type_definition {
        if !scalar.is_built_in() {
            return;
        }
    }

    match &type_definition {
        schema::ExtendedType::Scalar(scalar) => match scalar.name.as_str() {
            "String" => match arg_value.as_ref() {
                // The argument definition says this is a string, so a name is that string.
                ast::Value::String(_) | ast::Value::Enum(_) => {}
                _ => unsupported_type(diagnostics, arg_value, ty),
            },
            "ID" => match arg_value.as_ref() {
                ast::Value::String(_) | ast::Value::Int(_) => {}
                _ => unsupported_type(diagnostics, arg_value, ty),
            },
            "Int" => match arg_value.as_ref() {
                ast::Value::Int(int) => {
                    if int.try_to_i32().is_err() {
                        diagnostics.push(
                            arg_value.location(),
                            DiagnosticData::IntCoercionError {
                                value: int.as_str().to_owned(),
                            },
                        )
                    }
                }
                _ => unsupported_type(diagnostics, arg_value, ty),
            },
            "Float" => match arg_value.as_ref() {
                ast::Value::Float(float) => {
                    if float.try_to_f64().is_err() {
                        diagnostics.push(
                            arg_value.location(),
                            DiagnosticData::FloatCoercionError {
                                value: float.as_str().to_owned(),
                            },
                        )
                    }
                }
                ast::Value::Int(int) => {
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
            "Boolean" => match arg_value.as_ref() {
                ast::Value::Boolean(_) => {}
                _ => unsupported_type(diagnostics, arg_value, ty),
            },
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        schema::ExtendedType::Enum(enum_) => match arg_value.as_ref() {
            ast::Value::Enum(value) => {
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
        schema::ExtendedType::InputObject(input_obj) => match arg_value.as_ref() {
            ast::Value::Object(obj) => {
                let undefined_field = obj
                    .iter()
                    .find(|(name, ..)| !input_obj.fields.contains_key(name));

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

                input_obj.fields.iter().for_each(|(input_name, f)| {
                    let field_ty = &f.ty;
                    let is_missing = !obj.iter().any(|(value_name, ..)| input_name == value_name);
                    let is_null = obj
                        .iter()
                        .any(|(name, value)| input_name == name && value.is_null());

                    if (field_ty.is_non_null() && f.default_value.is_none())
                        && (is_missing || is_null)
                    {
                        diagnostics.push(
                            arg_value.location(),
                            DiagnosticData::RequiredField {
                                name: input_name.clone(),
                                coordinate: TypeAttributeCoordinate {
                                    ty: input_obj.name.clone(),
                                    attribute: input_name.clone(),
                                },
                                expected_type: field_ty.clone(),
                                definition_location: f.location(),
                            },
                        );
                    }

                    if let Some((_, value)) =
                        obj.iter().find(|(obj_name, ..)| obj_name == input_name)
                    {
                        value_of_correct_type(diagnostics, schema, field_ty, value, var_defs);
                    }
                })
            }
            _ => unsupported_type(diagnostics, arg_value, ty),
        },
        _ => unsupported_type(diagnostics, arg_value, ty),
    }
}
