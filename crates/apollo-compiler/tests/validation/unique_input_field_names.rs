//! Based on graphql-js UniqueInputFieldNamesRule tests
//! https://github.com/graphql/graphql-js/blob/9c90a23dd430ba7b9db3d566b084e9f66aded346/src/validation/__tests__/UniqueInputFieldNamesRule-test.ts
use apollo_compiler::validation::Valid;
use apollo_compiler::ExecutableDocument;
use apollo_compiler::Schema;
use expect_test::expect;
use expect_test::Expect;
use std::sync::OnceLock;
use unindent::unindent;

const TEST_SCHEMA: &str = r#"
  scalar JSON

  input In {
    a: Int
    b: Int
    nested: In
  }

  directive @dir(arg: JSON) on FIELD

  type Query {
    field(arg: JSON, arg1: JSON, arg2: JSON): Int
    typed(arg: In, list: [In]): Int
  }
"#;

fn test_schema() -> &'static Valid<Schema> {
    static SCHEMA: OnceLock<Valid<Schema>> = OnceLock::new();

    SCHEMA.get_or_init(|| {
        Schema::parse_and_validate(unindent(TEST_SCHEMA), "schema.graphql").unwrap()
    })
}

#[track_caller]
fn expect_errors(query: &'static str, expect: Expect) {
    let schema = test_schema();

    let errors = ExecutableDocument::parse_and_validate(schema, unindent(query), "query.graphql")
        .expect_err("should have errors")
        .errors;
    expect.assert_eq(&errors.to_string());
}

