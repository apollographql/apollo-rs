use apollo_compiler::validation::DiagnosticList;
use apollo_compiler::ExecutableDocument;
use apollo_compiler::Schema;
use std::fmt::Write;

fn validate(schema: &str, document: &str) -> DiagnosticList {
    let schema = Schema::parse_and_validate(schema, "schema.graphql").unwrap();
    ExecutableDocument::parse_and_validate(&schema, document, "query.graphql")
        .expect_err("document should be invalid")
        .errors
}

#[test]
fn fragment_errors_are_reported_once_when_spread_by_many_operations() {
    let mut document = String::new();
    for i in 0..20 {
        writeln!(document, "query Q{i} {{ ...F }}").unwrap();
    }
    document.push_str("fragment F on Query { g1: g g2: g g3: g g4: g g5: g }\n");

    let errors = validate("type Query { g(x: Int!): Int }", &document);
    assert_eq!(errors.len(), 5, "{errors}");
}

#[test]
fn nested_fragment_cycle_is_reported_once_when_spread_by_many_operations() {
    let document = r#"
query A { ...F }
query B { ...F }
fragment F on Query { ...G }
fragment G on Query { g(x: 1) ...G }
"#;
    let errors = validate("type Query { g(x: Int!): Int }", document);
    assert_eq!(errors.len(), 1, "{errors}");
}

#[test]
fn fragment_variable_usages_are_checked_per_operation() {
    let document = r#"
query Defined($x: Int!) { ...F }
query Undefined { ...F }
query WrongType($x: String!) { ...F }
fragment F on Query { ...G }
fragment G on Query { g(x: $x) h @skip(if: $x) }
"#;
    let errors = validate("type Query { g(x: Int!): Int h: Int }", document);
    let messages: Vec<String> = errors.iter().map(|e| e.error.to_string()).collect();
    assert_eq!(
        messages,
        [
            "variable `$x` of type `String!` cannot be used for argument `x` of type `Int!`",
            "variable `$x` is not defined",
            "variable `$x` of type `Int!` cannot be used for argument `if` of type `Boolean!`",
            "variable `$x` of type `String!` cannot be used for argument `if` of type `Boolean!`",
            "variable `$x` is not defined",
        ],
    );
}
