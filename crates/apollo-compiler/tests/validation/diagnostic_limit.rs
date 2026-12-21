use apollo_compiler::parser::Parser;
use apollo_compiler::validation::DiagnosticList;
use apollo_compiler::ExecutableDocument;
use apollo_compiler::Schema;

const MARKER: &str = "diagnostic limit reached";
const SCHEMA: &str = "type Query { x(a: Int): Int }";

fn assert_limited(errors: &DiagnosticList, count: usize) {
    assert_eq!(errors.len(), count + 1);
    assert!(errors.is_full());
    assert!(errors.is_truncated());
    assert_eq!(errors.iter().last().unwrap().error.to_string(), MARKER);
}

#[test]
fn shared_fragment_with_no_variables_is_checked_once() {
    let schema = Schema::parse_and_validate(SCHEMA, "schema").unwrap();
    let query = "query A { ...F } query B { ...F } fragment F on Query { x(a: $v) }";
    let errors = ExecutableDocument::parse_and_validate(&schema, query, "query")
        .unwrap_err()
        .errors;
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.iter().next().unwrap().error.to_string(),
        "variable `$v` is not defined"
    );
}

#[test]
fn shared_fragment_still_checks_declared_variables() {
    let schema = Schema::parse_and_validate(SCHEMA, "schema").unwrap();
    let query = "
        query A { ...F }
        query B { ...F }
        query C($v: String) { ...F }
        fragment F on Query { x(a: $v) }
    ";
    let errors = ExecutableDocument::parse_and_validate(&schema, query, "query")
        .unwrap_err()
        .errors;
    let names: Vec<_> = errors
        .iter()
        .map(|d| d.error.unstable_error_name())
        .collect();
    assert_eq!(
        names,
        [Some("UndefinedVariable"), Some("DisallowedVariableUsage")]
    );
}

#[test]
fn shared_fragment_stops_at_the_default_limit() {
    let schema = Schema::parse_and_validate(SCHEMA, "schema").unwrap();
    for count in [99, 100, 500] {
        let mut query: String = (0..count)
            .map(|i| format!("query Q{i}($v: String) {{ ...F }}\n"))
            .collect();
        query.push_str("fragment F on Query { x(a: $v) }");
        let errors = ExecutableDocument::parse_and_validate(&schema, query, "query")
            .unwrap_err()
            .errors;
        if count == 99 {
            assert_eq!(errors.len(), 99);
            assert!(!errors.is_truncated());
        } else {
            assert_limited(&errors, 100);
        }
    }
}

#[test]
fn schema_builder_shares_one_limit_across_files_and_validation() {
    let errors = Schema::builder()
        .diagnostic_limit(2)
        .parse("}", "syntax")
        .parse("type Query { x: Missing y: Int }", "schema")
        .build_and_validate()
        .unwrap_err();
    assert_limited(&errors.errors, 2);
    assert!(errors.partial.types.contains_key("Int"));
}

#[test]
fn zero_limit_still_detects_invalid_input() {
    let mut parser = Parser::new().diagnostic_limit(0);
    parser.parse_schema(SCHEMA, "schema").unwrap();
    assert_limited(&parser.parse_ast("}", "syntax").unwrap_err().errors, 0);
    Schema::builder()
        .diagnostic_limit(0)
        .parse(SCHEMA, "schema")
        .build_and_validate()
        .unwrap();
    let errors = Schema::builder()
        .diagnostic_limit(0)
        .parse("type Query { x: Missing }", "schema")
        .build_and_validate()
        .unwrap_err()
        .errors;
    assert_limited(&errors, 0);
}

#[test]
fn parse_schema_uses_parser_limit() {
    let errors = Parser::new()
        .diagnostic_limit(1)
        .parse_schema("}}}", "schema")
        .unwrap_err()
        .errors;
    assert_limited(&errors, 1);
}

#[test]
fn merged_marker_does_not_consume_capacity() {
    let truncated = Parser::new()
        .diagnostic_limit(1)
        .parse_ast("}}", "first")
        .unwrap_err()
        .errors;
    for limit in [2, usize::MAX] {
        let mut merged = DiagnosticList::with_limit(Default::default(), limit);
        merged.merge(truncated.clone());
        merged.merge(Parser::new().parse_ast("}}", "second").unwrap_err().errors);
        assert_eq!(merged.len(), limit.min(3) + 1);
        assert_eq!(merged.is_full(), limit == 2);
        assert!(merged.is_truncated());
        assert_eq!(merged.iter().last().unwrap().error.to_string(), MARKER);
    }
}

#[test]
fn executable_builder_uses_a_configured_list() {
    let schema = Schema::parse_and_validate(SCHEMA, "schema").unwrap();
    let mut errors = DiagnosticList::with_limit(Default::default(), 2);
    ExecutableDocument::builder(Some(&schema), &mut errors)
        .parse("}", "one")
        .parse("}}", "two")
        .build();
    assert_limited(&errors, 2);
}

#[test]
fn single_operation_keeps_at_most_the_default_limit() {
    let schema = Schema::parse_and_validate(SCHEMA, "schema").unwrap();
    let query = format!("{{ {} }}", "x(bad: 1) ".repeat(1_000));
    let errors = ExecutableDocument::parse_and_validate(&schema, query, "query")
        .unwrap_err()
        .errors;
    assert_limited(&errors, 100);
}