#[test]
fn duplicate_input_object_fields() {
    expect_errors(
        r#"
      query ($v: In = { a: 1, a: 2 }) {
        valid: field(
          arg: { f1: 1, f2: 1, deep: { deep: { id: 1 }, id: 1 }, id: 1 }
          arg1: { f: true }
          arg2: { f: true }
        )
        top: field(arg: { f1: "value", f1: "value", f1: "value" })
        nested: field(arg: { f1: { f2: "value", f2: "value" } })
        typed(arg: { a: 1, a: 2 }, list: [{ a: 1 }, { b: 1, nested: { b: 1, b: 2 } }])
        directive: field @dir(arg: { a: 1, a: 2 })
        withVariable: typed(arg: $v)
      }
    "#,
        expect![[r#"
            Error: the input field `a` is provided multiple times
               ╭─[ query.graphql:1:25 ]
               │
             1 │ query ($v: In = { a: 1, a: 2 }) {
               │                   ┬     ┬  
               │                   ╰──────── previously provided `a` here
               │                         │  
               │                         ╰── `a` provided again here
               │ 
               │ Help: `a` field must only be provided once in an input object.
            ───╯
            Error: the input field `f1` is provided multiple times
               ╭─[ query.graphql:7:34 ]
               │
             7 │   top: field(arg: { f1: "value", f1: "value", f1: "value" })
               │                     ─┬           ─┬  
               │                      ╰─────────────── previously provided `f1` here
               │                                   │  
               │                                   ╰── `f1` provided again here
               │ 
               │ Help: `f1` field must only be provided once in an input object.
            ───╯
            Error: the input field `f1` is provided multiple times
               ╭─[ query.graphql:7:47 ]
               │
             7 │   top: field(arg: { f1: "value", f1: "value", f1: "value" })
               │                     ─┬                        ─┬  
               │                      ╰──────────────────────────── previously provided `f1` here
               │                                                │  
               │                                                ╰── `f1` provided again here
               │ 
               │ Help: `f1` field must only be provided once in an input object.
            ───╯
            Error: the input field `f2` is provided multiple times
               ╭─[ query.graphql:8:43 ]
               │
             8 │   nested: field(arg: { f1: { f2: "value", f2: "value" } })
               │                              ─┬           ─┬  
               │                               ╰─────────────── previously provided `f2` here
               │                                            │  
               │                                            ╰── `f2` provided again here
               │ 
               │ Help: `f2` field must only be provided once in an input object.
            ───╯
            Error: the input field `a` is provided multiple times
               ╭─[ query.graphql:9:22 ]
               │
             9 │   typed(arg: { a: 1, a: 2 }, list: [{ a: 1 }, { b: 1, nested: { b: 1, b: 2 } }])
               │                ┬     ┬  
               │                ╰──────── previously provided `a` here
               │                      │  
               │                      ╰── `a` provided again here
               │ 
               │ Help: `a` field must only be provided once in an input object.
            ───╯
            Error: the input field `b` is provided multiple times
               ╭─[ query.graphql:9:71 ]
               │
             9 │   typed(arg: { a: 1, a: 2 }, list: [{ a: 1 }, { b: 1, nested: { b: 1, b: 2 } }])
               │                                                                 ┬     ┬  
               │                                                                 ╰──────── previously provided `b` here
               │                                                                       │  
               │                                                                       ╰── `b` provided again here
               │ 
               │ Help: `b` field must only be provided once in an input object.
            ───╯
            Error: the input field `a` is provided multiple times
                ╭─[ query.graphql:10:38 ]
                │
             10 │   directive: field @dir(arg: { a: 1, a: 2 })
                │                                ┬     ┬  
                │                                ╰──────── previously provided `a` here
                │                                      │  
                │                                      ╰── `a` provided again here
                │ 
                │ Help: `a` field must only be provided once in an input object.
            ────╯
        "#]],
    );
}

#[test]
fn duplicate_fields_reported_once_per_argument() {
    expect_errors(
        r#"
      query A($x: Int) { ...F }
      query B($x: Int) { ...F }
      fragment F on Query {
        typed(arg: { a: $x, a: 1 })
        field(unknown: { a: 1, a: 2 })
      }
    "#,
        expect![[r#"
            Error: the input field `a` is provided multiple times
               ╭─[ query.graphql:4:23 ]
               │
             4 │   typed(arg: { a: $x, a: 1 })
               │                ┬      ┬  
               │                ╰───────── previously provided `a` here
               │                       │  
               │                       ╰── `a` provided again here
               │ 
               │ Help: `a` field must only be provided once in an input object.
            ───╯
            Error: the argument `unknown` is not supported by `Query.field`
                ╭─[ query.graphql:5:9 ]
                │
              5 │   field(unknown: { a: 1, a: 2 })
                │         ───────────┬───────────  
                │                    ╰───────────── argument by this name not found
                │
                ├─[ schema.graphql:12:3 ]
                │
             12 │   field(arg: JSON, arg1: JSON, arg2: JSON): Int
                │   ──────────────────────┬──────────────────────  
                │                         ╰──────────────────────── Query.field defined here
            ────╯
            Error: the input field `a` is provided multiple times
               ╭─[ query.graphql:5:26 ]
               │
             5 │   field(unknown: { a: 1, a: 2 })
               │                    ┬     ┬  
               │                    ╰──────── previously provided `a` here
               │                          │  
               │                          ╰── `a` provided again here
               │ 
               │ Help: `a` field must only be provided once in an input object.
            ───╯
        "#]],
    );
}

#[test]
fn duplicate_fields_in_schema_default_values() {
    let schema = r#"
        scalar JSON
        input In { x: Int, nested: In }
        input Defaults { a: In = { x: 1, x: 2 } }
        directive @d(a: [In] = [{ nested: { x: 1, x: 2 } }]) on FIELD
        type Query { f(a: In = { x: 1, x: 2 }, j: JSON = { y: 1, y: 2 }): Int }
    "#;

    Schema::builder()
        .validate_default_values(false)
        .parse(schema, "schema.graphql")
        .build()
        .expect("schema builds")
        .validate()
        .expect("default value validation is disabled");

    let errors = Schema::parse_and_validate(schema, "schema.graphql")
        .expect_err("duplicate fields in default values")
        .errors
        .to_string();
    assert_eq!(
        errors.matches("is provided multiple times").count(),
        4,
        "{errors}"
    );
}
