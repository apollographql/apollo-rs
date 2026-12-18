use crate::ast;
use crate::ast::DirectiveLocation;
use crate::ast::Type;
use crate::coordinate::SchemaCoordinate;
use crate::coordinate::TypeAttributeCoordinate;
use crate::diagnostic::CliReport;
use crate::executable;
use crate::parser::SourceSpan;
use crate::Name;
use crate::Node;
use std::fmt;
use thiserror::Error;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub(crate) enum VariableUsagePosition {
    Argument(Name),
    InputField(Name),
    ListItem,
    VariableDefault(Name),
}

impl fmt::Display for VariableUsagePosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Argument(name) => write!(f, "argument `{name}`"),
            Self::InputField(name) => write!(f, "input field `{name}`"),
            Self::ListItem => write!(f, "a list item"),
            Self::VariableDefault(name) => write!(f, "the default value of `${name}`"),
        }
    }
}

/// Structured data about a diagnostic.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum DiagnosticData {
    #[error("the variable `${name}` is declared multiple times")]
    UniqueVariable {
        name: Name,
        original_definition: Option<SourceSpan>,
        redefined_definition: Option<SourceSpan>,
    },
    #[error("the argument `{name}` is provided multiple times")]
    UniqueArgument {
        name: Name,
        original_definition: Option<SourceSpan>,
        redefined_definition: Option<SourceSpan>,
    },
    #[error("the input field `{name}` is provided multiple times")]
    UniqueInputObjectField {
        name: Name,
        original_definition: Option<SourceSpan>,
        redefined_definition: Option<SourceSpan>,
    },
    #[error("the value `{name}` is defined multiple times")]
    UniqueInputValue {
        name: Name,
        original_definition: Option<SourceSpan>,
        redefined_definition: Option<SourceSpan>,
    },
    #[error("the argument `{name}` is not supported by `{coordinate}`")]
    UndefinedArgument {
        name: Name,
        coordinate: SchemaCoordinate,
        definition_location: Option<SourceSpan>,
    },
    #[error("cannot find type `{name}` in this document")]
    UndefinedDefinition {
        /// Name of the type not in scope
        name: Name,
    },
    #[error("cannot find directive `@{name}` in this document")]
    UndefinedDirective {
        /// Name of the missing directive
        name: Name,
    },
    #[error("variable `${name}` is not defined")]
    UndefinedVariable {
        /// Name of the variable not in scope
        name: Name,
    },
    #[error("cannot find fragment `{name}` in this document")]
    UndefinedFragment {
        /// Name of the fragment not in scope
        name: Name,
    },
    #[error("value `{value}` does not exist on `{definition}`")]
    UndefinedEnumValue {
        /// Value of the enum value that doesn't exist
        value: Name,
        /// Name of the enum
        definition: Name,
        definition_location: Option<SourceSpan>,
    },
    #[error("field `{value}` does not exist on `{definition}`")]
    UndefinedInputValue {
        /// Value of the input object field that doesn't exist
        value: Name,
        /// Name of the input object type
        definition: Name,
        definition_location: Option<SourceSpan>,
    },
    #[error("type `{name}` does not satisfy interface `{interface}`: missing field `{field}`")]
    MissingInterfaceField {
        name: Name,
        /// Location of the `implements XYZ` of the interface
        implements_location: Option<SourceSpan>,
        interface: Name,
        field: Name,
        /// Location of the definition of the field in the interface
        field_location: Option<SourceSpan>,
    },
    #[error(
        "interface field `{interface}.{field}` expects type `{interface_type}` but `{name}.{field}` of type `{actual_type}` is not a proper subtype"
    )]
    InvalidImplementationFieldType {
        name: Name,
        interface: Name,
        field: Name,
        interface_type: Type,
        actual_type: Type,
        /// Location of the field in the implementing type
        field_location: Option<SourceSpan>,
        /// Location of the field in the interface
        interface_field_location: Option<SourceSpan>,
    },
    #[error(
        "interface field `{interface}.{field}` expects argument `{argument}` but `{name}.{field}` does not provide it"
    )]
    MissingInterfaceFieldArgument {
        name: Name,
        interface: Name,
        field: Name,
        argument: Name,
        /// Location of the field in the implementing type
        field_location: Option<SourceSpan>,
        /// Location of the argument in the interface field
        interface_argument_location: Option<SourceSpan>,
    },
    #[error(
        "interface field `{interface}.{field}` expects argument `{argument}` of type `{interface_type}` but `{name}.{field}` provides type `{actual_type}`"
    )]
    InvalidImplementationFieldArgumentType {
        name: Name,
        interface: Name,
        field: Name,
        argument: Name,
        interface_type: Node<Type>,
        actual_type: Node<Type>,
        /// Location of the argument in the implementing type
        argument_location: Option<SourceSpan>,
        /// Location of the argument in the interface field
        interface_argument_location: Option<SourceSpan>,
    },
    #[error(
        "`{name}.{field}` has extra required argument `{argument}` not present in interface `{interface}.{field}`"
    )]
    ExtraRequiredImplementationFieldArgument {
        name: Name,
        interface: Name,
        field: Name,
        argument: Name,
        /// Location of the extra argument in the implementing type
        argument_location: Option<SourceSpan>,
        /// Location of the field in the interface
        interface_field_location: Option<SourceSpan>,
    },
    #[error("the required argument `{coordinate}` is not provided")]
    RequiredArgument {
        name: Name,
        coordinate: SchemaCoordinate,
        expected_type: Node<Type>,
        definition_location: Option<SourceSpan>,
    },
    #[error("the required field `{coordinate}` is not provided")]
    RequiredField {
        name: Name,
        coordinate: TypeAttributeCoordinate,
        expected_type: Node<Type>,
        definition_location: Option<SourceSpan>,
    },
    #[error(
        "interface `{interface}` declares that it implements `{via_interface}`, but to do so it must also implement `{missing_interface}`"
    )]
    TransitiveImplementedInterfaces {
        /// Name of the interface definition
        interface: Name,
        /// Super interface that declares the implementation
        via_interface: Name,
        /// Source location where the super interface declares the implementation
        transitive_interface_location: Option<SourceSpan>,
        /// Interface that should be implemented
        missing_interface: Name,
    },
    #[error("`{name}` field must return an output type")]
    OutputType {
        /// Field name.
        name: Name,
        /// The kind of type that the field is declared with.
        describe_type: &'static str,
        type_location: Option<SourceSpan>,
    },
    #[error("`{name}` field must be of an input type")]
    InputType {
        /// Field name.
        name: Name,
        /// The kind of type that the field is declared with.
        describe_type: &'static str,
        type_location: Option<SourceSpan>,
    },
    #[error("`${name}` variable must be of an input type")]
    VariableInputType {
        /// Variable name.
        name: Name,
        ty: Node<Type>,
        /// The kind of type that the variable is declared with.
        describe_type: &'static str,
    },
    #[error("missing query root operation type in schema definition")]
    QueryRootOperationType,
    #[error("unused variable: `${name}`")]
    UnusedVariable { name: Name },
    #[error("`{name}` field must return an object type")]
    RootOperationObjectType {
        /// Name of the root operation type
        name: Name,
        /// Category of the type
        describe_type: &'static str,
    },
    #[error("the same type `{name}` must not be used for multiple root operation types")]
    DuplicateRootOperationType {
        /// Name of the type used by more than one root operation
        name: Name,
        /// The operation that first used this type
        original_operation: ast::OperationType,
        /// Location of the first root operation to use this type
        original_definition: Option<SourceSpan>,
        /// The operation that reused this type
        redefined_operation: ast::OperationType,
        /// Location of the root operation that reused this type
        redefined_definition: Option<SourceSpan>,
    },
    #[error("union member `{name}` must be an object type")]
    UnionMemberObjectType {
        /// Name of the type in the union
        name: Name,
        /// Category of the type
        describe_type: &'static str,
    },
    #[error("`@specifiedBy` must not be used on built-in scalar `{name}`")]
    SpecifiedByOnBuiltInScalar {
        /// Name of the built-in scalar
        name: Name,
    },
    #[error("{name} directive is not supported for {location} location")]
    UnsupportedLocation {
        /// Name of the directive
        name: Name,
        /// The location where the directive is attempted to be used
        location: DirectiveLocation,
        /// Locations that *are* valid for this directive
        valid_locations: crate::collections::IndexSet<DirectiveLocation>,
        /// The source location where the directive that's being used was defined.
        definition_location: Option<SourceSpan>,
    },
    #[error("expected value of type {ty}, found {}", .value.describe())]
    UnsupportedValueType {
        /// The actual value provided
        value: Node<ast::Value>,
        /// Expected concrete type
        ty: Node<Type>,
        definition_location: Option<SourceSpan>,
    },
    #[error("int cannot represent non 32-bit signed integer value")]
    IntCoercionError {
        /// The int value that cannot be coerced
        value: String,
    },
    #[error("float cannot represent non-finite 64-bit floating point value")]
    FloatCoercionError {
        /// The float value that cannot be coerced
        value: String,
    },
    #[error("non-repeatable directive {name} can only be used once per location")]
    UniqueDirective {
        /// Name of the non-unique directive.
        name: Name,
        original_application: Option<SourceSpan>,
    },
    #[error("interface, union and object types must have a subselection set")]
    MissingSubselection {
        coordinate: TypeAttributeCoordinate,
        output_type: Name,
        describe_type: &'static str,
    },
    #[error(
        "{} must have a composite type in its type condition",
        fragment_name_or_inline(name)
    )]
    InvalidFragmentTarget {
        /// Name of the fragment, None if an inline fragment.
        name: Option<Name>,
        /// Name of the type on which the fragment is declared
        ty: Name,
    },
    #[error(
        "{} with type condition `{type_condition}` cannot be applied to `{type_name}`",
        fragment_name_or_inline(name)
    )]
    InvalidFragmentSpread {
        /// Fragment name or None if it's an inline fragment
        name: Option<Name>,
        /// Type name the fragment is being applied to
        type_name: Name,
        type_condition: Name,
        /// Source location where the fragment is defined
        fragment_location: Option<SourceSpan>,
        /// Source location of the type the fragment is being applied to.
        type_location: Option<SourceSpan>,
    },
    #[error("fragment `{name}` must be used in an operation")]
    UnusedFragment {
        /// Name of the fragment
        name: Name,
    },
    #[error(
        "variable `${variable}` of type `{variable_type}` cannot be used for {position} of type `{position_type}`"
    )]
    DisallowedVariableUsage {
        variable: Name,
        variable_type: Type,
        variable_location: Option<SourceSpan>,
        position: VariableUsagePosition,
        position_type: Type,
    },
    #[error("`{name}` directive definition cannot reference itself")]
    RecursiveDirectiveDefinition {
        name: Name,
        trace: Vec<Node<ast::Directive>>,
    },
    #[error("interface {name} cannot implement itself")]
    RecursiveInterfaceDefinition { name: Name },
    #[error("`{name}` input object cannot be constructed because of an unbreakable cycle")]
    RecursiveInputObjectDefinition {
        name: Name,
        trace: Vec<Node<ast::InputValueDefinition>>,
    },
    #[error("`{name}` input object has default values that form a cycle")]
    InputObjectDefaultValueCycle {
        name: Name,
        trace: Vec<(TypeAttributeCoordinate, Option<SourceSpan>)>,
    },
    #[error("`{name}` fragment cannot reference itself")]
    RecursiveFragmentDefinition {
        /// Source location of just the "fragment FragName" part.
        head_location: Option<SourceSpan>,
        name: Name,
        trace: Vec<Node<executable::FragmentSpread>>,
    },
    #[error("`{name}` contains too much nesting")]
    DeeplyNestedType {
        name: Name,
        describe_type: &'static str,
    },
    #[error("too much recursion")]
    RecursionError {},
    #[error("`{type_name}` has no fields")]
    EmptyFieldSet {
        type_name: Name,
        type_location: Option<SourceSpan>,
        extensions_locations: Vec<Option<SourceSpan>>,
    },
    #[error("`{type_name}` has no enum values")]
    EmptyValueSet {
        type_name: Name,
        type_location: Option<SourceSpan>,
        extensions_locations: Vec<Option<SourceSpan>>,
    },
    #[error("`{type_name}` has no member types")]
    EmptyMemberSet {
        type_name: Name,
        type_location: Option<SourceSpan>,
        extensions_locations: Vec<Option<SourceSpan>>,
    },
    #[error("`{type_name}` has no input values")]
    EmptyInputValueSet {
        type_name: Name,
        type_location: Option<SourceSpan>,
        extensions_locations: Vec<Option<SourceSpan>>,
    },
    #[error(
        "{describe} cannot be named `{name}` as names starting with two underscores are reserved"
    )]
    ReservedName { name: Name, describe: &'static str },
    #[error("`{coordinate}` field of a @oneOf input object must be nullable")]
    OneOfInputObjectFieldNonNull {
        coordinate: TypeAttributeCoordinate,
        definition_location: Option<SourceSpan>,
    },
    #[error(
        "@oneOf input object `{name}` must specify exactly one key, but {} {} given",
        provided_fields.len(),
        if provided_fields.len() == 1 { "was" } else { "were" }
    )]
    OneOfInputObjectFieldCount {
        name: Name,
        provided_fields: Vec<(Name, Option<SourceSpan>)>,
    },
    #[error("`{coordinate}` field must not have a default value")]
    UnsupportedDefault {
        coordinate: TypeAttributeCoordinate,
        default_location: Option<SourceSpan>,
    },
    #[error("@oneOf must not be provided by an input object type extension on `{type_name}`")]
    OneOfDirectiveOnExtension {
        type_name: Name,
        extension_location: Option<SourceSpan>,
    },
    #[error("{describe} `{name}` is required (non-null without a default value) and must not be deprecated")]
    DeprecatedRequiredInputValue {
        name: Name,
        describe: &'static str,
        definition_location: Option<SourceSpan>,
    },
    #[error(
        "field `{name}.{field}` is deprecated but implements the non-deprecated interface field `{interface}.{field}`"
    )]
    DeprecatedImplementationField {
        name: Name,
        interface: Name,
        field: Name,
        field_location: Option<SourceSpan>,
        interface_field_location: Option<SourceSpan>,
    },
}

