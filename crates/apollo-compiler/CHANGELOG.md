# Changelog

All notable changes to `apollo-compiler` will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

# [x.x.x] (unreleased) - 2026-mm-dd

## Fixes

- **Accept JSON numbers like `1.0` for `Int` and `ID` variables - [DaleSeo], [issue/1211]**

  JSON doesn't tell integers and floats apart, so the spec treats a number
  with an empty fractional part as an integer input value. Variables like
  `{"x": 1.0}` for an `Int` or `ID` used to fail coercion. They now coerce to
  the integer `1`. Fractional and out-of-range numbers are still rejected.

[DaleSeo]: https://github.com/DaleSeo
[issue/1211]: https://github.com/apollographql/apollo-rs/issues/1211

# [2.0.0-beta.5](https://crates.io/crates/apollo-compiler/2.0.0-beta.5) - 2026-12-15

## Fixes

- **Skip the default value cycle check when default value validation is disabled - [tninesling], [pull/1200]**

  `SchemaBuilder::validate_default_values(false)` now also turns off the
  `InputObjectDefaultValueHasCycle()` check added in 2.0.0-beta.4.

- **Count subscription root fields by response name - [tninesling], [pull/1201]**

  A subscription that selects the same root field twice under one response
  name, such as `newMessage { body }` alongside
  `... on Subscription { newMessage { sender } }`, was rejected as having
  multiple root fields. It is now accepted, as the spec counts response names.

- **Report undefined variables in custom scalar objects - [tninesling], [pull/1202]**

  Variables inside an object literal passed to a custom scalar, like
  `{ s(a: { x: $u }) }`, were never checked. Undefined variables there are
  now reported. Documents that were previously valid may now fail validation.

- **Reject duplicate fields in schema default values - [tninesling], [pull/1203]**

  Default values on arguments and input fields in SDL, like
  `input D { a: In = { x: 1, x: 2 } }`, are now checked for duplicate input
  fields. The check is skipped when `SchemaBuilder::validate_default_values(false)`
  is set. Schemas that were previously valid may now fail validation.

[tninesling]: https://github.com/tninesling
[pull/1200]: https://github.com/apollographql/apollo-rs/pull/1200
[pull/1201]: https://github.com/apollographql/apollo-rs/pull/1201
[pull/1202]: https://github.com/apollographql/apollo-rs/pull/1202
[pull/1203]: https://github.com/apollographql/apollo-rs/pull/1203

# [2.0.0-beta.4](https://crates.io/crates/apollo-compiler/2.0.0-beta.4) - 2026-12-14

## Features

