use crate::ast;
use crate::schema;
use crate::validation::diagnostics::DiagnosticData;
use crate::validation::DiagnosticList;
use crate::Node;

pub(crate) fn validate_scalar_definition(
    diagnostics: &mut DiagnosticList,
    schema: &crate::Schema,
    scalar_def: &Node<schema::ScalarType>,
) {
    if scalar_def.is_built_in() {
        // `@specifiedBy` must not appear on built-in scalar types.
        // https://spec.graphql.org/October2021/#sec--specifiedBy
        for directive in scalar_def.directives.get_all("specifiedBy") {
            diagnostics.push(
                directive.location(),
                DiagnosticData::SpecifiedByOnBuiltInScalar {
                    name: scalar_def.name.clone(),
                },
            );
        }
    } else {
        super::directive::validate_directives(
            diagnostics,
            Some(schema),
            scalar_def
                .directives
                .iter()
                .map(|component| &component.node),
            ast::DirectiveLocation::Scalar,
            // scalars don't use variables
            Default::default(),
        );
    }
}