/// Shared help text for the two @oneOf schema-definition errors.
const ONE_OF_FIELD_REQUIREMENTS: &str =
    "Fields of a @oneOf input object must all be nullable and must not have default values.";

impl DiagnosticData {
    pub(crate) fn report(&self, main_location: Option<SourceSpan>, report: &mut CliReport) {
        match self {
            DiagnosticData::UniqueVariable {
                name,
                original_definition,
                redefined_definition,
            } => {
                report.with_label_opt(
                    *original_definition,
                    format_args!("previous definition of `${name}` here"),
                );
                report.with_label_opt(
                    *redefined_definition,
                    format_args!("`${name}` defined again here"),
                );
            }
            DiagnosticData::UniqueArgument {
                name,
                original_definition,
                redefined_definition,
            } => {
                report.with_label_opt(
                    *original_definition,
                    format_args!("previously provided `{name}` here"),
                );
                report.with_label_opt(
                    *redefined_definition,
                    format_args!("`{name}` provided again here"),
                );
                report.with_help(format_args!(
                    "`{name}` argument must only be provided once."
                ));
            }
            DiagnosticData::UniqueInputObjectField {
                name,
                original_definition,
                redefined_definition,
            } => {
                report.with_label_opt(
                    *original_definition,
                    format_args!("previously provided `{name}` here"),
                );
                report.with_label_opt(
                    *redefined_definition,
                    format_args!("`{name}` provided again here"),
                );
                report.with_help(format_args!(
                    "`{name}` field must only be provided once in an input object."
                ));
            }
            DiagnosticData::UniqueInputValue {
                name,
                original_definition,
                redefined_definition,
            } => {
                report.with_label_opt(
                    *original_definition,
                    format_args!("previous definition of `{name}` here"),
                );
                report.with_label_opt(
                    *redefined_definition,
                    format_args!("`{name}` defined again here"),
                );
                report.with_help(format_args!(
                    "`{name}` must only be defined once in this argument list or input object definition."
                ));
            }
            DiagnosticData::UndefinedArgument {
                coordinate,
                definition_location,
                ..
            } => {
                report.with_label_opt(main_location, "argument by this name not found");
                report.with_label_opt(
                    *definition_location,
                    format_args!("{coordinate} defined here"),
                );
            }
            DiagnosticData::RequiredArgument {
                name,
                coordinate: _,
                expected_type: _,
                definition_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("missing value for argument `{name}`"),
                );
                report.with_label_opt(*definition_location, "argument defined here");
            }
            DiagnosticData::RequiredField {
                name,
                coordinate: _,
                expected_type: _,
                definition_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("missing value for field `{name}`"),
                );
                report.with_label_opt(*definition_location, "field defined here");
            }
            DiagnosticData::UndefinedDefinition { .. } => {
                report.with_label_opt(main_location, "not found in this scope");
            }
            DiagnosticData::UndefinedDirective { .. } => {
                report.with_label_opt(main_location, "directive not defined");
            }
            DiagnosticData::UndefinedVariable { .. } => {
                report.with_label_opt(main_location, "not found in this scope");
            }
            DiagnosticData::UndefinedFragment { name } => {
                report.with_label_opt(
                    main_location,
                    format_args!("fragment `{name}` is not defined"),
                );
            }
            DiagnosticData::UndefinedEnumValue {
                value: _,
                definition,
                definition_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("value does not exist on `{definition}` enum"),
                );
                report.with_label_opt(*definition_location, "enum defined here");
            }
            DiagnosticData::UndefinedInputValue {
                value: _,
                definition,
                definition_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("value does not exist on `{definition}` input object"),
                );
                report.with_label_opt(*definition_location, "input object defined here");
            }
            DiagnosticData::RecursiveDirectiveDefinition { name, trace } => {
                report.with_label_opt(main_location, "recursive directive definition");
                label_recursive_trace(report, trace, name, |directive| &directive.name);
            }
            DiagnosticData::RecursiveInterfaceDefinition { name } => {
                report.with_label_opt(
                    main_location,
                    format_args!("interface {name} cannot implement itself"),
                );
            }
            DiagnosticData::RecursiveInputObjectDefinition { name, trace } => {
                report.with_label_opt(main_location, "cyclical input object definition");
                // The cycle is between types, so label each field with the type it requires.
                label_recursive_trace(report, trace, name, |field| field.ty.inner_named_type());
            }
            DiagnosticData::InputObjectDefaultValueCycle { trace, .. } => {
                report.with_label_opt(main_location, "input object with cyclical default values");
                for ((coordinate, location), (next, _)) in trace.iter().zip(trace.iter().skip(1)) {
                    report.with_label_opt(
                        *location,
                        format_args!("`{coordinate}` uses the default value of `{next}` here"),
                    );
                }
            }
            DiagnosticData::RecursiveFragmentDefinition {
                head_location,
                name,
                trace,
            } => {
                report.with_label_opt(
                    head_location.or(main_location),
                    "recursive fragment definition",
                );
                label_recursive_trace(report, trace, name, |reference| &reference.fragment_name);
            }
            DiagnosticData::DeeplyNestedType { describe_type, .. } => {
                report.with_label_opt(
                    main_location,
                    format_args!(
                        "references a very long chain of {describe_type}s in its definition"
                    ),
                );
            }
            DiagnosticData::MissingInterfaceField {
                name: _,
                implements_location,
                interface,
                field,
                field_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("add `{field}` field to this type"),
                );
                report.with_label_opt(
                    *implements_location,
                    format_args!("implementation of interface {interface} declared here"),
                );
                report.with_label_opt(
                    *field_location,
                    format_args!("`{interface}.{field}` originally defined here"),
                );
                report.with_help(
                    "An object or interface must declare all fields required by the interfaces it implements",
                )
            }
            DiagnosticData::InvalidImplementationFieldType {
                name: _,
                interface,
                field,
                interface_type: _,
                actual_type: _,
                field_location,
                interface_field_location,
            } => {
                report.with_label_opt(
                    *field_location,
                    format_args!("field type is not a proper subtype of `{interface}.{field}`"),
                );
                report.with_label_opt(
                    *interface_field_location,
                    format_args!("`{interface}.{field}` originally defined here"),
                );
            }
            DiagnosticData::MissingInterfaceFieldArgument {
                name: _,
                interface,
                field,
                argument,
                field_location,
                interface_argument_location,
            } => {
                report.with_label_opt(
                    *field_location,
                    format_args!("missing argument `{argument}` on this field"),
                );
                report.with_label_opt(
                    *interface_argument_location,
                    format_args!("`{interface}.{field}({argument}:)` defined here"),
                );
            }
            DiagnosticData::InvalidImplementationFieldArgumentType {
                name: _,
                interface,
                field,
                argument,
                interface_type: _,
                actual_type: _,
                argument_location,
                interface_argument_location,
            } => {
                report.with_label_opt(
                    *argument_location,
                    format_args!("argument type does not match `{interface}.{field}({argument}:)`"),
                );
                report.with_label_opt(
                    *interface_argument_location,
                    format_args!("`{interface}.{field}({argument}:)` defined here"),
                );
            }
            DiagnosticData::ExtraRequiredImplementationFieldArgument {
                name: _,
                interface,
                field,
                argument,
                argument_location,
                interface_field_location,
            } => {
                report.with_label_opt(
                    *argument_location,
                    format_args!(
                        "required argument `{argument}` is not in the interface definition"
                    ),
                );
                report.with_label_opt(
                    *interface_field_location,
                    format_args!("`{interface}.{field}` defined here"),
                );
                report.with_help(
                    "Additional arguments on implementing fields must be optional (nullable or have a default value)",
                );
            }
            DiagnosticData::TransitiveImplementedInterfaces {
                interface: _,
                via_interface,
                transitive_interface_location,
                missing_interface,
            } => {
                report.with_label_opt(
                    *transitive_interface_location,
                    format!(
                        "implementation of {missing_interface} declared by {via_interface} here"
                    ),
                );
                report.with_label_opt(
                    main_location,
                    format_args!("{missing_interface} must also be implemented here"),
                );
            }
            DiagnosticData::UnusedVariable { .. } => {
                report.with_label_opt(main_location, "variable is never used");
            }
            DiagnosticData::UnusedFragment { name } => {
                report.with_label_opt(main_location, format_args!("`{name}` is defined here"));
                report.with_help(format_args!(
                    "fragment `{name}` must be used in an operation"
                ));
            }
            DiagnosticData::DuplicateRootOperationType {
                name: _,
                original_operation,
                original_definition,
                redefined_operation,
                redefined_definition,
            } => {
                report.with_label_opt(
                    *original_definition,
                    format_args!("`{original_operation}` is defined here"),
                );
                report.with_label_opt(
                    *redefined_definition,
                    format_args!("`{redefined_operation}` uses the same type here"),
                );
            }
            DiagnosticData::RootOperationObjectType {
                name: _,
                describe_type,
            } => {
                report.with_label_opt(main_location, format_args!("this is {describe_type}"));
                report.with_help("Root operation type must be an object type.");
            }
            DiagnosticData::UnionMemberObjectType {
                name: _,
                describe_type,
            } => {
                report.with_label_opt(main_location, format_args!("this is {describe_type}"));
                report.with_help("Union members must be object types.");
            }
            DiagnosticData::OutputType {
                name,
                describe_type,
                type_location,
            } => {
                report.with_label_opt(
                    type_location.or(main_location),
                    format_args!("this is {describe_type}"),
                );
                report.with_help(format!("Scalars, Objects, Interfaces, Unions and Enums are output types. Change `{name}` field to return one of these output types."));
            }
            DiagnosticData::InputType {
                name,
                describe_type,
                type_location,
            } => {
                report.with_label_opt(
                    type_location.or(main_location),
                    format_args!("this is {describe_type}"),
                );
                report.with_help(format!("Scalars, Enums, and Input Objects are input types. Change `{name}` field to take one of these input types."));
            }
            DiagnosticData::VariableInputType {
                name: _,
                ty,
                describe_type,
            } => {
                report.with_label_opt(
                    ty.location().or(main_location),
                    format_args!("this is {describe_type}"),
                );
                report.with_help("objects, unions, and interfaces cannot be used because variables can only be of input type");
            }
            DiagnosticData::QueryRootOperationType => {
                report.with_label_opt(
                    main_location,
                    "`query` root operation type must be defined here",
                );
            }
            DiagnosticData::SpecifiedByOnBuiltInScalar { name } => {
                report.with_label_opt(main_location, format_args!("`{name}` is a built-in scalar"));
                report.with_help("`@specifiedBy` can only be used on custom scalars.");
            }
            DiagnosticData::UnsupportedLocation {
                name: _,
                location,
                valid_locations,
                definition_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("directive cannot be used on {location}"),
                );
                report.with_label_opt(*definition_location, "directive defined here");
                report.with_help(format!(
                    "the directive must be used in a location that the service has declared support for: {}",
                    CommaSeparated(valid_locations),
                ));
            }
            DiagnosticData::UnsupportedValueType {
                value,
                ty,
                definition_location,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!("provided value is {}", value.describe()),
                );
                report.with_label_opt(
                    *definition_location,
                    format_args!("expected type declared here as {ty}"),
                );
            }
            DiagnosticData::IntCoercionError { .. } => {
                report.with_label_opt(main_location, "cannot be coerced to a 32-bit integer");
            }
            DiagnosticData::FloatCoercionError { .. } => {
                report.with_label_opt(main_location, "cannot be coerced to a finite 64-bit float");
            }
            DiagnosticData::UniqueDirective {
                name,
                original_application,
            } => {
                report.with_label_opt(
                    *original_application,
                    format_args!("directive `@{name}` first called here"),
                );
                report.with_label_opt(
                    main_location,
                    format_args!("directive `@{name}` called again here"),
                );
            }
            DiagnosticData::MissingSubselection {
                coordinate,
                output_type,
                describe_type,
            } => {
                report.with_label_opt(
                    main_location,
                    format_args!(
                        "`{coordinate}` is {describe_type} `{output_type}` and must select fields"
                    ),
                );
            }
            DiagnosticData::InvalidFragmentTarget { name: _, ty } => {
                report.with_label_opt(
                    main_location,
                    format!("fragment declares unsupported type condition `{ty}`"),
                );
                report.with_help("fragments cannot be defined on enums, scalars and input objects");
            }
            DiagnosticData::InvalidFragmentSpread {
                name,
                type_name: _,
                type_condition,
                fragment_location,
                type_location,
            } => {
                if let Some(name) = name {
                    report.with_label_opt(
                        main_location,
                        format_args!("fragment `{name}` cannot be applied"),
                    );
                    // Only for named fragments: for inline fragments the type condition is right
                    // there
                    report.with_label_opt(
                        *fragment_location,
                        format_args!(
                            "fragment declared with type condition `{type_condition}` here"
                        ),
                    );
                } else {
                    report.with_label_opt(main_location, "inline fragment cannot be applied");
                }
                report.with_label_opt(
                    *type_location,
                    format!("type condition `{type_condition}` is not assignable to this type"),
                );
            }
            DiagnosticData::DisallowedVariableUsage {
                variable,
                variable_type,
                variable_location,
                ..
            } => {
                report.with_label_opt(
                    *variable_location,
                    format_args!(
                        "variable `${variable}` of type `{variable_type}` is declared here"
                    ),
                );
                report.with_label_opt(
                    main_location,
                    format_args!("variable `${variable}` used here"),
                );
            }
            DiagnosticData::RecursionError {} => {}
            DiagnosticData::EmptyFieldSet {
                type_name,
                type_location,
                extensions_locations,
            } => {
                Self::report_empty_type(
                    report,
                    type_name,
                    type_location,
                    extensions_locations,
                    "fields",
                );
            }
            DiagnosticData::EmptyValueSet {
                type_name,
                type_location,
                extensions_locations,
            } => {
                Self::report_empty_type(
                    report,
                    type_name,
                    type_location,
                    extensions_locations,
                    "enum values",
                );
            }
            DiagnosticData::EmptyMemberSet {
                type_name,
                type_location,
                extensions_locations,
            } => {
                Self::report_empty_type(
                    report,
                    type_name,
                    type_location,
                    extensions_locations,
                    "union member types",
                );
            }
            DiagnosticData::EmptyInputValueSet {
                type_name,
                type_location,
                extensions_locations,
            } => {
                Self::report_empty_type(
                    report,
                    type_name,
                    type_location,
                    extensions_locations,
                    "input values",
                );
            }
            DiagnosticData::ReservedName { name, .. } => {
                report.with_label_opt(name.location(), "Pick a different name here");
            }
            DiagnosticData::OneOfInputObjectFieldNonNull {
                coordinate,
                definition_location,
            } => {
                report.with_label_opt(
                    *definition_location,
                    format_args!("field `{coordinate}` defined here"),
                );
                report.with_label_opt(main_location, "remove the `!` to make this field nullable");
                report.with_help(ONE_OF_FIELD_REQUIREMENTS);
            }
            DiagnosticData::OneOfInputObjectFieldCount {
                name,
                provided_fields,
            } => {
                if provided_fields.is_empty() {
                    report.with_label_opt(main_location, "no fields provided");
                } else {
                    // Cap labels so a pathological many-field input doesn't produce a
                    // multi-kilobyte unreadable diagnostic.  Three is the threshold rustc
                    // uses for the closest analog — struct-field truncation in
                    // `rustc_hir_typeck::expr` — and the overflow goes into a single note,
                    // following the same `saturating_sub(N)` + "and N other(s)" convention.
                    const MAX_LABELED_FIELDS: usize = 3;
                    for (field_name, field_location) in
                        provided_fields.iter().take(MAX_LABELED_FIELDS)
                    {
                        report.with_label_opt(
                            *field_location,
                            format_args!("field `{field_name}` provided here"),
                        );
                    }
                    let overflow = provided_fields.len().saturating_sub(MAX_LABELED_FIELDS);
                    if overflow > 0 {
                        report.with_note(format_args!(
                            "{overflow} more {} provided",
                            if overflow == 1 { "field" } else { "fields" }
                        ));
                    }
                }
                report.with_help(format_args!(
                    "@oneOf input object `{name}` requires exactly one non-null field."
                ));
            }
            DiagnosticData::UnsupportedDefault {
                coordinate,
                default_location,
            } => {
                report.with_label_opt(
                    *default_location,
                    format_args!("default value for `{coordinate}` defined here"),
                );
                report.with_label_opt(main_location, "remove the default value");
                report.with_help(ONE_OF_FIELD_REQUIREMENTS);
            }
            DiagnosticData::OneOfDirectiveOnExtension {
                extension_location, ..
            } => {
                report.with_label_opt(*extension_location, "@oneOf applied here via extension");
                report.with_help(
                    "The @oneOf directive must be provided on the input object type definition, not an extension.",
                );
            }
            DiagnosticData::DeprecatedRequiredInputValue {
                name,
                describe,
                definition_location,
            } => {
                report.with_label_opt(main_location, "`@deprecated` used here");
                report.with_label_opt(
                    *definition_location,
                    format_args!("{describe} `{name}` defined as required here"),
                );
                report.with_help(
                    "make the type nullable or add a default value, or remove `@deprecated`.",
                );
            }
            DiagnosticData::DeprecatedImplementationField {
                interface,
                field,
                interface_field_location,
                ..
            } => {
                report.with_label_opt(main_location, "this field is deprecated");
                report.with_label_opt(
                    *interface_field_location,
                    format_args!("`{interface}.{field}` is not deprecated"),
                );
                report.with_help(format_args!(
                    "deprecate `{interface}.{field}` as well, or remove `@deprecated` from the implementing field."
                ));
            }
        }
    }

    fn report_empty_type(
        report: &mut CliReport,
        type_name: &Name,
        type_location: &Option<SourceSpan>,
        extensions_locations: &[Option<SourceSpan>],
        describe_missing_kind: &str,
    ) {
        report.with_label_opt(
            *type_location,
            format_args!("{type_name} type defined here"),
        );
        extensions_locations.iter().for_each(|location| {
            report.with_label_opt(
                *location,
                format_args!("{type_name} extension defined here"),
            );
        });
        let and_extensions_message = if !extensions_locations.is_empty() {
            " or its type extensions"
        } else {
            ""
        };
        report.with_help(format!(
            "Define one or more {describe_missing_kind} on `{type_name}`{and_extensions_message}."
        ));
    }
}