- **Validate that input object default values do not form a cycle - [tninesling], [pull/1191]**

  Schema validation now implements the spec's
  [`InputObjectDefaultValueHasCycle()`](https://spec.graphql.org/September2026/#InputObjectDefaultValueHasCycle())
  rule. A schema like `input A { a: A = {} }` is reported as invalid.

## Fixes

- **Limit nesting depth in input coercion - [tninesling], [pull/1192]**

  Coercion now returns an error when an input value, including the default
  values it pulls in, nests more than 128 levels deep.

- **Reject duplicate fields in input object values - [tninesling], [pull/1175]**

  The spec's Input Object Field Uniqueness rule requires each field in an
  input object value to be provided at most once. Values like
  `{ f(o: { a: 1, a: 2 }) }` were accepted before and are now rejected with a
  new validation error. This applies at any nesting depth in executable
  documents, covering field and directive arguments and variable default
  values, and in directive arguments in SDL. Object values passed to custom
  scalars are checked too. Default values in schema definitions are not
  checked yet. Documents that were previously valid may now fail validation.

- **Compare list argument lengths when merging fields - [tninesling], [pull/1175]**

  Field merging requires fields with the same response name to have identical
  arguments. List arguments of different lengths, such as
  `{ f(a: [1]) f(a: [1, 2]) }`, were treated as identical when one list was a
  prefix of the other. They are now reported as conflicting arguments.
  Documents that were previously valid may now fail validation.

- **Do not treat a `null` variable default as satisfying a non-null position - [tninesling], [pull/1175]**

  A nullable variable may be used where a non-null value is expected only if
  it has a default value that is not `null`. A `null` default counted as a
  default, so `query ($v: Int = null) { g(x: $v) }` with `x: Int!` was
  accepted. It is now rejected with the existing variable usage error.
  Documents that were previously valid may now fail validation.

- **Check variables nested in lists and input objects - [tninesling], [pull/1176]**

  A variable inside a list or input object value was only checked for the right
  named type, so `list(x: [$v])` with `$v: Int` and `x: [Int!]` was accepted.
  Nested variables now get the same nullability and list checks as variables
  passed directly to an argument. Documents that relied on this may now fail
  validation.

  Disallowed variable usage errors now point at the variable (`$v`) instead of
  the whole argument (`x: $v`). A nested variable with the wrong named type now
  gets the variable usage error instead of "expected value of type ...".

## Maintenance

- **Copy input objects once in variable coercion - [tninesling], [pull/1188]**

  `coerce_variable_values` cloned each input object before coercing its
  fields, so nested objects were copied once per level. Each value is now
  copied once.

- **Hash repeated arguments without cancelling them out - [tninesling], [pull/1190]**

  The order-independent hash for arguments combined items with XOR, so an
  item listed twice contributed nothing.

- **Share argument values in conflicting field argument diagnostics - [tninesling], [pull/1186]**

  The diagnostic now references the argument values in the document instead of
  copying them.

[tninesling]: https://github.com/tninesling
[pull/1175]: https://github.com/apollographql/apollo-rs/pull/1175
[pull/1176]: https://github.com/apollographql/apollo-rs/pull/1176
[pull/1186]: https://github.com/apollographql/apollo-rs/pull/1186
[pull/1188]: https://github.com/apollographql/apollo-rs/pull/1188
[pull/1190]: https://github.com/apollographql/apollo-rs/pull/1190
[pull/1191]: https://github.com/apollographql/apollo-rs/pull/1191
[pull/1192]: https://github.com/apollographql/apollo-rs/pull/1192

# [2.0.0-beta.3](https://crates.io/crates/apollo-compiler/2.0.0-beta.3) - 2026-12-09

> Important: 1 breaking change below, indicated by **BREAKING**

## BREAKING

- **Use foldhash instead of ahash for hash-based collections - [tninesling], [pull/1166]**

  The collection aliases in `apollo_compiler::collections` now use
  `foldhash::fast::RandomState` as their hasher instead of
  `ahash::RandomState`. Code that names the hasher type, or builds these
  collections with `with_hasher(ahash::RandomState::new())`, must switch to
  `foldhash::fast::RandomState` or use `Default::default()`.

  foldhash is faster for the short keys GraphQL names produce. Hash-heavy
  work, like overlapping field validation and field lookups in large schemas,
  is about 20% faster.

## Fixes

- **Coerce `ID` variables above `i64::MAX` - [dariuszkuc], [pull/1177]**

  `coerce_variable_values` rejected integer `ID` values that only fit in a
  `u64`, such as `9223372036854775808`. Integer literals of any size were
  already accepted for `ID`, so variables now accept integers up to `u64::MAX`.

- **Show schema labels in errors from building executable documents and field sets - [Pajn], [pull/1158]**

  Errors from building an executable document or field set can point into the
  schema, for example to the definition of a type that a selection does not
  match. The diagnostic list returned by `ExecutableDocument::parse`,
  `ast::Document::to_executable`, `ast::Document::to_executable_validate`,
  `ExecutableDocumentBuilder::build` with a schema, `FieldSet::parse` and
  `FieldSet::parse_and_validate` did not contain the schema's sources, so that
  label was dropped when rendering and ariadne printed "Unable to fetch source"
  to stderr. These now render the same as `ExecutableDocument::parse_and_validate`.
  The built document's or field set's own `sources` field still contains only
  its own files.

- **Count reused fragments in the introspection depth check - [tninesling], [pull/1171]**

  A fragment spread for the second time was counted as shallower than it is,
  so an introspection query could nest lists through reused fragments past the
  depth limit that the same query written inline would hit. Reused fragments
  now count the same as inline selections.

- **Validate each fragment definition once per document - [tninesling], [pull/1172]**

  Fragment definitions were validated again for every operation that spread
  them, so a document with many operations sharing a fragment reported each of
  the fragment's errors once per operation and repeated the fragment cycle
  check each time. Fragment definitions are now validated once. Variable usages
  inside fragments still depend on the operation and are checked against each
  operation's variable definitions as before.

- **Speed up the recursive directive definition check - [tninesling], [pull/1173]**

  Validating a directive definition explored each input type once for every path
  that reached it through the directive's arguments. When input types referenced
  the same type through several fields, this grew exponentially with the depth of
  the chain. Each type and directive is now explored once per directive
  definition.

  The "too much nesting" error now only applies to the first path that reaches a
  type, so some schemas with a deep chain to an already explored type are now
  accepted.

## Maintenance

- **Convert the CST to the AST from rowan green nodes - [tninesling], [pull/1165]**

  Parsing a document into the AST no longer allocates a rowan cursor for every
  CST node it visits. On the supergraph benchmark, `ast::Document::parse` is
  ~22% faster with jemalloc and makes ~43% fewer allocations.

  This uses new apollo-parser APIs, so this release requires apollo-parser
  0.9.0-beta.3.

[pull/1158]: https://github.com/apollographql/apollo-rs/pull/1158
[pull/1165]: https://github.com/apollographql/apollo-rs/pull/1165
[pull/1166]: https://github.com/apollographql/apollo-rs/pull/1166
[pull/1171]: https://github.com/apollographql/apollo-rs/pull/1171
[pull/1172]: https://github.com/apollographql/apollo-rs/pull/1172
[pull/1173]: https://github.com/apollographql/apollo-rs/pull/1173
[pull/1177]: https://github.com/apollographql/apollo-rs/pull/1177
[dariuszkuc]: https://github.com/dariuszkuc
[Pajn]: https://github.com/Pajn
[tninesling]: https://github.com/tninesling

# [2.0.0-beta.2](https://crates.io/crates/apollo-compiler/2.0.0-beta.2) - 2026-10-21

> Important: 3 breaking changes below, indicated by **BREAKING**

## BREAKING

- **Support empty selection sets - [tninesling], [pull/1116]**

  The September 2026 specification allows a selection set to be empty
  ([graphql-spec#1227]), so `{ human {} }` is valid when `human` has a
  composite type.

  - `ast::Field.selection_set` is now `Option<Vec<Selection>>` and
    `executable::Field.selection_set` is now `Option<SelectionSet>`. `None` is
    a leaf field written without braces; `Some` with no selections is
    `field {}`. Code that built leaf fields with an empty selection set must
    use `None`, otherwise the field prints as `field {}`.
  - `executable::Field::new` creates a field with no subselection.
    `with_selection` and `with_selections` create the subselection on first
    use, and the new `selection_set_mut` does the same for in-place edits.
  - Validation checks whether a subselection is present rather than whether
    it is empty: `human {}` on an object type is valid, `name {}` on a scalar
    is an error.
  - The serializer prints `{}` for a present but empty subselection, so
    documents round-trip.

- **Support directives on directive definitions - [TylerBloom], [pull/1111]**

  The September 2026 specification allows directives to be applied to directive
  definitions themselves ([graphql-spec#1206]):

  ```graphql
  directive @example @deprecated(reason: "no longer supported") on FIELD
  ```

  - `ast::DirectiveDefinition` gains a `directives: DirectiveList` field. Code
    that constructs this struct with a literal must add it.
  - `ast::DirectiveLocation` gains a `DirectiveDefinition` variant, so
    exhaustive matches on that enum must be updated.

  Applied directives are validated against the `DIRECTIVE_DEFINITION` location,
  and are included in the recursive-directive-definition cycle check.
  The built-in `@deprecated` definition now allows `DIRECTIVE_DEFINITION`.

- **Add `ast::DirectiveExtension` - [TylerBloom], [pull/1111]**

  The September 2026 specification adds a directive extension ([graphql-spec#1206]):

  ```graphql
  extend directive @example @deprecated(reason: "no longer supported")
  ```

  `ast::Definition` gains a `DirectiveExtension(Node<DirectiveExtension>)`
  variant, so exhaustive matches on that enum must be updated.

  A directive extension's directives are merged into the matching directive
  definition, tracking their origin through `Node`'s `ExtensionId` the same way
  type extensions do. `DirectiveDefinition` gains `extensions()` and
  `iter_extension_ids()` accessors for that origin, matching the other
  extendable schema types, and serializing a `Schema` re-emits
  `extend directive` blocks instead of folding them into the definition.
  The extension may appear before the definition it extends.
  Extending a directive that is never defined is a new build error,
  `directive extension for undefined directive`. Unlike other extension kinds,
  this is an error even under `SchemaBuilder::adopt_orphan_extensions()`: a
  directive definition's locations are mandatory, so there is no
  empty-but-valid definition to adopt the extension into.

## Features

- **Introspect directive deprecation - [TylerBloom], [pull/1111]**

  Following Appendix D of the September 2026 specification:

  - `__Directive` gains `isDeprecated: Boolean!` and `deprecationReason: String`.
  - `__Schema.directives` gains an `includeDeprecated: Boolean! = false`
    argument, and now excludes deprecated directives unless it is set.
  - `__DirectiveLocation` gains a `DIRECTIVE_DEFINITION` value.

## Fixes

- **`ast::Definition::directives()` returns a directive definition's directives - [TylerBloom], [pull/1111]**

  It previously always returned an empty list for
  `Definition::DirectiveDefinition`.

- **Reject input objects with unbreakable cycles through @oneOf - [tninesling], [pull/1114]**

  Input object cycle validation now follows `InputObjectHasUnbreakableCycle()`
  from the September 2026 specification ([graphql-spec#1211]). Previously,
  `@oneOf` cycles that did not pass back through the type being validated were
  missed, such as three `@oneOf` types that each reference the other two.
  Input objects that only lead into such a cycle are now rejected too.

  The error message changed from `` `X` input object cannot reference itself ``
  to `` `X` input object cannot be constructed because of an unbreakable cycle ``,
  and its labels now name the input object types in the cycle instead of the
  fields that reference them.
  Long acyclic chains of input objects no longer report `contains too much
  nesting`, since the check no longer recurses.

## Maintenance

- **Update `serial_test` dev-dependency to v4 - [pull/1073]**

  Dev-dependency only; no effect on library consumers. Note that building the
  apollo-rs test suite now requires rustc 1.93.1 or newer.

[pull/1073]: https://github.com/apollographql/apollo-rs/pull/1073
[pull/1111]: https://github.com/apollographql/apollo-rs/pull/1111
[pull/1114]: https://github.com/apollographql/apollo-rs/pull/1114
[pull/1116]: https://github.com/apollographql/apollo-rs/pull/1116
[graphql-spec#1206]: https://github.com/graphql/graphql-spec/pull/1206
[graphql-spec#1211]: https://github.com/graphql/graphql-spec/pull/1211
[graphql-spec#1227]: https://github.com/graphql/graphql-spec/pull/1227
[TylerBloom]: https://github.com/TylerBloom
[tninesling]: https://github.com/tninesling

# [2.0.0-beta.1](https://crates.io/crates/apollo-compiler/2.0.0-beta.1) - 2026-08-28

> Important: 2 breaking changes below, indicated by **BREAKING**

## BREAKING

- **Replace `Component<T>` with `Node<T>` for schema types - [tninesling], [pull/1090], [pull/1091], [pull/1092]**

  The `Component<T>`, `ComponentName`, and `ComponentOrigin` types have been
  removed. All origin tracking now lives in `Node<T>`'s header via
  `Option<ExtensionId>`, a new niche-optimized 8-byte type that uses Arc
  pointer identity for equality. Migration:

  - `Component<T>` → `Node<T>`
  - `ComponentName` → `Node<Name>`
  - `Name::to_component()` → `Name::to_node()`
  - `iter_origins()` → `iter_extension_ids()`
  - `schema::DirectiveList` is now unified with `ast::DirectiveList`
    (`Vec<Node<Directive>>`)

- **Order-independent equality for directive locations - [tninesling], [pull/1098]**

  `DirectiveDefinition.locations` is now an `IndexSet<DirectiveLocation>`
  instead of `Vec<DirectiveLocation>`, matching the GraphQL spec's treatment
  of directive locations as an unordered set. Custom `Hash` impl added for
  `DirectiveDefinition` since `IndexSet` does not implement `Hash`.

## Features

- **Order-independent equality for argument fields - [tninesling], [pull/1101]**

  Structures containing arguments now use custom `PartialEq` implementations
  that compare arguments regardless of order, matching the spec's treatment
  of argument lists as unordered named collections. Duplicate arguments are
  still held until validation time for proper error reporting.

[pull/1090]: https://github.com/apollographql/apollo-rs/pull/1090
[pull/1091]: https://github.com/apollographql/apollo-rs/pull/1091
[pull/1092]: https://github.com/apollographql/apollo-rs/pull/1092
[pull/1098]: https://github.com/apollographql/apollo-rs/pull/1098
[pull/1101]: https://github.com/apollographql/apollo-rs/pull/1101
[tninesling]: https://github.com/tninesling

# [2.0.0-beta.0](https://crates.io/crates/apollo-compiler/2.0.0-beta.0) - 2026-08-21

> Important: 3 breaking changes below, indicated by **BREAKING**

## BREAKING

- **Rename APIs to follow September 2025 specification terminology - [tninesling], [pull/1080]**

  - `executable::Field::response_key()` is now `response_name()`, following
    the spec’s "response key" → "response name" rename.
  - `resolvers::FieldError` is now `resolvers::ExecutionError`, following the
    spec’s "field error" → "execution error" rename.

- **Add `description` fields to executable definition types - [goto-bus-stop], [pull/974]**

  Descriptions on operation definitions, fragment definitions, and variable
  definitions are now parsed and serialized, as described by the latest
  GraphQL spec draft ([graphql-spec#1170]). New fields:

  - `apollo_compiler::ast::OperationDefinition::description`
  - `apollo_compiler::ast::FragmentDefinition::description`
  - `apollo_compiler::ast::VariableDefinition::description`
  - `apollo_compiler::executable::Operation::description`
  - `apollo_compiler::executable::Fragment::description`

  Code that constructs these structures directly needs to add
  `description: None` (or a description!). A description on a query shorthand
  (bare braced selection set) is a parse error.

- **September 2025 validation and execution rules - [tninesling], [pull/1082], [pull/1087]**

  - Default values of arguments and input object fields are now validated
    against their type’s input coercion rules ([issue/928]), and
    `InputObjectDefaultValueHasCycle` rejects cyclic default values.
    `SchemaBuilder::validate_default_values(bool)` allows opting out for
    schemas with known mistyped defaults.
  - `@deprecated` must not appear on required (non-null without a default)
    arguments or input object fields.
  - `IsValidImplementation`: an implementing field must not be deprecated when
    the interface field it implements is not deprecated.
  - At execution time, default values are coerced (applying defaults of nested
    input object fields) instead of being used verbatim.
  - `ID` results that are numeric are serialized as strings.

[issue/928]: https://github.com/apollographql/apollo-rs/issues/928

## Features

- **Implement `@oneOf` input objects - [abernix], [issue/882], [pull/1030]**

  Adds full support for the [`@oneOf` RFC](https://github.com/graphql/graphql-spec/pull/825)
  as defined in the GraphQL draft specification (§3.10.1 OneOf Input Objects).

  - `directive @oneOf on INPUT_OBJECT` is now a built-in directive definition.
  - `__Type.isOneOf: Boolean!` introspection field is now exposed for all types
    (returns `true` only for `@oneOf` input objects).
  - New schema validation rules (enforced in `Schema::parse_and_validate`):
    - All fields of a `@oneOf` input object must be nullable.
    - No field of a `@oneOf` input object may have a default value.
  - New executable-document validation rules (enforced in `ExecutableDocument::parse_and_validate`):
    - A literal `@oneOf` input object value must supply exactly one non-null field.
    - A variable used at a `@oneOf` field position must be declared with a
      non-null type (e.g. `String!`, not `String`).  This falls out of the
      spec 5.8.5 rework in Fixes below — `@oneOf` field positions are treated
      as non-null when checking variable usages.
  - Runtime input coercion (`coerce_variable_values`) now also enforces the
    "exactly one non-null field" invariant for `@oneOf` types.
  - `InputObjectType::is_one_of() -> bool` convenience method added.

- **`Component<T>`, `ComponentName`, and `ComponentOrigin` are removed; `Node<T>` now tracks extension origin via `Option<ExtensionId>`** ([#851](https://github.com/apollographql/apollo-rs/issues/851))

  Every `Node<T>` now carries an optional `ExtensionId` in its header alongside
  the source location, so the `Component<T>` wrapper is no longer needed.
  There is now a single `DirectiveList` type: `schema::DirectiveList` is a
  re-export of `ast::DirectiveList`, so functions can take a directive list
  from either a schema or an executable document.

  Extension IDs are only meaningful for schema components. Nodes in executable
  documents (and nodes created programmatically) have `extension_id() == None`.

  Migration guide:

  - `component.node` → the component itself (it *is* the `Node` now)
  - `component.origin.extension_id()` → `node.extension_id()`
  - `node.to_component(origin)` → `node.with_extension_id(id)` or `node.clone()`
  - `name.to_component(origin)` → `name.to_node(Option<ExtensionId>)`
  - `component_name.name` → the `Node<Name>` derefs to `Name`
  - `schema::DirectiveList::iter_ast()` → `.iter()`
  - `ty.iter_origins()` → `ty.iter_extension_ids()`
  - `ExtensionId` is re-exported from both the crate root and the `schema` module.

  Note that setting an extension ID with `with_extension_id`/`set_extension_id`
  on a shared `Node` clones the inner value (copy-on-write, like `make_mut`).

- **Built-in schema follows the September 2025 specification - [tninesling], [pull/1080]**

  - `includeDeprecated` introspection arguments are now non-null
    `Boolean! = false`.
  - `@deprecated` is now declared with `reason: String!`, so explicit
    `reason: null` arguments are no longer valid.

  Spec documentation links throughout the crate now point to the
  [September 2025](https://spec.graphql.org/September2025/) edition.

- **Validate `@defer` directive usage - [duckki], [pull/1069]**

  Adds validation for the `@defer` rules from the GraphQL Defer & Stream draft
  ([graphql-spec#1110]). apollo-compiler previously had no `@defer` validation,
  so operations the spec forbids passed silently.

  Three rules are validated, matching graphql-js’s `specifiedRules`:

  - Every `@defer(label:)` value must be a static string (not a variable) and
    unique across the document.
  - `@defer` is not allowed on root selections of `mutation` or `subscription`
    operations.
  - Inside a `subscription`, any `@defer` not statically removed by
    `@skip`/`@include` must be disable-able via an `if` argument set to `false`
    or a variable.

  `@defer` is not a built-in directive in apollo-compiler, so a schema using it
  must declare the directive. `@stream` is out of scope.

## Fixes

- **Apply spec rule 5.8.5 to nested variable usages - [abernix], [pull/1030]**

  `value_of_correct_type` previously compared only inner named types for
  nested variables — nullability and list-shape mismatches at list-value
  entries and input-object-field positions were silently accepted.  Now the
  full [`is_variable_usage_allowed`](https://spec.graphql.org/draft/#sec-All-Variable-Usages-are-Allowed)
  check runs against the innermost position, and mismatches surface as
  `DisallowedVariableUsage` with argument/field context.

  Note: operations that previously passed validation but violated this rule
  will now report errors.

- **Align resolver-based execution and input coercion with the GraphQL spec - [duckki], [pull/1089]**

  Fixes several spec conformance issues in `apollo_compiler::resolvers`
  execution, found by auditing it against the GraphQL specification and the
  graphql-js reference implementation:

  - An input object field whose value is a variable with no runtime value now
    uses the field’s default value, or is omitted when it has no default.
    Previously the field was set to explicit `null`, which is semantically
    different and skipped defaults.
  - A resolver error for a list item with a nullable item type now nullifies
    only that item instead of the whole list. Items with non-null types still
    propagate the error to the list position.
  - Variables nested inside custom scalar argument literals (like
    `arg: {id: $var}` for a JSON-like scalar) are now replaced with their
    runtime values. Previously they raised a spurious execution error flagged
    as a suspected validation bug.
  - A `@skip` or `@include` directive whose `if` argument resolves to `null`
    (possible with a nullable variable that has a non-null default value) now
    raises an execution error, like in graphql-js. Previously the directive
    was silently ignored.
  - Integer variable values for `Float` inputs are now accepted up to and
    including 2⁵³ − 1, the largest integer magnitude that is exactly
    representable as an IEEE 754 double. The boundary value was previously
    rejected by an off-by-one.

  Also documents that execution of remaining sibling fields and list items is
  canceled when an execution error propagates through a non-null position,
  matching graphql-js.

- **Validate that root operations use different types - [tninesling], [pull/1071]**

  The schema validator now rejects schemas where multiple root operation types
  (query, mutation, subscription) resolve to the same object type.

- **Preserve source location for adopted orphan type extensions - [dariuszkuc], [pull/1041]**

  When `adopt_orphan_extensions` synthesized a type from orphan extensions,
  the resulting node had no source location. The synthesized type now uses
  the first extension’s source location.

[abernix]: https://github.com/abernix
[dariuszkuc]: https://github.com/dariuszkuc
[duckki]: https://github.com/duckki
[goto-bus-stop]: https://github.com/goto-bus-stop
[graphql-spec#1110]: https://github.com/graphql/graphql-spec/pull/1110
[graphql-spec#1170]: https://github.com/graphql/graphql-spec/pull/1170
[issue/882]: https://github.com/apollographql/apollo-rs/issues/882
[pull/974]: https://github.com/apollographql/apollo-rs/pull/974
[pull/1030]: https://github.com/apollographql/apollo-rs/pull/1030
[pull/1041]: https://github.com/apollographql/apollo-rs/pull/1041
[pull/1069]: https://github.com/apollographql/apollo-rs/pull/1069
[pull/1071]: https://github.com/apollographql/apollo-rs/pull/1071
[pull/1080]: https://github.com/apollographql/apollo-rs/pull/1080
[pull/1082]: https://github.com/apollographql/apollo-rs/pull/1082
[pull/1087]: https://github.com/apollographql/apollo-rs/pull/1087
[pull/1089]: https://github.com/apollographql/apollo-rs/pull/1089

# [1.32.0](https://crates.io/crates/apollo-compiler/1.32.0) - 2026-05-14

## Features

- **Introduce `ExecutableDocumentBuilder` for operations with multiple sources - [trevor-scheer], [pull/1017]**

  Adds an `ExecutableDocumentBuilder` that follows the same pattern as
  `SchemaBuilder`, letting callers assemble an `ExecutableDocument` from
  multiple sources before validation. API additions:

  - `ExecutableDocumentBuilder` with `new()`, `add_ast_document()`, `parse()`,
    and `build()` methods.
  - `ExecutableDocument::builder()` convenience constructor.
  - `Parser::parse_into_executable_builder()` for multi-file parsing.

  ```rust
  use apollo_compiler::{Schema, ExecutableDocument};
  use apollo_compiler::validation::DiagnosticList;

  let schema_src = "type Query { user: User } type User { id: ID }";
  let schema = Schema::parse_and_validate(schema_src, "schema.graphql").unwrap();

  let mut errors = DiagnosticList::new(Default::default());
  let doc = ExecutableDocument::builder(Some(&schema), &mut errors)
      .parse("query GetUser { user { id } }", "query1.graphql")
      .parse("query GetMore { user { id } }", "query2.graphql")
      .build();

  assert!(errors.is_empty());
  assert_eq!(doc.operations.named.len(), 2);
  ```

## Fixes

- **Validate interface field type covariance per GraphQL spec - [dariuszkuc], [pull/1036]**

  Implements the `IsValidImplementationFieldType` rule from the GraphQL spec.
  Previously, apollo-compiler only checked that implementing types contained
  all fields required by their interfaces but did not verify that implementing
  field types were valid subtypes. Schemas such as the following now correctly
  fail validation:

  ```graphql
  interface Foo { x: String! }
  type Bar implements Foo { x: String }
  ```

  The new check covers non-null covariance, list item covariance, named-type
  subtyping (object/interface hierarchy), argument-name parity, argument-type
  invariance, and rejects extra non-null arguments on the implementing field.

  Note: schemas that previously passed validation but violated this rule will
  now report errors.

## Maintenance

- **Fix collapsible-match clippy warnings - [lrlna], [pull/1035]**

[lrlna]: https://github.com/lrlna
[trevor-scheer]: https://github.com/trevor-scheer
[pull/1017]: https://github.com/apollographql/apollo-rs/pull/1017
[pull/1035]: https://github.com/apollographql/apollo-rs/pull/1035
[pull/1036]: https://github.com/apollographql/apollo-rs/pull/1036

# [1.31.1](https://crates.io/crates/apollo-compiler/1.31.1) - 2026-02-20

## Fixes

- **Correct error report formatting with multi-byte UTF-8 characters - [DaleSeo], [pull/1023].**
  Picks up the apollo-parser fix for incorrect byte-offset spans, which could
  cause panics or garbled error labels on schemas/queries containing CJK text or
  emoji. Fixes [#450].

## Maintenance

- **Update `ariadne` dependency to 0.6.0 - [pull/1013].**

[DaleSeo]: https://github.com/DaleSeo
[pull/1023]: https://github.com/apollographql/apollo-rs/pull/1023
[pull/1013]: https://github.com/apollographql/apollo-rs/pull/1013
[#450]: https://github.com/apollographql/apollo-rs/issues/450

# [1.31.0](https://crates.io/crates/apollo-compiler/1.31.0) - 2025-11-10

## Features

- **Allow coercing Int variables to Float - [tninesling], [pull/1011]**

  The GraphQL spec allows coercing Int values to Float in input positions (see
  [input coercion]). There are a couple things to note about this.

  - Strings are not allowed to be coerced in this position, even if they are
    numeric.
  - Ints can only be converted to Float when they are "representable by finite
    IEEE 754" floating point numbers.

  Since an IEEE 754 floating point double (f64) has 53 bits of precision, it can
  safely represent up to the value 2^53 - 1 as a finite value. Beyond that, the
  round trip from integer to float and back will lose information. This is
  represented with a new `MAX_SAFE_INT` constant which is often included in
  other languages like JavaScript's `Number.MAX_SAFE_INT`. When, we encounter an
  Int variable in a Float position, we ensure that its value is finitely
  representable.

  There is some nuance in that the spec does not say all floats have to be
  within this range. So, this implementation allows explicitly passed floats
  which are greater than that bound, only applying the integer conversion limit
  when coercing a value.

## Fixes

- **Validate missing fragments when parsing standalone executable documents - [Abdel-Monaam-Aouini], [pull/1003]**

  When validating standalone executable documents, the use of undefined fragment
  definitions will return a validation error. Previously, executable documents
  like the following would pass validation without errors, despite
  `CompanyFragment` being undefined.

  ```graphql
  query {
    company {
      user {
        ...UserFragment
      }
      ...CompanyFragment
    }
  }
  fragment UserFragment on User {
    id
    name
  }
  ```

## Maintenance

- **Add benchmark for parsing and validation when a type has many extensions  [tninesling], [pull/1011]**

  Introduces a new benchmark for query parsing and validation when a type has
  many extensions. We made an update in `apollo-compiler@1.28.0` to expose
  `.iter_origins()` for AST nodes, and we reimplemented `.extensions()` in
  terms of `.iter_origins()`. We were concerned that this may have caused a
  performance regression in parsing, but running this new benchmark against
  `main` with `1.28.0` as the base indicates no change in performance.

[Abdel-Monaam-Aouini]: https://github.com/Abdel-Monaam-Aouini
[input coercion]: https://spec.graphql.org/September2025/#sec-Float.Input-Coercion
[pull/1003]: https://github.com/apollographql/apollo-rs/pull/1003
[pull/1011]: https://github.com/apollographql/apollo-rs/pull/1011

# [1.30.0](https://crates.io/crates/apollo-compiler/1.30.0) - 2025-08-27

## Features

- **Add `ignore_builtin_redefinitions` method to `SchemaBuilder`- [dariuszkuc], [pull/990] and [pull/994]**

  This allows input SDL to contain built-in types.

  The following SDL will result in a validation error, for example:

  ```rust
    let schema = r#"
      type __Directive {
        name: String!
        description: String!
        isRepeatable: String!
        args: __InputValue
        locations: String!
      }
      type Query {
        foo: String
      }
      "#;

    let valid = Schema::parse_and_validate(schema, "schema.graphql")?
  ```

  Error:

  ```shell
    Error: the type `__Directive` is defined multiple times in the schema
      ╭─[ built_in.graphql:87:6 ]
      │
   87 │ type __Directive {
      │      ─────┬─────  
      │           ╰─────── previous definition of `__Directive` here
      │
      ├─[ schema.graphql:2:6 ]
      │
    2 │ type __Directive {
      │      ─────┬─────  
      │           ╰─────── `__Directive` redefined here
      │ 
      │ Help: remove or rename one of the definitions, or use `extend`
  ────╯
  ```

  However, when using the `ignore_builtin_redefinitions` method, this successfully passes validation given the same schema:

  ```rust
    let builder = SchemaBuilder::new().ignore_builtin_redefinitions();
    let _ = builder
        .parse(schema, "schema.graphql")
        .build()
        .expect("schema parsed successfully");
  ```

## Fixes

- **Fix handling of orphan root type extensions - [dariuszkuc], [pull/993](#993)**
  
  `SchemaBuilder`'s `adopt_orphan_extensions` method allows users to define type
  extensions without an existing type definition. But before this fix, orphan
  `RootTypeOperation` extensions would result in an invalid schema despite
  `adopt_orphan_extensions` being enabled. Using this method now generates a
  valid schema for all lone extensions.

- **Fix directive definition validation with nested types arguments - [dariuszkuc], [pull/987](#987)**
  
  Directive definition with nested argument types resulted in a stack overflow, for example

  ```graphql
    directive @custom(input: NestedInput) on OBJECT | INTERFACE

    input NestedInput {
      name: String
      nested: NestedInput
    }
    
    type Query @custom(input: {name: "hello", nested: {name: "hello"}}) {
      foo: String
    }
    
    query myQuery {
      foo
    }
  ```

  This fix ensures the above example is possible and does not result in a validation error.

- **Fix `iter_origins()` to be a pub method - [duckki], [pull/989](#989)**
  
  Previously added `::iter_origins()` methods on Schema and Type Definitions was not made `pub`.

[pull/994]: https://github.com/apollographql/apollo-rs/pull/994
[pull/990]: https://github.com/apollographql/apollo-rs/pull/990

# [1.29.0](https://crates.io/crates/apollo-compiler/1.29.0) - 2025-08-08

## Features

- **Add `iter_origin()` methods to schema elements - [duckki], [pull/978]**
- **Add public API for resolver-based execution - [SimonSapin], [pull/983]**

## Fixes

- **Fix serialization in non-standard orphan extensions mode - [duckki], [pull/984]**

[SimonSapin]: https://github.com/SimonSapin
[pull/978]: https://github.com/apollographql/apollo-rs/pull/978
[pull/983]: https://github.com/apollographql/apollo-rs/pull/983
[pull/984]: https://github.com/apollographql/apollo-rs/pull/984

# [1.28.0](https://crates.io/crates/apollo-compiler/1.28.0) - 2025-04-24

## Features

- **Reject `@skip`/`@include` on subscription root fields - [dariuszkuc] [SimonSapin] and [goto-bus-stop], [pull/963]**

  This implements a [GraphQL spec RFC](https://github.com/graphql/graphql-spec/pull/860), rejecting
  subscriptions in validation that can be invalid during execution.

- **New shorthand methods for mutable directive argument access - [tninesling], [pull/967]**

  Introduces new methods:
  - `DirectiveList::get_all_mut`
  - `DirectiveList::argument_by_name_mut`
  - `DirectiveList::specified_argument_by_name_mut`

## Fixes

- **Update `ariadne` trait implementations - [lrlna], [pull/960]**

  `ariadne@0.5.1` release changed their type signature for `ariadne::Cache` trait, which required an
  update to `apollo-compiler`'s implementation of `ariadne::Cache<FileId>`.

  This release also had a slight change to path formatting, so if you had any snapshots in your
  tests, you can expect a change from this:

  ```
  Error: `typeFragment1` contains too much nesting
      ╭─[overflow.graphql:11:11]
  ```

  to this (notice the extra white space around the file path):

  ```
  Error: `typeFragment1` contains too much nesting
      ╭─[ overflow.graphql:11:11 ]
  ```

- **Harden stack overflow protection - [goto-bus-stop], [pull/966]**

  Closes a theoretical gap in stack overflow protection when processing long fragment chains, and
  significantly improves validation performance on documents with thousands of fragment definitions.

[pull/960]: https://github.com/apollographql/apollo-rs/pull/960
[pull/963]: https://github.com/apollographql/apollo-rs/pull/963
[pull/966]: https://github.com/apollographql/apollo-rs/pull/966
[pull/967]: https://github.com/apollographql/apollo-rs/pull/967

# [1.27.0](https://crates.io/crates/apollo-compiler/1.26.0) - 2025-03-04

## Features

- **Add [WebAssembly demo] - [SimonSapin], [pull/954]**
- **Add `root_fields()` and `all_fields()` to `SelectionSet` - [SimonSapin], [pull/954]**

## Fixes

- **Avoid reprocessing named fragments - [sachindshinde] [goto-bus-stop] and [SimonSapin], [pull/952]**

[sachindshinde]: https://github.com/sachindshinde
[pull/952]: https://github.com/apollographql/apollo-rs/pull/952
[pull/954]: https://github.com/apollographql/apollo-rs/pull/954
[WebAssembly demo]: https://github.com/apollographql/apollo-rs/tree/main/examples/validation-wasm-demo

# [1.26.0](https://crates.io/crates/apollo-compiler/1.26.0) - 2025-01-23

## Features

- **Provide access to line/col lookup on a `SourceFile` - [dylan-apollo], [pull/949]**

[dylan-apollo]: https://github.com/dylan-apollo
[pull/949]: https://github.com/apollographql/apollo-rs/issues/949

# [1.25.0](https://crates.io/crates/apollo-compiler/1.25.0) - 2025-01-14

## `apollo-compiler` 1.x is stable

While version 1.25.0 has some breaking changes compared to 1.0.0-beta.24 (see below),
with this release `apollo-compiler` 1.x is leaving "beta" status
and will adhere to [semantic versioning](https://semver.org) going forward:
we will try to avoid breaking changes, and when they do happen it will be in version 2.0.

For stable versions we recommend using a “normal” dependency like `apollo_compiler = "1.25.0"`
instead of an `=` exact dependency like `apollo_compiler = "=1.0.0-beta.24"`.

## BREAKING

- **Reduce scope of execution / introspection APIs - [SimonSapin], [pull/944]**
- **Move `apollo_compiler::schema::ArgumentByNameError` into `apollo_compiler::ast` - [SimonSapin], [pull/942]**
- **Remove the `parse_mixed_validate` free function, use the `Parser` method instead - [SimonSapin], [pull/945]**

## Features

- **Overload `DirectiveList::push` to also accept a plain `Directive`, not just `Node<Directive>` - [SimonSapin], [pull/942]**
- **Add `ExtendedType::as_scalar(&self) -> Option<&ScalarType>` and similar - [SimonSapin], [pull/942]**

## Fixes

- **Validate against reserved names starting with `__` in schemas - [SimonSapin], [pull/923].**
- **Fix duplicate diagnostic for variable with invalid default value - [SimonSapin], [pull/925] and [pull/929].**

## Documentation

- **Added or reworded many doc-comments - [SimonSapin], [pull/942]**

[pull/923]: https://github.com/apollographql/apollo-rs/issues/923
[pull/925]: https://github.com/apollographql/apollo-rs/issues/925
[pull/929]: https://github.com/apollographql/apollo-rs/pull/929
[pull/942]: https://github.com/apollographql/apollo-rs/pull/942
[pull/944]: https://github.com/apollographql/apollo-rs/pull/944
[pull/945]: https://github.com/apollographql/apollo-rs/pull/945

# [1.0.0-beta.24](https://crates.io/crates/apollo-compiler/1.0.0-beta.24) - 2024-09-24

## BREAKING

- **Argument value lookup accounts for default value and nullability - [SimonSapin], [pull/914].**
  `argument_by_name` methods of `Directive` and `executable::Field` can now
  return a default value or `Value::Null` based on the directive or field definition in the schema.
  On `Directive`, the method takes a new `&Schema` parameter.
  (`executable::Field` on the other hand already contains a reference to its field definition.)
  Both methods now return a `Result` instead of an `Option`.

  The previous behavior and signature is available as `specified_argument_by_name` methods.

## Fixes

- **Introspection `deprecationReason` field returns the default string instead of `null` for argument-less `@deprecated` - [SimonSapin], [pull/914].**
  The directive argument is defined as `reason: String = "No longer supported"`.

[pull/914]: https://github.com/apollographql/apollo-rs/pull/914

# [1.0.0-beta.23](https://crates.io/crates/apollo-compiler/1.0.0-beta.23) - 2024-09-17

## Fixes

- **Validation adds/removes built-in scalar definitions based on usage - [SimonSapin], [pull/911].**
- **Fix source spans for object field values - [dylan-apollo], [pull/912].**

[pull/911]: https://github.com/apollographql/apollo-rs/pull/911
[pull/912]: https://github.com/apollographql/apollo-rs/pull/912

# [1.0.0-beta.22](https://crates.io/crates/apollo-compiler/1.0.0-beta.22) - 2024-09-09

## Fixes

- **Allow adopted orphan schema extensions to define root operations - [trevor-scheer], [pull/907].**
  This is only relevant in the non-standard `adopt_orphan_extensions` mode.

[pull/907]: https://github.com/apollographql/apollo-rs/pull/907

# [1.0.0-beta.21](https://crates.io/crates/apollo-compiler/1.0.0-beta.21) - 2024-09-03

## BREAKING

- **Change `Implementers` fields from `HashMap` to `IndexMap` - [SimonSapin] in [pull/898]**
  This struct returned by `Schema::implementers_map` maps interface types
  to (object or interface) types that implement that interface.
  Now the ordering of implementers is deterministic
  and matches their definition order in the schema.
  This helps fuzzing, where the same entropy source should generate the same test case.

## Features

- **Port MaxIntrospectionDepthRule from graphql-js - [SimonSapin] in [pull/904].**
  This limits list nesting in introspection query which can cause very large responses.
- **Add convenience APIs on operations - [SimonSapin] in [pull/905]**
  - `OperationMap::len` and `OperationMap::is_empty`, making it more like a collection type
  - `Operation::all_fields` and `Operation::root_fields` iterators

[pull/898]: https://github.com/apollographql/apollo-rs/pull/898
[pull/904]: https://github.com/apollographql/apollo-rs/pull/904
[pull/905]: https://github.com/apollographql/apollo-rs/pull/905

# [1.0.0-beta.20](https://crates.io/crates/apollo-compiler/1.0.0-beta.20) - 2024-07-30

## Fixes

- **Fix variable validation in operation directives - [goto-bus-stop] in [pull/888].**
  - `query ($var: Int) @directive(arg: $var)` is now accepted - it used to raise an unused variable error for `$var`.

## Maintenance

- **Make unused variable validation more efficient - [goto-bus-stop] in [pull/887].**

[pull/887]: https://github.com/apollographql/apollo-rs/pull/887
[pull/888]: https://github.com/apollographql/apollo-rs/pull/888

# [1.0.0-beta.19](https://crates.io/crates/apollo-compiler/1.0.0-beta.19) - 2024-07-19

## BREAKING

- **Remove deprecated `Name` reexports - [SimonSapin] in [pull/877].**
  `apollo_compiler::Name` should now be imported instead of:
  - `apollo_compiler::ast::Name`
  - `apollo_compiler::schema::Name`
  - `apollo_compiler::executable::Name`
  These other paths emitted deprecation warnings in 1.0.0-beta.18 and are now removed.

- **Move operations of an `ExecutableDocument` into a new struct - [SimonSapin] in [pull/879].**
  - `doc.anonymous_operation` → `doc.operations.anonymous`
  - `doc.named_operations` → `doc.operations.named`
  - `doc.get_operation()` → `doc.operations.get()`
  - `doc.get_operation_mut()` → `doc.operations.get_mut()`
  - `doc.insert_operation()` → `doc.operations.insert()`
  - `doc.all_operations()` → `doc.operations.iter()`
  This change makes `get_mut()` borrow only `doc.operations` instead of the entire document,
  making it possible to also mutate `doc.fragments` during that mutable borrow.

- **Move or rename some import paths - [SimonSapin] in [pull/885].**
  Moved from the crate root to the new(ly public) `apollo_compiler::parser` module:
  - `Parser`
  - `SourceFile`
  - `SourceMap`
  - `FileId`

  Moved to the `parser` module and renamed:
  - `NodeLocation` → `SourceSpan`
  - `GraphQLLocation` → `LineColumn`

- **Return ranges of line/column locations - [dylan-apollo] in [pull/861].**
  `SourceSpan` contains a file ID and a range of UTF-8 offsets within that file.
  Various APIs can convert offsets to line and column numbers,
  but often only considered the start offset.
  They are now changed to consider the range of start and end positions.
  Added, returning `Option<Range<LineColumn>>`:
  - `SourceSpan::line_column_range`
  - `Diagnostic::line_column_range`
  - `Name::line_column_range`

  Removed:
  - `LineColumn::from_node`
  - `Diagnostic::get_line_column`
  - `SourceFile::get_line_column`

- **Use a fast hasher - [o0Ignition0o] in [pull/881].**
  Configured all hash-based collections used in apollo-compiler to use `ahash`,
  which is faster than the default standard library hasher.
  `apollo_compiler::collections` provides type aliases for collections
  configured with the same hasher as collections in various parts of the public API.

## Features

- **Add a few helper methods - [SimonSapin] in [pull/885]:**
  - `executable::OperationMap::from_one`
  - `schema::SchemaDefinition::iter_root_operations()`
  - `schema::ExtendedType::is_leaf`

## Fixes

- **Fix potential hash collision bug in validation - [goto-bus-stop] in [pull/878]**
- **Fix validation for undefined variables nested in values - [goto-bus-stop] in [pull/885]**

[o0Ignition0o]: https://github.com/o0Ignition0o
[pull/861]: https://github.com/apollographql/apollo-rs/pull/861
[pull/877]: https://github.com/apollographql/apollo-rs/pull/877
[pull/878]: https://github.com/apollographql/apollo-rs/pull/878
[pull/879]: https://github.com/apollographql/apollo-rs/pull/879
[pull/881]: https://github.com/apollographql/apollo-rs/pull/881
[pull/885]: https://github.com/apollographql/apollo-rs/pull/885

# [1.0.0-beta.18](https://crates.io/crates/apollo-compiler/1.0.0-beta.18) - 2024-06-27

## BREAKING

- **`Name` representation change - [SimonSapin] in [pull/868].**
  The memory representation of GraphQL names is changed to use `Arc<str>` or `&'static str`
  internally, and provide corresponding cheap conversions.
  This may also help enable [string interning] in a future compiler version.
  - `Name` should now be imported from the crate root.
    The previous paths (`apollo_compiler::ast::Name`, `apollo_compiler::executable::Name`,
    and `apollo_compiler::schema::Name`) now emit a deprecation warning
    and will be removed in a later version.
  - `NodeStr` has been removed, with its functionality folded into `Name`
  - `ast::Value::String` now contains a plain `String` instead of `NodeStr`.
    `Value` itself is in a `Node<_>` that contains the same source span as `NodeStr` did.
  - Descriptions are now represented as `Option<Node<str>>` instead of `Option<NodeStr>`.

- **Feature REMOVED: `Hash` cache in `Node<T>` - [SimonSapin] in [pull/872].**
  `Node<T>` is a reference-counted smart pointer that provides thread-safe shared ownership
  for at `T` value together with an optional source location.
  In previous beta version of apollo-compiler 1.0 it contained a cache in its `Hash` implementation:
  the hash of the `T` value would be computed once and stored,
  then `Hash for Node<T>` would hash that hash code.
  That functionality is now removed, `Hash for Node<T>` simply forwards to `Hash for T`.
  This reduces each `Node` heap allocation by 8 bytes, and reduces code complexity.

  Now that apollo-compiler does not use [Salsa] anymore,
  `Hash` is much less central than it used to be.
  Many types stored in `Node<_>` don’t implement `Hash` at all
  (because they contain an `IndexMap` which doesn’t either).

  Programs that relied on this cache will still compile.
  We still consider this change breaking
  as they’ll need to build their own cache to maintain performance characteristics.

## Fixes

- **Fix validation error message for missing subselections - [goto-bus-stop] in [pull/865]**
  It now reports the correct coordinate for the missing subselection.

[pull/865]: https://github.com/apollographql/apollo-rs/pull/865
[pull/868]: https://github.com/apollographql/apollo-rs/pull/868
[pull/872]: https://github.com/apollographql/apollo-rs/pull/872
[string interning]: https://github.com/apollographql/apollo-rs/issues/385#issuecomment-2176436184
[Salsa]: https://crates.io/crates/salsa

# [1.0.0-beta.17](https://crates.io/crates/apollo-compiler/1.0.0-beta.17) - 2024-06-05

## Fixes

- **Fix validation performance bug - [goto-bus-stop] in [issue/862], [pull/863]**
  Adds a cache in fragment spread validation, fixing a situation where validating a query
  with many fragment spreads against a schema with many interfaces could take multiple
  seconds to validate.

## Maintenance

- **Remove ariadne byte/char mapping - [goto-bus-stop] in [pull/855]**
  Generating JSON or CLI reports for apollo-compiler diagnostics used a translation layer
  between byte offsets and character offsets, which cost some computation and memory
  proportional to the size of the source text. The latest version of [ariadne] allows us to
  remove this translation.

[issue/862]: https://github.com/apollographql/apollo-rs/issues/862
[pull/855]: https://github.com/apollographql/apollo-rs/pull/855
[pull/863]: https://github.com/apollographql/apollo-rs/pull/863
[ariadne]: https://github.com/zesterer/ariadne

# [1.0.0-beta.16](https://crates.io/crates/apollo-compiler/1.0.0-beta.16) - 2024-04-12

> This release has no user-facing changes.

## Features

- **Add GraphQL validation compatibility API for Apollo Router - [goto-bus-stop] in [pull/853]**
  Enables large-scale production deployment of apollo-compiler's validation implementation.

[pull/853]: https://github.com/apollographql/apollo-rs/pull/853

# [1.0.0-beta.15](https://crates.io/crates/apollo-compiler/1.0.0-beta.15) - 2024-04-08

## Features

- **Serialize with initial indentation - [SimonSapin], [pull/848]**
  This helps use indentation in something that is partly but not entirely GraphQL syntax,
  such as the debugging representation of an Apollo Router query plan.
  Example: `document.serialize().initial_indent_level(2).to_string()`
- **Add validation requiring composite types declare fields - [tinnou], [pull/847]**
  Object types, interfaces, enums, unions, and input objects must all have at least one
  member. This is now checked in schema validation.

[tinnou]: https://github.com/tinnou
[pull/847]: https://github.com/apollographql/apollo-rs/pull/847
[pull/848]: https://github.com/apollographql/apollo-rs/pull/848

# [1.0.0-beta.14](https://crates.io/crates/apollo-compiler/1.0.0-beta.14) - 2024-03-13

## BREAKING

- **Move `NodeLocation` and `FileId` from `apollo_compiler::validation` to the crate root - [SimonSapin], [pull/838]**

## Maintenance

- **Remove Salsa database for 1.2× ~ 2× validation speed - [SimonSapin], [pull/838]**
  We were not taking advantage of caching it provides.
  Additionally, validation uses `Schema` and `ExecutableDocument` directly
  rather than converting them to AST.

  ```
  $ cargo bench --bench multi-source
  supergraph parse_and_validate
                        time:   [398.09 µs 399.32 µs 400.82 µs]
                        change: [-19.966% -19.418% -18.864%] (p = 0.00 < 0.05)
                        Performance has improved.
  simple_query parse_and_validate
                        time:   [12.097 µs 12.104 µs 12.113 µs]
                        change: [-52.467% -52.282% -52.109%] (p = 0.00 < 0.05)
                        Performance has improved.
  ```

[pull/838]: https://github.com/apollographql/apollo-rs/pull/838

# [1.0.0-beta.13](https://crates.io/crates/apollo-compiler/1.0.0-beta.13) - 2024-02-14

> This release includes a critical fix to overflow protection in validation.

## Features

- **New field merging validation implementation - [goto-bus-stop], [pull/816]**
  - Uses the much more scalable [XING algorithm].
  - This also fixes some invalid selections that were previously accepted by apollo-compiler.
  - Selections in fragment definitions are now only validated in the context of the operations they
    are used in, reducing duplicate error reports for invalid fragments. This means invalid *unused*
    fragments do not produce field merging errors, but they will still raise a different error because
    fragments being unused is also an error according to the spec.
- **Add owned IntoIterator for `DirectiveList` types - [SimonSapin], [pull/826]**

## Fixes

- **Actually run RecursionGuard in release mode - [SimonSapin], [pull/827]**
  Due to a `debug_assert!()` oversight, stack overflow protection in validation did not run
  in release mode.
- **Accept enum values as input for custom scalars - [goto-bus-stop], [pull/835]**
  Custom scalars accept any kind of input value. apollo-compiler used to raise a validation error when
  an enum value was used directly for a custom scalar. However, using an enum value nested inside an
  object or list was accepted. Now enum values are always accepted where a custom scalar is expected.

## Maintenance

- **Replace uses of deprecated `IndexMap::remove` - [goto-bus-stop], [pull/817]**

[pull/816]: https://github.com/apollographql/apollo-rs/pull/816
[pull/817]: https://github.com/apollographql/apollo-rs/pull/817
[pull/826]: https://github.com/apollographql/apollo-rs/pull/826
[pull/827]: https://github.com/apollographql/apollo-rs/pull/827
[pull/835]: https://github.com/apollographql/apollo-rs/pull/835
[XING algorithm]: https://tech.new-work.se/graphql-overlapping-fields-can-be-merged-fast-ea6e92e0a01

# [1.0.0-beta.12](https://crates.io/crates/apollo-compiler/1.0.0-beta.12) - 2024-01-15

## BREAKING

- **`InputValueDefinition::is_required()` returns false if it has a default value - [goto-bus-stop], [pull/798]**
  - Now `argument.is_required() == true` only if the type is non-null and there is no
    default value, meaning a value must be provided when it's used.

## Features

- **Implement `fmt::Display` for `ComponentName` - [goto-bus-stop], [pull/795]**
- **Add `FieldDefinition::argument_by_name` and `DirectiveDefinition::argument_by_name` - [goto-bus-stop], [pull/801]**
  - These methods return an argument definition by name, or `None`.
- **Add `.lookup` methods to schema coordinates - [goto-bus-stop], [pull/803]**
  - `coord!(Type).lookup(&schema)` returns the type definition for `Type`.
  - `coord!(Type.field).lookup_field(&schema)` returns the field definition for `field`.
  - `coord!(Enum.VALUE).lookup_enum_value(&schema)` returns the enum value definition for `VALUE`.
  - `coord!(InputType.field).lookup_input_field(&schema)` returns the input field definition for `field`.
  - `coord!(Type.field(argument:)).lookup(&schema)` returns the argument definition for `argument`.
  - `coord!(@directive).lookup(&schema)` returns the directive definition for `@directive`.
  - `coord!(@directive(argument:)).lookup(&schema)` returns the argument definition for `argument`.
  - `string.parse::<SchemaCoordinate>()?.lookup(&schema)` returns an enum with all the elements
    that can be looked up using schema coordinates.

## Maintenance

- **update ariadne to 0.4.0 - [pull/793]**
  Ariadne is the diagnostic printing crate used for validation errors. v0.4.0 improves memory usage.

[pull/795]: https://github.com/apollographql/apollo-rs/pull/795
[pull/798]: https://github.com/apollographql/apollo-rs/pull/798
[pull/801]: https://github.com/apollographql/apollo-rs/pull/801
[pull/803]: https://github.com/apollographql/apollo-rs/pull/803
[pull/793]: https://github.com/apollographql/apollo-rs/pull/793

# [1.0.0-beta.11](https://crates.io/crates/apollo-compiler/1.0.0-beta.11) - 2023-12-19

This release includes support for GraphQL schema introspection [directly in the
compiler]. If this is a feature you're interested in, we encourage you to try it
out and leave us any feedback in [the introspection discussion]. More details on this feature in the changelog below.

## Features

- **Pretty CLI formatting for custom diagnostics - [goto-bus-stop], [pull/747]:**
  - A `CliReport` builder API for printing with labeled source code
    to a monospace text stream with optional ANSI color codes.
  - A `ToCliReport` trait for converting error types to a `CliReport` when given a source map.
  - A `Diagnostic` struct for bundling such an error together with a source map
    and implement `Display`/`Debug` by printing a CLI report
- **Add execution-related and introspection functionality - [SimonSapin], [pull/758]:**
  - Add data structure in `apollo_compiler::execution` for a GraphQL response, its data, and errors.
    All (de)serializable with `serde`.
  - Add [`coerce_variable_values()`] in that same module.
  - Add `apollo_compiler::execution::SchemaIntrospection`
    providing full execution for the [schema introspection] parts of an operation
    and separating the rest to be executed separately.
    In order to support all kinds of introspection queries this includes
    a full execution engine where users provide objects with resolvable fields.
    At this time this engine is not exposed in the public API.
    If you’re interested in it [let us know] about your use case!
  - Add `ExecutableDocument::insert_operation` convenience method.
- **Add `NodeStr::from(Name)` - [goto-bus-stop], [pull/773]**
- **Convenience accessors for `ast::Selection` enum - [SimonSapin], [pull/777]**
  `as_field`, `as_inline_fragment`, and `as_fragment_spread`; all returning `Option<&_>`.
- **Add schema coordinates - [goto-bus-stop], [pull/757]:**
  Schema coordinates are a compact, human-readable way to uniquely point to an item defined in a schema.
  - `string.parse::<SchemaCoordinate>()` parses a coordinate from a string.
  - Coordinates have a `Display` impl that writes them out with schema coordinate syntax.
  - The `coord!()` macro creates a static coordinate at compile time from spec syntax.

## Fixes

- **Fix serializing single-line strings with leading whitespace - [goto-bus-stop], [pull/774]**
  Previously, the leading whitespace would get lost.

[pull/747]: https://github.com/apollographql/apollo-rs/pull/747
[pull/757]: https://github.com/apollographql/apollo-rs/pull/757
[pull/758]: https://github.com/apollographql/apollo-rs/pull/758
[pull/773]: https://github.com/apollographql/apollo-rs/pull/773
[pull/774]: https://github.com/apollographql/apollo-rs/pull/774
[pull/777]: https://github.com/apollographql/apollo-rs/pull/777
[`coerce_variable_values()`]: https://spec.graphql.org/October2021/#sec-Coercing-Variable-Values
[schema introspection]: https://spec.graphql.org/October2021/#sec-Schema-Introspection
[let us know]: https://github.com/apollographql/apollo-rs/discussions/789
[directly in the compiler]: https://docs.rs/apollo-compiler/1.0.0-beta.11/apollo_compiler/execution/struct.SchemaIntrospectionQuery.html
[the introspection discussion]: https://github.com/apollographql/apollo-rs/discussions/788

# [1.0.0-beta.10](https://crates.io/crates/apollo-compiler/1.0.0-beta.10) - 2023-12-04

## Features

- **Add `Valid::assume_valid_ref` - [SimonSapin], [pull/768]**

[pull/768]: https://github.com/apollographql/apollo-rs/pull/768

# [1.0.0-beta.9](https://crates.io/crates/apollo-compiler/1.0.0-beta.9) - 2023-12-01

## Features

- **Add validation convenience APIs - [SimonSapin], [pull/764]:**

- `ast::Document::to_schema_validate`
- `ast::Document::to_executable_validate`
- `DiagnosticList::new`
- `DiagnosticList::merge`

[pull/764]: https://github.com/apollographql/apollo-rs/pull/764

# [1.0.0-beta.8](https://crates.io/crates/apollo-compiler/1.0.0-beta.8) - 2023-11-30

## BREAKING

- **API refactor to make it harder to ignore errors - [SimonSapin],
  [pull/752] fixing [issue/709]:**
  - `ast::Document`, `Schema`, and `ExecutableDocument` not longer contain potential errors
    that users need to check separately.
  - Instead, various constructors and methods now return a `Result`,
    with the `Err` case containing both both errors and a maybe-incomplete value.
  - Change `validate` methods of `Schema` and `ExecutableDocument` to take ownership of `self`.
    On success they return the schema or document (unmodified) wrapped in a `Valid<_>` marker type,
    which is **immutable**.
  - Change `ExecutableDocument` to require a `&Valid<Schema>` instead of `&Schema`,
    forcing callers to either run validation or opt out explicitly with `Valid::assume_valid`.
  - Make `parse_mixed` and `to_mixed` validate both the schema and document.
    Rename them with a `_validate` suffix.
  - Corresponding changes to all of the above in `Parser` method signatures
  - Remove `ast::Document::check_parse_errors`:
    parse errors are now encoded in the return value of `parse`.
  - Remove `ast::Document::to_schema_builder`. Use `SchemaBuilder::add_ast` instead.
  - Move items from the crate top-level to `apollo_compiler::validation`:
    - `Diagnostic`
    - `DiagnosticList`
    - `FileId`
    - `NodeLocation`
  - Move items from the crate top-level to `apollo_compiler::execution`:
    - `GraphQLError`
    - `GraphQLLocation`
  - Remove warning-level and advice-level diagnostics. See [issue/751].

  Highlight of signature changes:

  ```diff
  +struct Valid<T>(T); // Implements `Deref` and `AsRef` but not `DerefMut` or `AsMut`
  +
  +struct WithErrors<T> {
  +    partial: T, // Errors may cause components to be missing
  +    errors: DiagnosticList,
  +}

  -pub fn parse_mixed(…) -> (Schema, ExecutableDocument)
  +pub fn parse_mixed_validate(…)
  +    -> Result<(Valid<Schema>, Valid<ExecutableDocument>), DiagnosticList>

   impl ast::Document {
  -    pub fn parse(…) -> Self
  +    pub fn parse(…) -> Result<Self, WithErrors<Self>>

  -    pub fn to_schema(&self) -> Schema
  +    pub fn to_schema(&self) -> Result<Schema, WithErrors<Schema>>

  -    pub fn to_executable(&self) -> ExecutableDocument
  +    pub fn to_executable(&self) -> Result<ExecutableDocument, WithErrors<ExecutableDocument>>

  -    pub fn to_mixed(&self) -> (Schema, ExecutableDocument)
  +    pub fn to_mixed_validate(
  +        &self,
  +    ) -> Result<(Valid<Schema>, Valid<ExecutableDocument>), DiagnosticList>
   }

   impl Schema {
  -    pub fn parse(…) -> Self
  -    pub fn validate(&self) -> Result<DiagnosticList, DiagnosticList>

  +    pub fn parse_and_validate(…) -> Result<Valid<Self>, WithErrors<Self>>
  +    pub fn parse(…) -> Result<Self, WithErrors<Self>>
  +    pub fn validate(self) -> Result<Valid<Self>, WithErrors<Self>>
   }

   impl SchemaBuilder {
  -    pub fn build(self) -> Schema
  +    pub fn build(self) -> Result<Schema, WithErrors<Schema>>
   }

   impl ExecutableDocument {
  -    pub fn parse(schema: &Schema, …) -> Self
  -    pub fn validate(&self, schema: &Schema) -> Result<(), DiagnosticList>

  +    pub fn parse_and_validate(schema: &Valid<Schema>, …) -> Result<Valid<Self>, WithErrors<Self>>
  +    pub fn parse(schema: &Valid<Schema>, …) -> Result<Self, WithErrors<Self>>
  +    pub fn validate(self, schema: &Valid<Schema>) -> Result<Valid<Self>, WithErrors<Self>>
   }
  ```

## Features

- **Add `parse_and_validate` constructors for `Schema` and `ExecutableDocument` - [SimonSapin],
  [pull/752]:**
  when mutating isn’t needed after parsing,
  this returns an immutable `Valid<_>` value in one step.

- **Implement serde `Serialize` and `Deserialize` for some AST types - [SimonSapin], [pull/760]:**
  - `Node`
  - `NodeStr`
  - `Name`
  - `IntValue`
  - `FloatValue`
  - `Value`
  - `Type`
  Source locations are not preserved through serialization.

- **Add `ast::Definition::as_*() -> Option<&_>` methods for each variant - [SimonSapin], [pull/760]**

- **Serialize (to GraphQL) multi-line strings as block strings - [SimonSapin], [pull/724]:**
  Example before:

  ```graphql
  "Example\n\nDescription description description"
  schema { query: MyQuery }
  ```

  After:

  ```graphql
  """
  Example

  Description description description
  """
  schema { query: MyQuery }
  ```

## Fixes

- **Limit recursion in validation - [goto-bus-stop], [pull/748] fixing [issue/742]:**
  Validation now bails out of very long chains of definitions that refer to each other,
  even if they don't strictly form a cycle. These could previously cause extremely long validation
  times or stack overflows.

  The limit for input objects and directives is set at 32. For fragments, the limit is set at 100.
  Based on our datasets, real-world documents don't come anywhere close to this.

[issue/709]: https://github.com/apollographql/apollo-rs/issues/709
[issue/742]: https://github.com/apollographql/apollo-rs/issues/742
[issue/751]: https://github.com/apollographql/apollo-rs/issues/751
[pull/724]: https://github.com/apollographql/apollo-rs/pull/724
[pull/748]: https://github.com/apollographql/apollo-rs/pull/748
[pull/752]: https://github.com/apollographql/apollo-rs/pull/752
[pull/760]: https://github.com/apollographql/apollo-rs/pull/760

# [1.0.0-beta.7](https://crates.io/crates/apollo-compiler/1.0.0-beta.7) - 2023-11-17

## Features

- **Helper features for `Name` and `Type` - [SimonSapin], [pull/739]:**
  - The `name!` macro also accepts an identifier:
    `name!(Query)` and `name!("Query")` create equivalent `Name` values.
  - `InvalidNameError` now contain a public `NodeStr` for the input string that is invalid,
    and implements `Display`, `Debug`, and `Error` traits.
  - Add `TryFrom` conversion to `Name` from `NodeStr`, `&NodeStr`, `&str`, `String`, and `&String`.
  - Add a `ty!` macro to build a static `ast::Type` using GraphQL-like syntax.

[pull/739]: https://github.com/apollographql/apollo-rs/pull/739

- **Add parsing an `ast::Type` from a string - [lrlna] and [goto-bus-stop], [pull/718] fixing [issue/715]**

  Parses GraphQL type syntax:

  ```rust
  use apollo_compiler::ast::Type;
  let ty = Type::parse("[ListItem!]!")?;
  ```

[pull/718]: https://github.com/apollographql/apollo-rs/pull/718
[issue/715]: https://github.com/apollographql/apollo-rs/issues/715

## Fixes

- **Fix list and null type validation bugs - [goto-bus-stop], [pull/746] fixing [issue/738]**
  Previous versions of apollo-compiler accepted `null` inside a list even if the list item type
  was marked as required. Lists were also accepted as inputs to non-list fields. This is now
  fixed.

  ```graphql
  input Args {
    string: String
    ints: [Int!]
  }
  type Query { example(args: Args): Int }
  query {
    example(args: {
      # Used to be accepted, now raises an error
      string: ["1"]
      # Used to be accepted, now raises an error
      ints: [1, 2, null, 4]
    })
  }
  ```

[pull/746]: https://github.com/apollographql/apollo-rs/pull/746
[issue/738]: https://github.com/apollographql/apollo-rs/issues/738

# [1.0.0-beta.6](https://crates.io/crates/apollo-compiler/1.0.0-beta.6) - 2023-11-10

## BREAKING

- **Make everything know their own name - [SimonSapin], [pull/727] fixing [issue/708].**

  In a few places (but not consistently) a `name` field
  was omitted from some structs used as map values
  on the basis that it would have been redundant with the map key.
  This reverts that decision,
  making it the user’s responsibility when mutating documents to keep names consistent.

  - Add a `pub name: Name` field to `executable::Fragment` as well as
    `ScalarType`, `ObjectType`, `InterfaceType`, `EnumType`, `UnionType`, and `InputObjectType`
    in `schema`.
  - Add a `fn name(&self) -> &Name` method to the `schema::ExtendedType` enum
  - Add a `pub name: Option<Name>` field to `executable::Operation`
  - Remove `executable::OperationRef<'_>`
    (which was equivalent to `(Option<&Name>, &Node<Operation>)`),
    replacing its uses with `&Node<Operation>`
- **Rename `Directives` and `Diagnostics` to `DirectiveList` and `DiagnosticList` -
  [SimonSapin], [pull/732] fixing [issue/711].**
  The previous names were too similar to `Directive` and `Diagnostic` (singular).
- **Rename `ComponentStr` to `ComponentName` - [SimonSapin], [pull/713]**
  and its `node: NodeStr` field to `name: Name`.
- **Assorted changed to GraphQL names - [SimonSapin], [pull/713] fixing [issue/710].**
  - **Check validity of `ast::Name`.**
    `NodeStr` is a smart string type with infallible conversion from `&str`.
    `ast::Name` used to be a type alias for `NodeStr`,
    leaving the possibility of creating one invalid in GraphQL syntax.
    Validation and serialization would not check this.
    `Name` is now a wrapper type for `NodeStr`.
    Its `new` constructor checks validity of the given string and returns a `Result`.
    A new `name!` macro (see below) creates a `Name` with compile-time checking.
  - **`OperationType::default_type_name` returns a `Name` instead of `&str`**
  - **`Type::new_named("x")` is removed. Use `Type::Named(name!("x"))` instead.**
  - **`ComponentStr` is renamed to `ComponentName`.**
    It no longer has infallible conversions from `&str` or `String`.
    Its `node` field is renamed to `name`;
    the type of that field is changed from `NodeStr` to `Name`.
  - **`NodeStr` no longer has a `to_component` method, only `Name` does**
  - **Various function or method parameters changed from `impl Into<Name>` to `Name`,**
    since there is no longer an infallible conversion from `&str`

## Features

- **Add serialization support for everything - [SimonSapin], [pull/728].**

  `Schema`, `ExecutableDocument`, and all AST types
  already supported serialization to GraphQL syntax
  through the `Display` trait and the `.serialize()` method.
  This is now also the case of all other Rust types
  representing some element of a GraphQL document:
  - `schema::Directives`
  - `schema::ExtendedType`
  - `schema::ScalarType`
  - `schema::ObjectType`
  - `schema::InterfaceType`
  - `schema::EnumType`
  - `schema::UnionType`
  - `schema::InputObjectType`
  - `executable::Operation`
  - `executable::Fragment`
  - `executable::SelectionSet`
  - `executable::Selection`
  - `executable::Field`
  - `executable::InlineFragment`
  - `executable::FragmentSpread`
  - `executable::FieldSet`
- **Assorted changed to GraphQL names - [SimonSapin], [pull/713] fixing [issue/710].**
  See also the BREAKING section above.
  - **Add a `name!("example")` macro**,
    to be imported with `use apollo_compiler::name;`.
    It creates an `ast::Name` from a string literal, with a compile-time validity checking.
    A `Name` created this way does not own allocated heap memory or a reference counter,
    so cloning it is extremely cheap.
  - **Add allocation-free `NodeStr::from_static`.**
    This mostly exists to support the `name!` macro, but can also be used on its own:

    ```rust
    let s = apollo_compiler::NodeStr::from_static(&"example");
    assert_eq!(s, "example");
    ```

## Fixes

- **Fix crash in validation of self-referential fragments - [goto-bus-stop], [pull/733] fixing [issue/716].**
  Now fragments that cyclically reference themselves inside a nested field also produce a
  validation error, instead of causing a stack overflow crash.

[issue/708]: https://github.com/apollographql/apollo-rs/issues/708
[issue/710]: https://github.com/apollographql/apollo-rs/issues/710
[issue/711]: https://github.com/apollographql/apollo-rs/issues/711
[issue/716]: https://github.com/apollographql/apollo-rs/issues/716
[pull/713]: https://github.com/apollographql/apollo-rs/pull/713
[pull/727]: https://github.com/apollographql/apollo-rs/pull/727
[pull/728]: https://github.com/apollographql/apollo-rs/pull/728
[pull/732]: https://github.com/apollographql/apollo-rs/pull/732
[pull/733]: https://github.com/apollographql/apollo-rs/pull/733

# [1.0.0-beta.5](https://crates.io/crates/apollo-compiler/1.0.0-beta.5) - 2023-11-08

## Features

- Diangostic struct is now public by [SimonSapin] in [11fe454]
- Improve lowercase enum value diagnostic by [goto-bus-stop] in [pull/725]

## Maintenance

- Simplify `SchemaBuilder` internals by [SimonSapin] in [pull/722]
- Remove validation dead code by [SimonSapin] in [bd5d107]
- Skip schema AST conversion in ExecutableDocument::validate by [SimonSapin] in [pull/726]

[11fe454]: https://github.com/apollographql/apollo-rs/commit/11fe454f81b4cfbada4884a22575fa5c812a6ed4
[bd5d107]: https://github.com/apollographql/apollo-rs/commit/bd5d107eca14a7fc06dd885b2952346326e648cb
[pull/722]: https://github.com/apollographql/apollo-rs/pull/722
[pull/725]: https://github.com/apollographql/apollo-rs/pull/725
[pull/726]: https://github.com/apollographql/apollo-rs/pull/726

# [1.0.0-beta.4](https://crates.io/crates/apollo-compiler/1.0.0-beta.4) - 2023-10-16

## Features

- **JSON Serialisable compiler diagnostics - [lrlna] and [goto-bus-stop], [pull/698]:**
  This change brings back [JSON error format] for diagnostics introduced by
  [goto-bus-stop] in [pull/668] for compiler@0.11.3. As a result, diagnostics'
  line/column numbers are now also accessible as part of the public API.

  ```rust
  let json = expect_test::expect![[r#"
    {
      "message": "an executable document must not contain an object type definition",
      "locations": [
        {
          "line": 2,
          "column": 1
        }
      ]
    }"#]];
  let diagnostics = executable.validate(&schema).unwrap_err();
  diagnostics.iter().for_each(|diag| {
      assert_eq!(
          diag.get_line_column(),
          Some(GraphQLLocation { line: 2, column: 1 })
      );
      json.assert_eq(&serde_json::to_string_pretty(&diag.to_json()).unwrap());
  });
  ```

## Fixes

- **Don’t emit a validation error for relying on argument default - [SimonSapin], [pull/700]**
  A field argument or directive argument was incorrectly considered required
  as soon as it had a non-null type, even if it had a default value.

[pull/698]: https://github.com/apollographql/apollo-rs/pull/698
[pull/668]: https://github.com/apollographql/apollo-rs/pull/668
[pull/700]: https://github.com/apollographql/apollo-rs/pull/700
[JSON error format]: https://spec.graphql.org/draft/#sec-Errors.Error-Result-Format

# [1.0.0-beta.3](https://crates.io/crates/apollo-compiler/1.0.0-beta.3) - 2023-10-13

## BREAKING

- **Keep source files in `Arc<Map<…>>` everywhere - [SimonSapin], [pull/696]**
  Change struct fields from `sources: IndexMap<FileId, Arc<SourceFile>>` (in `Schema`)
  or `source: Option<(FileId, Arc<SourceFile>)>` (in `Document`, `ExecutablDocument`, `FieldSet`)
  to `sources: SourceMap`, with:

  ```rust
  pub type SourceMap = Arc<IndexMap<FileId, Arc<SourceFile>>>;
  ```

  Cases other than `Schema` still only have zero or one source when created by apollo-compiler,
  but it is now possible to make more sources available to diagnostics,
  for example when merging documents:

  ```rust
  Arc::make_mut(&mut doc1.sources).extend(doc2.sources.iter().map(|(k, v)| (*k, v.clone())));
  ```

## Features

- **Add iteration over individual diagnostics - [SimonSapin], [pull/696]:**

  ```rust
  let schema = Schema::parse(input, "schema.graphql");
  if let Err(errors) = schema.validate() {
      for error in errors.iter() {
          eprintln!("{error}")
      }
  }
  ```

## Fixes

- **Don’t panic in validation or omit diagnostics when a source location is missing - [SimonSapin], [pull/697]**
  In apollo-compiler 0.11 every element of the HIR always had a source location because
  it always came from a parsed input file.
  In 1.0 source location is always optional.
  When a node relevant to some diagnostic does not have a source location,
  the diagnostic should still be emitted but its labels (each printing a bit of source code)
  may be missing.
  Essential information should therefore be in the main message, not only in labels.

[pull/696]: https://github.com/apollographql/apollo-rs/pull/696
[pull/697]: https://github.com/apollographql/apollo-rs/pull/697

# [1.0.0-beta.2](https://crates.io/crates/apollo-compiler/1.0.0-beta.2) - 2023-10-10

## BREAKING

**Assorted `Schema` API changes - [SimonSapin], [pull/678]**

- Type of the `schema_definition` field changed
  from `Option<SchemaDefinition>` to `SchemaDefinition`.
  Default root operations based on object type names
  are now stored explicitly in `SchemaDefinition`.
  Serialization relies on a heuristic to decide on implicit schema definition.
- Removed `schema_definition_directives` method: no longer having an `Option` allows
  field `schema.schema_definition.directives` to be accessed directly
- Removed `query_root_operation`, `mutation_root_operation`, and `subscription_root_operation`
  methods. Instead `schema.schema_definition.query` etc can be accessed directly.

## Features

- **Add `executable::FieldSet` for a selection set with optional outer brackets - [lrlna], [pull/685] fixing [issue/681]**
  This is intended to parse string value of a [`FieldSet` custom scalar][fieldset]
  used in some Apollo Federation directives in the context of a specific schema and type.
  Its `validate` method calls a subset of validation rules relevant to selection sets.
  which is not part of a document.

  ```rust
  let input = r#"
    type Query {
      id: ID
      organization: Org
    }
    type Org {
      id: ID
    }
  "#;
  let schema = Schema::parse(input, "schema.graphql");
  schema.validate().unwrap();
  let input = "id organization { id }";
  let field_set = FieldSet::parse(&schema, "Query", input, "field_set.graphql");
  field_set.validate(&schema).unwrap();
  ```

- **Add opt-in configuration for “orphan” extensions to be “adopted” - [SimonSapin], [pull/678]**

  Type extensions and schema extensions without a corresponding definition
  are normally ignored except for recording a validation error.
  In this new mode, an implicit empty definition to extend is generated instead.
  This behavious is not the default, as it's non-standard.
  Configure a schema builder to opt in:

  ```rust
  let input = "extend type Query { x: Int }";
  let schema = apollo_compiler::Schema::builder()
      .adopt_orphan_extensions()
      .parse(input, "schema.graphql")
      .build();
  schema.validate()?;
  ```

## Fixes

- **Allow built-in directives to be redefined - [SimonSapin], [pull/684] fixing [issue/656]**
- **Allow schema extensions to extend a schema definition implied by object types named after default root operations - [SimonSapin], [pull/678] fixing [issues/682]**

[issue/656]: https://github.com/apollographql/apollo-rs/issues/656
[issue/681]: https://github.com/apollographql/apollo-rs/issues/681
[pull/678]: https://github.com/apollographql/apollo-rs/pull/678
[pull/684]: https://github.com/apollographql/apollo-rs/pull/684
[pull/685]: https://github.com/apollographql/apollo-rs/pull/685
[fieldset]: https://www.apollographql.com/docs/federation/subgraph-spec/#scalar-fieldset

# [1.0.0-beta.1](https://crates.io/crates/apollo-compiler/1.0.0-beta.1) - 2023-10-05

## BREAKING

Compared to 0.11, version 1.0 is a near-complete rewrite of the library
and revamp of the public API.
While in beta, there may still be breaking changes (though not as dramatic)
until 1.0.0 “final”.
If using a beta version, we recommend specifying an exact dependency in `Cargo.toml`:

```toml
apollo-compiler = "=1.0.0-beta.1"
```

## Features

The API is now centered on `Schema` and `ExecutableDocument` types.
Users no longer need to create a compiler, add inputs to it, and track them by ID.
Validation is now a method of these types, and returns a `Result` to indicate errors.

These types are serializable
(through `Display`, `.to_string()`, and a `.serialize()` config builder),
integrating the functionality of the apollo-encoder crate.

They are also mutable, and can be created programmatically out of thin air.
`Node<T>` is a thread-safe reference-counted smart pointer
that provides structural sharing and copy-on-write semantics.

# [0.11.3](https://crates.io/crates/apollo-compiler/0.11.3) - 2023-10-06

## Features

- expose line/column location and JSON format from diagnostics, by [goto-bus-stop] in [pull/668]

  You can now use `diagnostic.get_line_column()` to access the line/column number where a validation error occurred.

  `diagnostic.to_json()` returns a GraphQL error structure that's serializable with serde, matching the [JSON error format].

  ```rust
  let diagnostics = compiler.db.validate();
  let errors = diagnostics.into_iter().map(ApolloDiagnostic::to_json).collect::<Vec<_>>();

  let error_response = serde_json::to_string(&serde_json::json!({
      "errors": errors,
  }))?;
  ```


- improve validation error summaries, by [goto-bus-stop] in [pull/674]

  Adds more context and a more consistent voice to the "main" message for validation errors. They are now concise,
  matter-of-fact descriptions of the problem. Information about how to solve the problem is usually already provided
  by labels and notes on the diagnostic.

  > - operation `getName` is defined multiple times
  > - interface `NamedEntity` implements itself

  The primary use case for this is to make `diagnostic.data.to_string()` return a useful message for text-only error
  reports, like in JSON responses. The JSON format for diagnostics uses these new messages.

[pull/674]: https://github.com/apollographql/apollo-rs/pull/674

# [0.11.2](https://crates.io/crates/apollo-compiler/0.11.2) - 2023-09-11

## Features

- Add `validate_standalone_executable` function to validate an executable document without access to a schema, by [goto-bus-stop] in [pull/631], [issue/629]

  This runs just those validations that can be done on operations without knowing the types of things.

  ```rust
  let compiler = ApolloCompiler::new();
  let file_id = compiler.add_executable(r#"
  {
    user { ...userData }
  }
  "#, "query.graphql");
  let diagnostics = compiler.db.validate_standalone_executable(file_id);
  // Complains about `userData` fragment not existing, but does not complain about `user` being an unknown query.
  ```

[pull/631]: https://github.com/apollographql/apollo-rs/pull/631
[issue/629]: https://github.com/apollographql/apollo-rs/issues/629

## Fixes

- validate input value types, by [goto-bus-stop] in [pull/642]

  This fixes an oversight in the validation rules implemented by `compiler.db.validate()`. Previously, incorrect
  types on input values and arguments were not reported:

  ```graphql
  type ObjectType {
    id: ID!
  }
  input InputObject {
    # accepted in <= 0.11.1, reports "TypeThatDoesNotExist is not in scope" in 0.11.2
    property: TypeThatDoesNotExist
    # accepted in <= 0.11.1, reports "ObjectType is not an input type" in 0.11.2
    inputType: ObjectType
  }
  ```

[pull/642]: https://github.com/apollographql/apollo-rs/pull/642

# [0.11.1](https://crates.io/crates/apollo-compiler/0.11.1) - 2023-08-24

## Features

- disable colours in diagnostics output if the terminal is not interactive, by [EverlastingBugstopper] in [pull/628], [issue/499]

[EverlastingBugstopper]: https://github.com/EverlastingBugstopper
[pull/628]: https://github.com/apollographql/apollo-rs/pull/628
[issue/499]: https://github.com/apollographql/apollo-rs/issues/499

# [0.11.0](https://crates.io/crates/apollo-compiler/0.11.0) - 2023-08-18

## Features

- add `InterfaceTypeDefinition::implementors(&db)` to list object types and other interfaces that implement an interface, by [Geal] in [pull/616]

[Geal]: https://github.com/Geal
[pull/616]: https://github.com/apollographql/apollo-rs/pull/616

## Fixes

- fix `SelectionSet::is_introspection` when the same fragment is spread multiple times, by [glasser] in [pull/614], [issue/613]

[glasser]: https://github.com/glasser
[issue/613]: https://github.com/apollographql/apollo-rs/issues/613
[pull/614]: https://github.com/apollographql/apollo-rs/pull/614

## Maintenance

- update `apollo-parser` to 0.6.0, by [goto-bus-stop] in [pull/621]

[pull/621]: https://github.com/apollographql/apollo-rs/pull/621

# [0.10.0](https://crates.io/crates/apollo-compiler/0.10.0) - 2023-06-20

## BREAKING

- `SelectionSet::merge` is renamed to `SelectionSet::concat` to clarify that it doesn't do field merging, by [goto-bus-stop] in [pull/570]
- `hir::InlineFragment::type_condition` now only returns `Some()` if a type condition was explicitly specified, by [goto-bus-stop] in [pull/586]

[pull/570]: https://github.com/apollographql/apollo-rs/pull/570
[pull/586]: https://github.com/apollographql/apollo-rs/pull/586

## Features

- add `root_operation_name(OperationType)` helper method on `hir::SchemaDefinition` by [SimonSapin] in [pull/579]
- add an `UndefinedDirective` diagnostic type, by [goto-bus-stop] in [pull/587]

  This is used for directives instead of `UndefinedDefinition`.

[pull/579]: https://github.com/apollographql/apollo-rs/pull/579
[pull/587]: https://github.com/apollographql/apollo-rs/pull/587

## Fixes

- accept objects as values for custom scalars, by [goto-bus-stop] in [pull/585]

  The GraphQL spec is not entirely clear on this, but this is used in the real world with things
  like the `_Any` type in Apollo Federation.

[pull/585]: https://github.com/apollographql/apollo-rs/pull/585

## Maintenance

- update dependencies, by [goto-bus-stop] in [commit/daf918b]
- add a test for validation with `set_type_system_hir()`, by [goto-bus-stop] in [pull/583]

[commit/daf918b]: https://github.com/apollographql/apollo-rs/commit/daf918b62a19242bf1b8863dd598ac2912a7074e
[pull/583]: https://github.com/apollographql/apollo-rs/pull/583

# [0.9.4](https://crates.io/crates/apollo-compiler/0.9.4) - 2023-06-05

## Features

- accept any primitive value type for custom scalar validation, by [lrlna] in [pull/575]

  If you provide a value to a custom scalar in your GraphQL source text, apollo-compiler
  now accepts any value type. Previously it was not possible to write values for custom
  scalars into a query or schema because the value you wrote would never match the custom
  scalar type.

  This now works:

  ```graphql
  scalar UserID @specifiedBy(url: "https://my-app.net/api-docs/users#id")
  type Query {
    username (id: UserID): String
  }
  ```

  ```graphql
  {
    username(id: 575)
  }
  ```

- add type name to the `UndefinedField` diagnostic data, by [goto-bus-stop] in [pull/577]

  When querying a field that does not exist, the type name that's being queried is stored on
  the diagnostic, so you can use it when handling the error.

[pull/575]: https://github.com/apollographql/apollo-rs/pull/575
[pull/577]: https://github.com/apollographql/apollo-rs/pull/577

# [0.9.3](https://crates.io/crates/apollo-compiler/0.9.3) - 2023-05-26

## Fixes

- fix nullable / non-nullable validations inside lists, by [lrlna] in [pull/567]

  Providing a variable of type `[Int!]!` to an argument of type `[Int]` is now allowed.

[pull/567]: https://github.com/apollographql/apollo-rs/pull/567

## Maintenance

- use official ariadne release, by [goto-bus-stop] in [pull/568]

[pull/568]: https://github.com/apollographql/apollo-rs/pull/568

# [0.9.2](https://crates.io/crates/apollo-compiler/0.9.2) - 2023-05-23

## Features

- add `as_$type()` methods to `hir::Value`, by [goto-bus-stop] in [pull/564]

  These methods simplify casting the `hir::Value` enum to single Rust types.
  Added methods:

  - `hir::Value::as_i32() -> Option<i32>`
  - `hir::Value::as_f64() -> Option<f64>`
  - `hir::Value::as_str() -> Option<&str>`
  - `hir::Value::as_bool() -> Option<bool>`
  - `hir::Value::as_list() -> Option<&Vec<Value>>`
  - `hir::Value::as_object() -> Option<&Vec<(Name, Value)>>`
  - `hir::Value::as_variable() -> Option<&Variable>`

[pull/564]: https://github.com/apollographql/apollo-rs/pull/564

## Fixes

- non-nullable variables should be accepted for nullable args, by [lrlna] in [pull/565]

   Fixes several `null`-related issues from 0.9.0.

- add an `UndefinedVariable` diagnostic, by [goto-bus-stop] in [pull/563]

   Previously undefined variables were reported with an `UndefinedDefinition` diagnostic.
   Splitting it up lets us provide a better error message for missing variables.

[pull/563]: https://github.com/apollographql/apollo-rs/pull/563
[pull/565]: https://github.com/apollographql/apollo-rs/pull/565

# [0.9.1](https://crates.io/crates/apollo-compiler/0.9.1) - 2023-05-19

## Fixes

- Update the apollo-parser dependency version, by [goto-bus-stop] in [pull/559]

[pull/559]: https://github.com/apollographql/apollo-rs/pull/559

# [0.9.0](https://crates.io/crates/apollo-compiler/0.9.0) - 2023-05-12

This release completes GraphQL validation specification, making the compiler spec-compliant.

You can validate the entire corpus of the compiler, or run individual compiler validation rules. The example below runs the whole corpus, as well specifically runs `compiler.db.validate_executable(file_id)` for each of the two defined operations.

```rust
let schema = r#"
type Query {
  cat: Cat
}

type Cat{
  name: String!
  nickname: String
  purrVolume: Int
  doesKnowCommand(catCommand: CatCommand!): Boolean!
}

enum CatCommand {
  HOP
}
    "#;

let cat_name_op = r#"
query getCatName {
  cat {
    name
  }
}
    "#;

let cat_command_op = r#"
query getCatName {
  cat {
    doesNotKnowCommand
  }
}
    "#;
let mut compiler = ApolloCompiler::new();
compiler.add_type_system(schema, "schema.graphl");
let cat_name_file = compiler.add_executable(cat_name_op, "cat_name_op.graphql");
let cat_command_file = compiler.add_executable(cat_command_op, "cat_command_op.graphql");

// validate both the operation and the type system
let all_diagnostics = compiler.validate();
assert_eq!(all_diagnostics.len(), 1);

// validate just the executables individual
let cat_name_op_diagnotics = compiler.db.validate_executable(cat_name_file);
assert!(cat_name_op_diagnotics.is_empty());

let cat_command_op_diagnotics = compiler.db.validate_executable(cat_command_file);
// This one has an error, where a field queries is not defined.
assert_eq!(cat_command_op_diagnotics.len(), 1);
for diag in cat_command_op_diagnotics {
    println!("{}", diag);
}
```

## BREAKING

- remove `impl Default` for ApolloCompiler, by [dariuszkuc] in [pull/542]
- align HIR extension getters to those of their type definition, by [lrlna] in [pull/540]

  The following methods were changed:
  - `InputObjectTypeExtension.fields_definition()` -> `InputObjectTypeDefinition.fields()`
  - `ObjectTypeExtension.fields_definition()` -> `ObjectTypeExtension.fields()`
  - `InterfaceTypeExtension.fields_definition()` -> `InterfaceTypeExtension.fields()`
  - `EnumTypeExtension.enum_values_definition()` -> `EnumTypeExtension.values()`
  - `UnionTypeExtension.union_members()` -> `UnionTypeExtension.members()`

## Features

- validate values are of correct type, by [lrlna]  in [pull/550]
- support the built-in `@deprecated` directive on arguments and input values, by [goto-bus-stop] in [pull/518]
- validate that variable usage is allowed, by [lrlna] in [pull/537]
- validate executable documents do not contain type definitions, by [goto-bus-stop] in [pull/535]
- validate union extensions, by [goto-bus-stop] in [pull/534]
- validate input object extensions, by [goto-bus-stop] in [pull/533]
- validate interface extensions, by [goto-bus-stop] in [pull/532]
- validate enum extensions, by [goto-bus-stop] in [pull/528]
- validate object type extensions, by [goto-bus-stop] in [pull/524]
- validate fragment spread is possible, by [goto-bus-stop] in [pull/511]

## Fixes

- fix recursion cycle in `is_introspection` HIR getter, by [allancalix] and [goto-bus-stop] in [pull/544] and [pull/552]

[allancalix]: https://github.com/allancalix
[pull/511]: https://github.com/apollographql/apollo-rs/pull/511
[pull/524]: https://github.com/apollographql/apollo-rs/pull/524
[pull/518]: https://github.com/apollographql/apollo-rs/pull/518
[pull/528]: https://github.com/apollographql/apollo-rs/pull/528
[pull/532]: https://github.com/apollographql/apollo-rs/pull/532
[pull/533]: https://github.com/apollographql/apollo-rs/pull/533
[pull/534]: https://github.com/apollographql/apollo-rs/pull/534
[pull/535]: https://github.com/apollographql/apollo-rs/pull/535
[pull/537]: https://github.com/apollographql/apollo-rs/pull/537
[pull/540]: https://github.com/apollographql/apollo-rs/pull/540
[pull/542]: https://github.com/apollographql/apollo-rs/pull/542
[pull/544]: https://github.com/apollographql/apollo-rs/pull/544
[pull/550]: https://github.com/apollographql/apollo-rs/pull/550
[pull/552]: https://github.com/apollographql/apollo-rs/pull/552

# [0.8.0](https://crates.io/crates/apollo-compiler/0.8.0) - 2023-04-13

## BREAKING

There is now an API to set parser's token limits via `apollo-compiler`. To
accommodate an additional limit, we changed the API to set several limits
simultaneously.

```rust
let op = r#"
    query {
        a {
            a {
                a {
                    a
                }
            }
        }
    }
"#;
let mut compiler = ApolloCompiler::new().token_limit(22).recursion_limit(10);
compiler.add_executable(op, "op.graphql");
let errors = compiler.db.syntax_errors();

assert_eq!(errors.len(), 1)
```

by [lrlna] in [pull/512]

## Features

- validate fragment definitions are used, by [gocamille] in [pull/483]
- validate fragment type condition exists in the type system and are declared on composite types, by [gocamille] in [pull/483]
- validate fragment definitions do not contain cycles, by [goto-bus-stop] in [pull/518]

## Fixes

- fix duplicate directive location info, by [goto-bus-stop]  in [pull/516]
- use `LimitExceeded` diagnostic for limit related errors, by [lrlna] in [pull/520]

[gocamille]: https://github.com/gocamille
[pull/483]: https://github.com/apollographql/apollo-rs/pull/483
[pull/512]: https://github.com/apollographql/apollo-rs/pull/512
[pull/516]: https://github.com/apollographql/apollo-rs/pull/516
[pull/520]: https://github.com/apollographql/apollo-rs/pull/520

# [0.7.2](https://crates.io/crates/apollo-compiler/0.7.2) - 2023-04-03

## Features

- validate fragment spread target is defined, by [goto-bus-stop] in [pull/506]
- validate circular input objects, by [lrlna] in [pull/505]

## Fixes

- `db.interfaces()` checks pre-computed hir for interfaces first, by [lrlna] in [de4baea]

[de4baea]: https://github.com/apollographql/apollo-rs/commit/de4baea13745089ace3821bccc30cf1c4008ba20
[pull/505]: https://github.com/apollographql/apollo-rs/pull/505
[pull/506]: https://github.com/apollographql/apollo-rs/pull/506

# [0.7.1](https://crates.io/crates/apollo-compiler/0.7.1) - 2023-03-28

## Features

- validate indirectly self-referential directives by [goto-bus-stop] in [pull/494]

## Fixes

- include built-in enum types in `db.type_system()` query by [SimonSapin] in [pull/501]
- `field.field_definition()` works for interface types by [zackangelo] in [pull/502]
- validate used variables in lists and objects by [yanns] in [pull/497]

[yanns]: https://github.com/yanns
[zackangelo]: https://github.com/zackangelo
[pull/494]: https://github.com/apollographql/apollo-rs/pull/494
[pull/497]: https://github.com/apollographql/apollo-rs/pull/497
[pull/501]: https://github.com/apollographql/apollo-rs/pull/501
[pull/502]: https://github.com/apollographql/apollo-rs/pull/502

# [0.7.0](https://crates.io/crates/apollo-compiler/0.7.0) - 2023-03-28

> Important: X breaking changes below, indicated by **BREAKING**

This release encompasses quite a few validation rules the compiler was missing.
Here, we primarily focused on field and directive validation, as well as supporting
multi-file diagnostics.

## BREAKING

- `find_operation` query now mimics spec's
[`getOperation`](https://spec.graphql.org/October2021/#GetOperation())
functionality and returns the anonymous operation if `None` is specified for
operation name; by [lrlna] in [pull/447]
- Extensions are applied implicitly in HIR by [SimonSapin] in [pull/481],
[pull/482], and [pull/484]

Adding a GraphQL type extension is similar to modifying a type.
This release makes a number of breaking changes to API signatures and behavior
so these modifications are accounted for implicitly.
For example, `interface.field(name)` may now return a field
from an `extend interface` extension or from the original `interface` definition.
We expect that most callers don’t need to tell the difference.
For callers that do, methods with a `self_` prefix are added (or renamed)
for accessing components of a definition itself as opposed to added by an extension.

Renamed methods:

- `SchemaDefinition::root_operation_type_definition` → `self_root_operations`
- `ObjectTypeDefinition::fields_definition` → `self_fields`
- `InterfaceTypeDefinition::fields_definition` → `self_fields`
- `InputObjectTypeDefinition::input_fields_definition` → `self_fields`
- `ObjectTypeDefinition::implements_interfaces` → `self_implements_interfaces`
- `InterfaceTypeDefinition::implements_interfaces` → `self_implements_interfaces`
- `UnionTypeDefinition::union_members` → `self_members`
- `EnumTypeDefinition::enum_values_definition` → `self_values`
- `TypeDefiniton::directives` → `self_directives`
- `SchemaDefiniton::directives` → `self_directives`
- `EnumTypeDefiniton::directives` → `self_directives`
- `UnionTypeDefiniton::directives` → `self_directives`
- `ObjectTypeDefiniton::directives` → `self_directives`
- `ScalarTypeDefiniton::directives` → `self_directives`
- `InterfaceTypeDefiniton::directives` → `self_directives`
- `InputObjectTypeDefiniton::directives` → `self_directives`

Method names freed by the above are now redefined with new behaviour and
signature, and include extensions:

- `ObjectTypeDefinition::implements_interfaces() -> impl Iterator`
- `InterfaceTypeDefinition::implements_interfaces() -> impl Iterator`
- `TypeDefiniton::directives() -> impl Iterator`
- `SchemaDefiniton::directives() -> impl Iterator`
- `EnumTypeDefiniton::directives() -> impl Iterator`
- `UnionTypeDefiniton::directives() -> impl Iterator`
- `ObjectTypeDefiniton::directives() -> impl Iterator`
- `ScalarTypeDefiniton::directives() -> impl Iterator`
- `InterfaceTypeDefiniton::directives() -> impl Iterator`
- `InputObjectTypeDefiniton::directives() -> impl Iterator`

Methods whose behaviour and signature changed, where each method now returns the
name of an object type instead of its definition:

- `SchemaDefinition::query() -> Option<&str>`
- `SchemaDefinition::mutation() -> Option<&str>`
- `SchemaDefinition::subscription() -> Option<&str>`

Methods whose behaviour changed to consider extensions, and no signature has changed

- `TypeDefinition::field(name) -> Option`
- `ObjectTypeDefinition::field(name) -> Option`
- `InterfaceTypeDefinition::field(name) -> Option`

New methods which take extensions into consideration:

- `SchemaDefinition::root_operations() -> impl Iterator`
- `ObjectTypeDefinition::fields() -> impl Iterator`
- `ObjectTypeDefinition::implements_interface(name) -> bool`
- `InterfaceTypeDefinition::fields() -> impl Iterator`
- `InterfaceTypeDefinition::implements_interface(name) -> bool`
- `InputObjectTypeDefinition::self_fields() -> &[_]`
- `InputObjectTypeDefinition::fields() -> impl Iterator`
- `InputObjectTypeDefinition::field(name) -> Option`
- `UnionTypeDefinition::members() -> impl Iterator`
- `UnionTypeDefinition::has_member(name) -> bool`
- `EnumTypeDefinition::values() -> impl Iterator`
- `EnumTypeDefinition::value(name) -> Option`

New methods for every type which have a `directives` method:

- `directive_by_name(name) -> Option`
- `directives_by_name(name) -> impl Iterator`

## Features

- support mutli-file diagnostics by [goto-bus-stop] in [pull/414]
- validate directive locations by [lrlna] in [pull/417]
- validate undefined directives by [lrlna] in [pull/417]
- validate non-repeatable directives in a given location by [goto-bus-stop] in [pull/488]
- validate conflicting fields in a selection set (spec: fields can merge) by [goto-bus-stop] in [pull/470]
- validate introspection fields in subscriptions by [gocamille] in [pull/438]
- validate required arguments by [goto-bus-stop] in [pull/452]
- validate unique variables by [lrlna] in [pull/455]
- validate variables are of input type by [lrlna] in [pull/455]
- validate root operation type is of Object Type by [lrlna] in [pull/419]
- validate nested fields in selection sets by [erikwrede] in [pull/441]
- validate extension existance and kind by [goto-bus-stop] in [pull/458]
- validate leaf field selection by [yanns] in [pull/465]
- introduce `op.is_introspection` helper method by [jregistr] in [pull/421]
- built-in graphql types, including introspection types, are now part of the
compiler context by [lrlna] in [pull/489]

## Fixes

- fix variables in directive arguments being reported as unused [goto-bus-stop] in [pull/487]
- `op.operation_ty()` does not deref [lrlna] in [pull/434]

## Maintenance

- tests for operation field type resolution v.s. type extensions by [SimonSapin] in [pull/492]
- using [salsa::invoke] macro to annotate trait function location by [lrlna] in [pull/491]
- use `Display` for `hir::OperationType` and `hir::DirectiveLocation` by [goto-bus-stop] in [pull/435]
- rework and simplify validation database by [lrlna] in [pull/436]
- reset `FileId` between directory tests by [goto-bus-stop] in [pull/437]
- remove unncessary into_iter() calls by [goto-bus-stop] in [pull/472]
- check test numbers are unique in test output files by [goto-bus-stop] in [pull/471]

[jregistr]: https://github.com/jregistr
[erikwrede]: https://github.com/erikwrede
[pull/414]: https://github.com/apollographql/apollo-rs/pull/414
[pull/417]: https://github.com/apollographql/apollo-rs/pull/417
[pull/419]: https://github.com/apollographql/apollo-rs/pull/419
[pull/421]: https://github.com/apollographql/apollo-rs/pull/421
[pull/434]: https://github.com/apollographql/apollo-rs/pull/434
[pull/435]: https://github.com/apollographql/apollo-rs/pull/435
[pull/436]: https://github.com/apollographql/apollo-rs/pull/436
[pull/437]: https://github.com/apollographql/apollo-rs/pull/437
[pull/441]: https://github.com/apollographql/apollo-rs/pull/441
[pull/447]: https://github.com/apollographql/apollo-rs/pull/447
[pull/452]: https://github.com/apollographql/apollo-rs/pull/452
[pull/455]: https://github.com/apollographql/apollo-rs/pull/455
[pull/458]: https://github.com/apollographql/apollo-rs/pull/458
[pull/465]: https://github.com/apollographql/apollo-rs/pull/465
[pull/470]: https://github.com/apollographql/apollo-rs/pull/470
[pull/471]: https://github.com/apollographql/apollo-rs/pull/471
[pull/472]: https://github.com/apollographql/apollo-rs/pull/472
[pull/481]: https://github.com/apollographql/apollo-rs/pull/481
[pull/482]: https://github.com/apollographql/apollo-rs/pull/482
[pull/484]: https://github.com/apollographql/apollo-rs/pull/484
[pull/487]: https://github.com/apollographql/apollo-rs/pull/487
[pull/488]: https://github.com/apollographql/apollo-rs/pull/488
[pull/489]: https://github.com/apollographql/apollo-rs/pull/489
[pull/491]: https://github.com/apollographql/apollo-rs/pull/491
[pull/492]: https://github.com/apollographql/apollo-rs/pull/492

# [0.6.0](https://crates.io/crates/apollo-compiler/0.6.0) - 2023-01-18

This release has a few breaking changes as we try to standardise APIs across the
compiler. We appreciate your patience with these changes. If you run into trouble, please [open an issue].

## BREAKING

- Rename `compiler.create_*` methods to `compiler.add_*`, [SimonSapin] in [pull/412]
- Rename `schema` to `type_system` for `compiler.add_` and `compiler.update_`
methods, [SimonSapin] in [pull/413]
- Unify `ty`, `type_def` and `kind` namings in HIR, [lrlna] in [pull/415]
  - in `Type` struct impl: `ty()` --> `type_def()`
  - in `TypeDefinition` struct impl: `ty()` --> `kind()`
  - in `FragmentDefinition` struct impl: `ty()` --> `type_def()`
  - in `RootOperationTypeDefinition` struct: `operation_type` field -->
  `operation_ty`

## Features

- `FileId`s are unique per process, [SimonSapin] in [405]
- Type alias `compiler.snapshot()` return type to `Snapshot`, [SimonSapin] in
[410]
- Introduce a type system high-level intermediate representation (HIR) as input
to the compiler, [SimonSapin] in [407]

## Fixes

- Use `#[salsa::transparent]` for `find_*` queries, i.e. not caching query results, [lrlna] in [403]

## Maintenance

- Add compiler benchmarks, [lrlna] in [404]

## Documentation

- Document `apollo-rs` runs on stable, [SimonSapin] in [402]

[open an issue]: https://github.com/apollographql/apollo-rs/issues/new/choose
[pull/412]: https://github.com/apollographql/apollo-rs/pull/412
[pull/413]: https://github.com/apollographql/apollo-rs/pull/413
[pull/415]: https://github.com/apollographql/apollo-rs/pull/415

# [0.5.0](https://crates.io/crates/apollo-compiler/0.5.0) - 2023-01-04

## Highlights

### Multi-file support

You can now build a compiler from multiple sources. This  is especially useful
when various parts of a GraphQL document are coming in at different times and
need to be analysed as a single context. Or, alternatively, you are looking to
lint or validate multiple GraphQL files part of the same context in a given directory or workspace.

The are three different kinds of sources:

- `document`: for when a source is composed of executable and type system
definitions, or you're uncertain of definitions types
- `schema`: for sources with type system definitions or extensions
- `executable`: for sources with executable definitions/GraphQL queries

You can add a source with `create_` and update it with `update_`, for example
`create_document` and `update_document`. Here is an example:

```rust
    let schema = r#"
type Query {
  dog: Dog
}

type Dog {
  name: String!
}
    "#;

    let query = r#"
query getDogName {
  dog {
    name
  }
}

# duplicate name, should show up in diagnostics
query getDogName {
  dog {
    owner {
      name
    }
  }
}
    "#;
    let updated_schema = r#"
type Query {
  dog: Dog
}

type Dog {
  name: String!
  owner: Human
}

type Human {
  name: String!
}
    "#;
    let mut compiler = ApolloCompiler::new();
    let schema_id = compiler.create_schema(schema, "schema.graphl");
    let executable_id = compiler.create_executable(query, "query.graphql");
    compiler.update_schema(updated_schema, schema_id);
```

For more elaborate examples, please refer to [`multi_source_validation`] and
[`file_watcher`] examples in the `examples` dir.

We look forward to your feedback on this feature, should you be using it.

Completed in [pull/368] in collaboration with [goto-bus-stop], [SimonSapin] and
[lrlna].

## BREAKING

- Remove UUID helpers and related UUID APIs from database by [SimonSapin] in
[pull/391]
- Merge `DocumentDatabase` trait into `HIRDatabase` by [SimonSapin] in
[pull/394]
- Replace `hir::Definition` enum with `hir::TypeSystemDefinitions` struct by
[SimonSapin] in [pull/395]
- `db.type_system_definitions` returns a `TypeSystemDefinitions` by [SimonSapin]
in [pull/395]
- Remove `db.db_definitions`, `find_definition_by_name` and
`find_type_system_definition_by_name` by [SimonSapin] in [pull/395]
- Remove queries returning type extensions, instead type definitions in the HIR
contain extension information by [SimonSapin] in [pull/387]

## Features

- `db.fragments`, `db.object_types`, `db.scalars`, `db.enums`, `db.unions`,
`db.interfaces`, `db.input_objects`, and `db.directive_definitions` return
name-indexed maps by [SimonSapin] in [pull/387]

[`file_watcher`]: https://github.com/apollographql/apollo-rs/blob/eb9687fc64dfe0bf618f2025f633e52950940b8a/crates/apollo-compiler/examples/file_watcher.rs
[`multi_source_validation`]: https://github.com/apollographql/apollo-rs/blob/8c66c2c36053ff592682504276307a3fead0b3ad/crates/apollo-compiler/examples/multi_source_validation.rs
[pull/368]: https://github.com/apollographql/apollo-rs/pull/368
[pull/391]: https://github.com/apollographql/apollo-rs/pull/391
[pull/394]: https://github.com/apollographql/apollo-rs/pull/394
[pull/395]: https://github.com/apollographql/apollo-rs/pull/395
[pull/387]: https://github.com/apollographql/apollo-rs/pull/387

# [0.4.1](https://crates.io/crates/apollo-compiler/0.4.1) - 2022-12-13

## Features

- **add new APIs - [SimonSapin], [pull/382]**
  - [`db.find_enum_by_name()`] to look up an `EnumTypeDefinition`.
  - [`directive.argument_by_name()`] to look up the value of an argument to a directive call.
  - [`scalar_type.is_built_in()`] to check if a `ScalarTypeDefinition` is defined by the GraphQL spec rather than the schema text.
  - [`enum_value.directives()`] to access the directives used on an enum value.
  - `hir::Float` is now `Copy` so it can be passed around more easily; use [`hir_float.get()`] to access the underlying `f64` or [`hir_float.to_i32_checked()`] to convert to an `i32`.

  [pull/382]: https://github.com/apollographql/apollo-rs/pull/382
  [`db.find_enum_by_name()`]: https://docs.rs/apollo-compiler/0.4.1/apollo_compiler/trait.DocumentDatabase.html#tymethod.find_union_by_name
  [`directive.argument_by_name()`]: https://docs.rs/apollo-compiler/0.4.1/apollo_compiler/database/hir/struct.Directive.html#method.argument_by_name
  [`scalar_type.is_built_in()`]: https://docs.rs/apollo-compiler/0.4.1/apollo_compiler/database/hir/struct.ScalarTypeDefinition.html#method.is_built_in
  [`enum_value.directives()`]: https://docs.rs/apollo-compiler/0.4.1/apollo_compiler/database/hir/struct.EnumValueDefinition.html#method.directives
  [`hir_float.get()`]: https://docs.rs/apollo-compiler/0.4.1/apollo_compiler/database/hir/struct.Float.html#method.get
  [`hir_float.to_i32_checked()`]: https://docs.rs/apollo-compiler/0.4.1/apollo_compiler/database/hir/struct.Float.html#method.to_i32_checked

## Fixes

- **do not panic when creating HIR from a parse tree with syntax errors - [goto-bus-stop], [pull/381]**

  When using the compiler, nodes with syntax errors in them are ignored. As syntax errors are returned
  from the parser, you can still tell that something is wrong. The compiler just won't crash the whole
  program anymore.

  [pull/381]: https://github.com/apollographql/apollo-rs/pull/381

# [0.4.0](https://crates.io/crates/apollo-compiler/0.4.0) - 2022-11-29

## Features

- **add parser recursion limit API - [SimonSapin], [pull/353], [issue/296]**

  Calling `ApolloCompiler::with_recursion_limit` instead of `ApolloCompiler::new`
  makes the compiler configure [the corresponding parser limit][with].
  This limit protects against stack overflow and is enabled either way.
  Configuring it may be useful for example if you’re also configuring the stack size.

  [pull/353]: https://github.com/apollographql/apollo-rs/pull/353
  [issue/296]: https://github.com/apollographql/apollo-rs/issues/296
  [with]: https://docs.rs/apollo-parser/0.3.1/apollo_parser/struct.Parser.html#method.recursion_limit

- **expose the repeatable attribute on `DirectiveDefinition` - [allancalix], [pull/367]**

  There was previously no way to access the `repeatable` field on the `DirectiveDefinition` type.
  This field is required for validation rules.

  [pull/367]: https://github.com/apollographql/apollo-rs/pull/367

- **add type extensions - [SimonSapin], [pull/369]**

  apollo-compiler now partially supports GraphQL `extend` types. The `is_subtype` query takes
  extensions into account.

  Some other parts of the compiler, like validation, do not yet support extensions.

  [pull/369]: https://github.com/apollographql/apollo-rs/pull/369

## Fixes

- **fix `@include` allowed directive locations - [allancalix], [pull/366]**

  The locations for the `@include` directive wrongly specified `FragmentDefinition` instead of `FragmentSpread`.
  It now matches the spec.

  [pull/366]: https://github.com/apollographql/apollo-rs/pull/366

## Maintenance

- **avoid double lookup in `SchemaDefinition::{query,mutation,subscription}` - [SimonSapin], [pull/364]**

  [pull/364]: https://github.com/apollographql/apollo-rs/pull/364

# [0.3.0](https://crates.io/crates/apollo-compiler/0.3.0) - 2022-11-02

## Breaking

- **compiler.parse is renamed to compiler.ast - [lrlna], [pull/290]**

  `compiler.ast()` returns the `SyntaxTree` produced by the parser and is much
  clearer method than `compiler.parse()`.

  [pull/290]: https://github.com/apollographql/apollo-rs/pull/290

- **selection.ty(db) now expects a `db` parameter - [lrlna], [pull/290]**

  As byproduct of separating compiler's query_groups into individual components.
  Selection's type can now be accessed like so:

    ```rust
    let ctx = ApolloCompiler::new(input);
    let top_product_fields: Vec<String> = top_products
      .iter()
      .filter_map(|field| Some(field.ty(&ctx.db)?.name()))
      .collect();
    ```


- **removes db.definitions() API - [lrlna], [pull/295]**

  `db.definitions()` returned a `!Send` value that is no longer possible with
  the `ParallelDatabase` implementation.

  To access HIR definitions, use `db.db_definitions()` and `db.type_system_definitions`.

  [pull/295]: https://github.com/apollographql/apollo-rs/pull/295

## Features

- **add subtype_map and is_subtype queries - [lrlna]/[SimonSapin], [pull/333]**

  This allows users to check whether a particular type is a subtype of another
  type. For example, in a UnionDefinition such as `union SearchResult = Photo |
  Person`, `Person` is a suptype of `SearchResult`. In an InterfaceDefinition such
  as `type Business implements NamedEntity & ValuedEntity { # fields }`,
  `Business` is a subtype of `NamedEntity`.

  [pull/333]: https://github.com/apollographql/apollo-rs/pull/333

- **pub compiler storage - allow database composition - [lrlna], [pull/328]**

  This allows for internal query_groups to be exported, and allows users to
  compose various databases from compiler's existing dbs and their queries.

  This is how you'd create a database with storage from apollo-compiler:

    ```rust
    use apollo_compiler::{database::{AstStorage, DocumentStorage}};

    #[salsa::database(AstStorage, DoumentStorage)]
    pub struct AnotherDatabase {
        pub storage: salsa::Storage<AnotherDatabase>,
    }
    ```

  You can also see a more detailed linting example in [examples] dir.

  [pull/328]: https://github.com/apollographql/apollo-rs/pull/328
  [examples]: ./examples/extend_db.rs

- **validate argument name uniqueness - [goto-bus-stop], [pull/317]**

  It's an error to declare or provide multiple arguments by the same name, eg:

    ```graphql
    type Query {
      things(offset: Int!, offset: Int!): [Thing]
      # ERR: duplicate argument definition: offset
    }
    ```

    ```graphql
    query GetThings {
      things(offset: 10, offset: 20) { id }
      # ERR: duplicate argument values: offset
    }
    ```

  This adds `UniqueArgument` diagnostics and checks for argument duplications in:
  field definitions, fields, directives, interfaces and directive definitions.

  [pull/317]: https://github.com/apollographql/apollo-rs/pull/317

- **getter for directives in HIR FragmentSpread - [allancalix], [pull/315]**

  Allow accessing directives in a given FragmentSpread node in a high-level
  intermediate representation of the compiler.

  [pull/315]: https://github.com/apollographql/apollo-rs/pull/315

- **create validation database - [lrlna], [pull/303]**

  All validation now happens in its own database, which can be accessed with
  `ValidationDatabase` and `ValidationStorage`.

  [pull/303]: https://github.com/apollographql/apollo-rs/pull/303

- **thread-safe compiler: introduce snapshots - [lrlna], [pull/295] + [pull/332]**

  Implements `ParallelDatabase` for `RootDatabase` of the compiler. This allows
  us to create snapshots that can allow users to query the database from
  multiple threads. For example:

    ```rust
    let input = r#"
    type Query {
      website: URL,
      amount: Int
    }

    scalar URL @specifiedBy(url: "https://tools.ietf.org/html/rfc3986")
    "#;

    let ctx = ApolloCompiler::new(input);
    let diagnostics = ctx.validate();
    for diagnostic in &diagnostics {
        println!("{}", diagnostic);
    }

    assert!(diagnostics.is_empty());

    let snapshot = ctx.snapshot();
    let snapshot2 = ctx.snapshot();

    let thread1 = std::thread::spawn(move || snapshot.find_object_type_by_name("Query".into()));
    let thread2 = std::thread::spawn(move || snapshot2.scalars());

    thread1.join().expect("object_type_by_name panicked");
    thread2.join().expect("scalars failed");
    ```

  [pull/332]: https://github.com/apollographql/apollo-rs/pull/332

- **add description getters to compiler's HIR nodes - [aschaeffer], [pull/289]**

  Expose getters for descriptions that can be accessed for any definitions that
  support them. For example:

    ```rust
    let input = r#"
    "Books in a given libary"
    type Book {
      id: ID!
    }
    "#;

    let ctx = ApolloCompiler::new(input);

    let desc = ctx.db.find_object_type_by_name("Book".to_string()).unwrap().description();
    ```

  [aschaeffer]: https://github.com/aschaeffer
  [pull/289]: https://github.com/apollographql/apollo-rs/pull/289

## Fixes

- **update parser version - [goto-bus-stop], [pull/331]**

  [pull/331]: https://github.com/apollographql/apollo-rs/pull/331

- **unused variables return an error diagnostic - [lrlna], [pull/314]**

  We were previously returning a warning for any unused variables, it is now
  reported as an error.

  [pull/314]: https://github.com/apollographql/apollo-rs/pull/314

## Maintenance

- **split up db into several components - [lrlna], [pull/290]**

  We are splitting up the single `query_group` we had in our db into several
  `query_group`s that currently just build upon each other, and eventually could
  support more complex relationships between one another. The current structure:

  `Inputs` --> `DocumentParser` --> `Definitions` --> `Document`

  All of these `query_group`s make up the `RootDatabase`, i.e. `salsa::database`.

  This also allows external users to build out their own databases with
  compiler's query groups.


- **support wasm compiler target - [allancalix], [pull/287], [issue/288]**

  `apollo-compiler` can now compile to a Wasm target with `cargo check --target wasm32-unknown-unknown`.

  [pull/287]: https://github.com/apollographql/apollo-rs/pull/287
  [issue/288]: https://github.com/apollographql/apollo-rs/issues/288

# [0.2.0](https://crates.io/crates/apollo-compiler/0.2.0) - 2022-08-16

## Breaking

- **inline_fragment().type_condition() returns Option<&str> - [lrlna], [pull/282]**

  Instead of returning `Option<&String>`, we now return `Option<&str>`

  [pull/272]: https://github.com/apollographql/apollo-rs/pull/282

- **Value -> DefaultValue for default_value fields - [lrlna], [pull/276]**

  default_value getters in Input Value Definitions and Variable Definitions now
  return `DefaultValue` type. This is a type alias to Value, and makes it
  consistent with the GraphQL spec.

  [pull/276]: https://github.com/apollographql/apollo-rs/pull/276

## Fixes

- **add type information to inline fragments  - [lrlna], [pull/282], [issue/280]**

  Inline fragments were missing type correct type information. We now search for
  applicable type's fields if a type condition exists, otherwise infer
  information from the current type in scope ([as per spec](https://spec.graphql.org/October2021/#sel-GAFbfJABAB_F3kG ))
  .Inline fragments

  [pull/282]: https://github.com/apollographql/apollo-rs/pull/282
  [issue/280]: https://github.com/apollographql/apollo-rs/issues/280

- **fix cycle error in fragment spreads referencing fragments - [lrlna], [pull/283], [issue/281]**

  Because fragment definitions can have fragment spreads, we are running into a
  self-referential cycle when searching for a fragment definition to get its id.
  Instead, search for the fragment definition when getting a fragment in a
  fragment spread in the wrapper API.

  [pull/283]: https://github.com/apollographql/apollo-rs/pull/283
  [issue/281]: https://github.com/apollographql/apollo-rs/issues/281

## Features

- **pub use ApolloDiagnostic - [EverlastingBugstopper], [pull/268]**

  Exports ApolloDiagnostic to allow users to use it in other contexts.

  [pull/268]: https://github.com/apollographql/apollo-rs/pull/268

- **default_value getter in input_value_definition - [lrlna], [pull/273]**

  A getter for default values in input value definitions.

  [pull/273]: https://github.com/apollographql/apollo-rs/pull/273

- **feat(compiler): add db.find_union_by_name() - [lrlna], [pull/272]**

  Allows to query unions in the database.


- **adds inline_fragments getter to SelectionSet - [lrlna], [pull/282]**

  Convenience method to get all inline fragments in the current selection set.


# [0.1.0](https://crates.io/crates/apollo-compiler/0.1.0) - 2022-07-27

Introducing `apollo-compiler`!

A query-based compiler for the GraphQL language.

The compiler provides validation and context for GraphQL documents with a comprehensive API.

This is still a work in progress, for outstanding issues, checkout out the
[apollo-compiler label] in our issue tracker.

[apollo-compiler label]: https://github.com/apollographql/apollo-rs/labels/apollo-compiler