fn label_recursive_trace<T>(
    report: &mut CliReport,
    trace: &[Node<T>],
    original_name: &str,
    get_name: impl Fn(&T) -> &str,
) {
    if let Some((cyclical_application, path)) = trace.split_first() {
        let mut prev_name = original_name;
        for node in path.iter().rev() {
            let name = get_name(node);
            report.with_label_opt(
                node.location(),
                format!("`{prev_name}` references `{name}` here..."),
            );
            prev_name = name;
        }

        report.with_label_opt(
            cyclical_application.location(),
            format!(
                "`{prev_name}` circularly references `{}` here",
                get_name(cyclical_application)
            ),
        );
    }
}

struct CommaSeparated<'a, It>(&'a It);
impl<'a, T, It> fmt::Display for CommaSeparated<'a, It>
where
    T: fmt::Display,
    &'a It: IntoIterator<Item = T>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut it = self.0.into_iter();
        if let Some(element) = it.next() {
            element.fmt(f)?;
        }
        for element in it {
            f.write_str(", ")?;
            element.fmt(f)?;
        }
        Ok(())
    }
}

/// Formatter that describes a name, or describes an anonymous element if there is no name.
pub(crate) struct NameOrAnon<'a, T> {
    pub name: Option<&'a T>,
    pub if_some_prefix: &'a str,
    pub if_none: &'a str,
}
impl<T> fmt::Display for NameOrAnon<'_, T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.name {
            Some(name) => write!(f, "{} `{}`", self.if_some_prefix, name),
            None => f.write_str(self.if_none),
        }
    }
}

fn fragment_name_or_inline<T>(name: &'_ Option<T>) -> NameOrAnon<'_, T> {
    NameOrAnon {
        name: name.as_ref(),
        if_some_prefix: "fragment",
        if_none: "inline fragment",
    }
}
