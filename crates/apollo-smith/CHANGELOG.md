
# Changelog

All notable changes to `apollo-smith` will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- # [x.x.x] (unreleased) - 2023-mm-dd

> Important: X breaking changes below, indicated by **BREAKING**

## BREAKING

## Features

## Fixes

## Maintenance

## Documentation -->
# [0.17.0-beta.4](https://crates.io/crates/apollo-smith/0.17.0-beta.4) - 2026-12-14

## Fixes

- **Do not generate input object default values that form a cycle - [tninesling], [pull/1191]**

  Input object extensions no longer give a default value to fields whose type
  is an input object, so generated schemas keep passing validation.

[tninesling]: https://github.com/tninesling
[pull/1191]: https://github.com/apollographql/apollo-rs/pull/1191

# [0.17.0-beta.3](https://crates.io/crates/apollo-smith/0.17.0-beta.3) - 2026-12-09

## BREAKING

- **Generate apollo-compiler ASTs directly - [tninesling], [pull/1157]**

  `DocumentBuilder::build` and `with_document` now use `apollo_compiler::ast`
  documents. Type generators that may return extensions return
  `ast::Definition`. The smith syntax types and CST conversions are removed, so
  serialize compiler nodes with `to_string()`. Use `ArbitraryDocument` for
  `arbitrary` input and read its compiler document through `.0`.

## Features

- **Generate repeated repeatable directives - [tninesling], [pull/1157]**

  Repeatable directives can now be applied more than once. Definitions are kept
  in generation order, and seeded definitions keep their source locations and
  order.

## Fixes

- **Always generate a query root - [tninesling], [pull/1157]**

  A document that only defined conventional `Mutation` or `Subscription` object
  types could be generated without a query root.

[pull/1157]: https://github.com/apollographql/apollo-rs/pull/1157
[tninesling]: https://github.com/tninesling

# [0.17.0-beta.2](https://crates.io/crates/apollo-smith/0.17.0-beta.2) - 2026-10-21

## BREAKING

- **Let the input choose the order of generated definitions - [tninesling], [pull/1145]**

  `build()` generated each kind of definition in a fixed order, so the
  first kinds used most of the input and operations were usually empty.
  The input now chooses which kind comes next until it runs out.

  The `max_*` builder methods are removed, and input length sets the size
  of the document instead. To bound it, truncate the input or set
  libFuzzer's `-max_len`. A document is only guaranteed a query root
  object, a schema definition, and an operation, so small inputs may leave
  out other kinds.

- **Remove untyped value and argument generation - [tninesling], [pull/1141]**

  `DocumentBuilder::input_value`, `argument`, and `arguments` generated
  values that weren't valid for any type or definition: lists mixed
  element types, and variables weren't defined anywhere. They're removed,
  along with the `Constness` they took. Use `input_value_for_type`,
  `argument_with_def`, and `arguments_with_def` instead.

## Fixes

- **Generate fewer fields and descriptions - [tninesling], [pull/1146]**

  Objects and interfaces had 2 to 50 fields, and half of all definitions
  had a description, so each object or interface used about 3KB of input.
  Most types now have a few fields and one in eight definitions has a
  description, bringing objects and interfaces to about 550 bytes.

- **Keep directives applied to types valid - [tninesling], [pull/1144]**

  Type extensions no longer repeat a non-repeatable directive the type
  already has, and directives are no longer applied where they would end
  up referencing themselves, such as `directive @d(arg: S)` with
  `extend scalar S @d`.

- **Limit the size of generated String and list values - [tninesling], [pull/1143]**

  String values are now at most 32 characters and list values at most 3
  elements. A single `[String]` default value used to average about 6KB of
  input.

- **Keep generated selections mergeable - [tninesling], [pull/1128]**

  Selections were generated without checking the field selection merging
  rules, so with an interface field from a schema passed to
  `with_document`, an operation could select it with different arguments
  than a spread fragment on an implementer. The generator now records what
  each operation and fragment selects under each response name, picks only
  fields that can merge, and only spreads fragments whose selections can
  merge. Fields that can't merge fall back to `__typename`.

- **Generate valid input object values - [tninesling], [pull/1135]**

  Values of input object type, such as argument default values, only used
  the base definition's fields and ignored `@oneOf`. They now include fields
  from extensions and give `@oneOf` input objects exactly one field.
  Extensions no longer declare `@oneOf`, and only add nullable fields so
  values generated before the extension stay valid.

- **Generate interfaces and objects with their inherited fields - [tninesling], [pull/1138]**

  Interfaces and objects only received the fields of the interfaces they
  implement in a pass at the end of `build()`, so definitions generated
  from a builder made with `with_document` could miss them. Extending an
  interface could also add fields or interfaces its existing implementers
  lacked, and object extensions could repeat an interface the object
  already implemented. Definitions now copy inherited fields when they're
  generated, only interfaces nothing implements yet are extended, and
  object extensions skip interfaces already implemented.

- **Limit how deeply selections nest - [tninesling], [pull/1139]**

  Selection sets could nest as deeply as the input allowed, which on
  recursive schemas overflowed the stack, or nested deeper than
  apollo-compiler checks field merging for. Selection sets now stop at the
  deepest nesting apollo-compiler validates, 129 selection sets, and
  fragments are only spread where they still fit.

## Features

- **Implement `Arbitrary` for `Document` - [tninesling], [pull/1147]**

  `Document::arbitrary` builds a document from the rest of the input, the
  same as `DocumentBuilder::new(u).build()`, so fuzz targets can take a
  `Document` directly.

- **Generate fragments on interfaces and unions - [tninesling], [pull/1140]**

  Fragment definitions were only generated on object types. Their type
  condition can now also be an interface or a union, such as
  `fragment F on SearchResult { __typename ... on User { id } }`.

- **Generate recursive output field types - [tninesling], [pull/1139]**

  Fields of objects and interfaces can now have the type being defined,
  such as `type User { friends: [User] }`, rather than only types defined
  before it.

- **Generate `@skip` and `@include` in operations - [tninesling], [pull/1136]**

  Fields, fragment spreads, and inline fragments in operations now
  sometimes get `@skip`, `@include`, or both. The condition usually passes a
  `Boolean!` variable, so planners see conditions they can't resolve up
  front, and fragment definitions use literal conditions since they're
  shared between operations. The root field of a subscription is never
  conditional.

- **Generate field aliases - [tninesling], [pull/1132]**

  Alias generation was disabled because aliases could put different fields
  under the same response name. Fields are aliased again, often to a
  response name already selected alongside them, and an alias is only kept
  when the selection still follows the field selection merging rules.

- **Generate operation variables - [tninesling], [pull/1131]**

  Operations never defined variables. Field arguments in an operation now
  sometimes pass a variable instead of a literal. A variable is defined the
  first time it's used, with the argument's type and an optional default
  value, and later arguments reuse it where its type is allowed. Fragments
  are shared between operations, so their arguments stay literal.

- **Generate union field types - [tninesling], [pull/1130]**

  Fields can now be typed as any existing union, and selecting into a union
  field, including from a schema passed to `with_document`, no longer
  panics. Selections on a union are `__typename`, fragment spreads, and
  inline fragments narrowed to its members, including members added by
  `extend union`.

- **Generate interface and custom scalar field types - [tninesling], [pull/1129]**

  Output fields could only be typed as objects, enums, and built-in
  scalars. They can now also be typed as any existing interface or custom
  scalar, and selecting into a custom scalar field, including from a
  schema passed to `with_document`, no longer panics.

- **Generate empty selection sets - [tninesling], [pull/1118]**

  The September 2026 specification allows empty selection sets
  ([graphql-spec#1227]). Generated selection sets now have zero to five
  selections, covering operations, fragments, inline fragments, and fields of
  composite type. Subscription operations still get exactly one root field.

## Maintenance

- **Adapt to optional field subselections - [tninesling], [pull/1116]**

  Follows apollo-compiler's change of `Field.selection_set` to an `Option`.
  The response builder returns `{}` for a field with an empty subselection.

- **Adapt to directives on directive definitions - [TylerBloom], [pull/1111]**

  Follows apollo-compiler's new `ast::DirectiveDefinition::directives` field.
  Generated directive definitions leave it empty: apollo-smith does not yet
  generate directives on directive definitions, nor directive extensions, and
  skips `extend directive` when converting a parsed document.

[pull/1111]: https://github.com/apollographql/apollo-rs/pull/1111
[pull/1116]: https://github.com/apollographql/apollo-rs/pull/1116
[pull/1118]: https://github.com/apollographql/apollo-rs/pull/1118
[pull/1128]: https://github.com/apollographql/apollo-rs/pull/1128
[pull/1129]: https://github.com/apollographql/apollo-rs/pull/1129
[pull/1130]: https://github.com/apollographql/apollo-rs/pull/1130
[pull/1131]: https://github.com/apollographql/apollo-rs/pull/1131
[pull/1132]: https://github.com/apollographql/apollo-rs/pull/1132
[pull/1135]: https://github.com/apollographql/apollo-rs/pull/1135
[pull/1136]: https://github.com/apollographql/apollo-rs/pull/1136
[pull/1138]: https://github.com/apollographql/apollo-rs/pull/1138
[pull/1139]: https://github.com/apollographql/apollo-rs/pull/1139
[pull/1140]: https://github.com/apollographql/apollo-rs/pull/1140
[pull/1141]: https://github.com/apollographql/apollo-rs/pull/1141
[pull/1143]: https://github.com/apollographql/apollo-rs/pull/1143
[pull/1144]: https://github.com/apollographql/apollo-rs/pull/1144
[pull/1145]: https://github.com/apollographql/apollo-rs/pull/1145
[pull/1146]: https://github.com/apollographql/apollo-rs/pull/1146
[pull/1147]: https://github.com/apollographql/apollo-rs/pull/1147
[graphql-spec#1227]: https://github.com/graphql/graphql-spec/pull/1227
[TylerBloom]: https://github.com/TylerBloom
[tninesling]: https://github.com/tninesling

# [0.17.0-beta.1](https://crates.io/crates/apollo-smith/0.17.0-beta.1) - 2026-08-28

## BREAKING

- **Update `Component<T>` to `Node<T>` following apollo-compiler changes - [tninesling], [pull/1091]**

  Adapts to the compiler's removal of `ComponentName` in favor of `Node<Name>`.

## Features

- **Support partial response data in ResponseBuilder - [tninesling], [pull/1081]**

  `ResponseBuilder::with_partial_data` accepts a response-shaped fragment that
  the generated response must include verbatim. The builder walks the partial
  data alongside the operation's selection set: leaf positions echo the partial
  data exactly (never nulled by `with_null_ratio`), object positions recurse
  with covered sub-fields echoed and uncovered sub-fields generated as usual,
  and a `__typename` entry pins the concrete type at abstract positions.

## Maintenance

- **Bump `apollo-compiler` dependency to `2.0.0-beta.1` - [tninesling]**

[pull/1081]: https://github.com/apollographql/apollo-rs/pull/1081
[pull/1091]: https://github.com/apollographql/apollo-rs/pull/1091
[tninesling]: https://github.com/tninesling

# [0.17.0-beta.0](https://crates.io/crates/apollo-smith/0.17.0-beta.0) - 2026-08-21

## Features

- **Support descriptions on executable definitions - [goto-bus-stop], [pull/974]**

  `OperationDef`, `FragmentDef`, and `VariableDef` now carry an optional
  description, matching the latest GraphQL spec draft ([graphql-spec#1170]).
  Descriptions are preserved when converting from parsed documents.

- **Generate `@oneOf` input objects during structure-aware fuzzing - [abernix], [pull/1030]**

  `DocumentBuilder::input_object_type_definition` now has a ~1-in-5 chance
  of applying `@oneOf` to a generated input type.  When it does, every field
  is forced nullable and stripped of default values, so the generated document
  always satisfies the spec invariants.  A new `Ty::as_nullable` helper strips
  the outermost `NonNull` wrapper from an arbitrary type.

## Fixes

- **Choose different types for schema roots - [tninesling], [pull/1072]**

  The document builder now ensures query, mutation, and subscription root
  operation types are distinct, matching the spec requirement.

- **Generate correctly shaped default values based on type being filled - [tninesling], [pull/1075]**

  Default value generation now produces values that match the declared type
  of the field or argument being filled.

[graphql-spec#1170]: https://github.com/graphql/graphql-spec/pull/1170
[abernix]: https://github.com/abernix
[goto-bus-stop]: https://github.com/goto-bus-stop
[tninesling]: https://github.com/tninesling
[pull/974]: https://github.com/apollographql/apollo-rs/pull/974
[pull/1030]: https://github.com/apollographql/apollo-rs/pull/1030
[pull/1072]: https://github.com/apollographql/apollo-rs/pull/1072
[pull/1075]: https://github.com/apollographql/apollo-rs/pull/1075

# [0.16.0](https://crates.io/crates/apollo-smith/0.16.0) - 2026-07-21

Important: 6 breaking changes below, indicated by **BREAKING**

## BREAKING

- **Make response generation configurable - [SharkBaitDLS], [tninesling], [pull/1033]**

  `ResponseBuilder` now supports `with_min_list_size`, `with_max_list_size`, and
  `with_null_ratio` to control the shape of generated responses, plus `with_generator`
  to register a custom `Generator` for any scalar, object, interface, or union
  type by name. It can also be driven by either `arbitrary::Unstructured` or a
  standard `rand::Rng` (via the new `RandProvider` wrapper), so the same builder
  works for both fuzz testing and general-purpose mock data. The primary breaking
  change is that `ResponseBuilder` is now generic over its randomness source,
  and its error type changed to `ResponseError`.

- **Improve byte efficiency for type and field name generation - [tninesling], [pull/1040]**

  This change makes document generation more efficient by using `Unstructured::choose`
  when building type names from characters, instead of generating a random
  `usize` and indexing into the character set. This mitigates cases where the
  generator would consume all bytes in the sequence before finishing the
  document, resulting in only one instance of each type. There is no breaking
  change to the API, but it does change the name selections chosen for types and
  therefore changes the generated documents.

- **Pass the correct directive location to input_values_def - [tninesling], [pull/1053]**

  This change adds a new directive location parameter to `DocumentBuilder::input_values_def`.
  This specifying whether it is generating an input value definition for an
  argument or an input object field. This is necessary to ensure that the
  correct directives are applied to the generated input value definition.

- **Make upper bounds for type counts configurable - [tninesling], [pull/1054]**

  Previously, the document generator would create up to 50 instances of each type kind. Now,
  you can specify the upper bound for how many of each type are generated.

  ```rust
  let builder = DocumentBuilder::new().max_scalar_types(75);
  ```

  The breaking change is that the constructor now infallibly returns a builder
  instead of a partial document, which allows chaining these type count bounds
  before document generation. In order to provide a more standardized API, the
  previous API's `.finish()` method is replaced with the more usual `.build()`.

  **Before**

  ```rust
  let mut u = Unstructured::new(fuzzer_input);
  let gql_doc = DocumentBuilder::new(&mut u)?;
  let doc = gql_doc.finish();
  ```

  **After**

  ```rust
  let mut u = Unstructured::new(fuzzer_input);
  let builder = DocumentBuilder::new(&mut u);
  let doc = builder.build()?;
  ```

- **Prevent extensions from duplicating existing values - [tninesling], [pull/1057]**

  Adds a new `exclude` parameter to `DocumentBuilder::enum_values_definition` and
  `DocumentBuilder::input_values_def`, plus the argument of the same name in
  `DocumentBuilder::fields_definition` is now an `IndexSet` instead of `&[&Name]`
  to match the other two.

  When generating the initial definition for any of these, an empty `IndexSet`
  should be passed. They are used internally when generating extensions to
  to existing types, ensuring that an extension does not duplicate some
  already-chosen field or value from the base definition.

- **Prevent non-null self-references in input objects - [tninesling], [pull/1062]**

  The `DocumentBuilder::input_values_def` function now takes a `self_name: Option<&Name>`
  parameter so inner value definitions do not choose a non-null value of the type
  being generated, which would otherwise cause an impossible cycle.

## Fixes

- **Ensure type names are unique across all type kinds - [tninesling], [pull/1045], [pull/1058], and [pull/1063]**
- **Choose input definition types from valid input types - [tninesling], [pull/1046]**
- **Ensure scalar and union extensions correctly extend original types - [tninesling], [pull/1047]**
- **Ensure generated documents do not have unused fragment definitions - [tninesling], [pull/1048]**
- **Allow directive applications when only one directive is defined - [duckki], [pull/1049]**
- **Generate valid interface inheritance - [tninesling], [pull/1050]**
- **Produce schemas with valid root operation types - [tninesling], [pull/1051]**
- **Restrict union members to object types - [tninesling], [pull/1052]**
- **Disable alias generation to avoid field selection merging conflicts - [tninesling], [pull/1059]**
- **Fix fragment spread and argument selection merging - [tninesling], [pull/1060]**

## Maintenance

- **update dependency rust to v2 - [pull/1055]**
- **update dependency gh to v3 - [pull/1056]**
- **update rust crate anyhow to 1.0.103 - [pull/1064]**

[duckki]: https://github.com/duckki
[tninesling]: https://github.com/tninesling
[SharkBaitDLS]: https://github.com/SharkBaitDLS
[pull/1064]: https://github.com/apollographql/apollo-rs/pull/1064
[pull/1063]: https://github.com/apollographql/apollo-rs/pull/1063
[pull/1062]: https://github.com/apollographql/apollo-rs/pull/1062
[pull/1060]: https://github.com/apollographql/apollo-rs/pull/1060
[pull/1059]: https://github.com/apollographql/apollo-rs/pull/1059
[pull/1058]: https://github.com/apollographql/apollo-rs/pull/1058
[pull/1057]: https://github.com/apollographql/apollo-rs/pull/1057
[pull/1056]: https://github.com/apollographql/apollo-rs/pull/1056
[pull/1055]: https://github.com/apollographql/apollo-rs/pull/1055
[pull/1054]: https://github.com/apollographql/apollo-rs/pull/1054
[pull/1053]: https://github.com/apollographql/apollo-rs/pull/1053
[pull/1052]: https://github.com/apollographql/apollo-rs/pull/1052
[pull/1051]: https://github.com/apollographql/apollo-rs/pull/1051
[pull/1050]: https://github.com/apollographql/apollo-rs/pull/1050
[pull/1049]: https://github.com/apollographql/apollo-rs/pull/1049
[pull/1048]: https://github.com/apollographql/apollo-rs/pull/1048
[pull/1047]: https://github.com/apollographql/apollo-rs/pull/1047
[pull/1046]: https://github.com/apollographql/apollo-rs/pull/1046
[pull/1045]: https://github.com/apollographql/apollo-rs/pull/1045
[pull/1040]: https://github.com/apollographql/apollo-rs/pull/1040
[pull/1033]: https://github.com/apollographql/apollo-rs/pull/1033

# [0.15.2](https://crates.io/crates/apollo-smith/0.15.2) - 2025-11-10

## Fixes
- **Return arbitrary::Error::IncorrectFormat for unsupported floats- [tninesling], [pull/1005]**
  When generating floats for GraphQL documents, we were naively unwrapping the
  conversion from `f64` to `serde_json::Number`. This would panic when
  `arbitrary` returned `f64::INFINITY` of `f64::NAN` because the `Number`
  conversion only works when its input is finite. In this case, the underlying
  bytes used to generate the value are considered to be in an invalid format.
  So, we return `arbitrary::Error::IncorrectFormat` to tell fuzzers to use a
  different seed in the future.

[tninesling]: https://github.com/tninesling
[pull/1005]: https://github.com/apollographql/apollo-rs/pull/1005

## Maintenance
- **Apply new clippy rules from Rust 1.90 - [goto-bus-stop], [pull/1001]**

[goto-bus-stop]: https://github.com/goto-bus-stop
[pull/1001]: https://github.com/apollographql/apollo-rs/pull/1001

- **bump minimum arbitrary version - [goto-bus-stop], [pull/1007]**

[goto-bus-stop]: https://github.com/goto-bus-stop
[pull/1007]: https://github.com/apollographql/apollo-rs/pull/1007

# [0.15.1](https://crates.io/crates/apollo-smith/0.15.1) - 2025-08-08

- **Implement builder for arbitrary responses - [tninesling], [pull/981]**

[tninesling]: https://github.com/tninesling
[pull/981]: https://github.com/apollographql/apollo-rs/pull/981


# [0.15.0](https://crates.io/crates/apollo-smith/0.14.0) - 2025-01-16

- **Update apollo-compiler dependency to stable `^1.25.0`**

# [0.14.0](https://crates.io/crates/apollo-smith/0.14.0) - 2024-09-24

- **Update apollo-compiler dependency to `=1.0.0-beta.24`**

# [0.13.0](https://crates.io/crates/apollo-smith/0.13.0) - 2024-09-17

- **Update apollo-compiler dependency to `=1.0.0-beta.23`**

# [0.12.0](https://crates.io/crates/apollo-smith/0.12.0) - 2024-09-09

- **Update apollo-compiler dependency to `=1.0.0-beta.22`**

# [0.11.0](https://crates.io/crates/apollo-smith/0.11.0) - 2024-09-03

- **Update apollo-compiler dependency to `=1.0.0-beta.21`**

# [0.10.0](https://crates.io/crates/apollo-smith/0.10.0) - 2024-07-31

- **Update apollo-parser dependency to `0.8.0`**
- **Update apollo-compiler dependency to `=1.0.0-beta.20`**

# [0.9.0](https://crates.io/crates/apollo-smith/0.9.0) - 2024-07-19

- **Update apollo-compiler dependency to `=1.0.0-beta.19`**

# [0.8.0](https://crates.io/crates/apollo-smith/0.8.0) - 2024-06-27

- **Update apollo-compiler dependency to `=1.0.0-beta.18`**

# [0.7.0](https://crates.io/crates/apollo-smith/0.7.0) - 2024-06-20

## Features

- **Improve field variability in Selection Set generation - [geal], [pull/866].**
  This changes the field generation algorithm in apollo-smith to allow more
  variety, because the previous implementation was the previous implementation
  was too biased towards the first field specified in a type. This also adds an
  example to generate a random query from a schema.

[geal]: https://github.com/geal
[pull/866]: https://github.com/apollographql/apollo-rs/pull/866


# [0.6.0-beta.1](https://crates.io/crates/apollo-smith/0.6.0-beta.1) - 2023-11-30

## BREAKING

- **Remove the `parser-impl` feature flag - [SimonSapin], [pull/754].**
  This functionality is now always enabled.
- **Use apollo-compiler instead of apollo-encoder for serialization - [SimonSapin], [pull/754].**
  The exact string output may change.

## Fixes

- **Make serialization ordering deterministic - [SimonSapin], [pull/754].**
  Internally use `IndexMap` and `IndexSet` instead of `IndexMap` and `IndexSet`

[SimonSapin]: https://github.com/SimonSapin
[pull/754]: https://github.com/apollographql/apollo-rs/pull/754

# [0.5.0](https://crates.io/crates/apollo-smith/0.5.0) - 2023-10-19

## BREAKING
- **apollo-parser@0.7.0 - [SimonSapin], [pull/694]**

  This updates the version of `apollo-parser` required by the `TryFrom`
  implementations in this crate.

- **removes `tryfrom` from apollo-compiler - [SimonSapin]**

  `apollo-compiler@1.0.0` can be directly serialised to sdl without requiring
  apollo-encoder. the `tryfrom` implementation is therefore no longer necessary.

[SimonSapin]: https://github.com/SimonSapin
[pull/694]: https://github.com/apollographql/apollo-rs/pull/694

# [0.4.0](https://crates.io/crates/apollo-smith/0.4.0) - 2023-08-21

## BREAKING
- **apollo-parser@0.6.0 - [goto-bus-stop], [pull/621]**

  This updates the version of `apollo-parser` required by the `TryFrom`
  implementations in this crate.

- **apollo-encoder@0.7.0 - [goto-bus-stop], [pull/623]**

  This updates the version of `apollo-encoder` required by the `From`
  implementations in this crate.

[goto-bus-stop]: https://github.com/goto-bus-stop
[pull/621]: https://github.com/apollographql/apollo-rs/pull/621
[pull/623]: https://github.com/apollographql/apollo-rs/pull/623

# [0.3.2](https://crates.io/crates/apollo-smith/0.3.2) - 2023-01-18
## Features
- Derive `Clone` on `apollo-smith` types, [SimonSapin] in [429]
- Add `DocumentBuilder::input_exhausted`, [SimonSapin] in [430]
## Fixes
- TryFrom for enums to use std::Result, continuation of [390], [bnjjj] in [428]
- Break infinite loop in input string generation, [SimonSapin] in [427]

[SimonSapin]: https://github.com/SimonSapin
[bnjjj]: https://github.com/bnjjj
[427]: https://github.com/apollographql/apollo-rs/pull/427
[428]: https://github.com/apollographql/apollo-rs/pull/428
[429]: https://github.com/apollographql/apollo-rs/pull/429
[430]: https://github.com/apollographql/apollo-rs/pull/430

# [0.3.1](https://crates.io/crates/apollo-smith/0.3.1) - 2022-11-29
This is a re-publish of 0.3.0 with fixed dependency versions.

# [0.3.0](https://crates.io/crates/apollo-smith/0.3.0) - 2022-11-29 (YANKED)

## BREAKING
- **make conversions from apollo-parser types fallible - [goto-bus-stop], [pull/371]**

  The `parser-impl` feature flag contains conversion code from apollo-parser AST node types
  to apollo-smith types. With this change, those conversions now use the `TryFrom` trait
  instead of the `From` trait, and return errors instead of panicking.

  You now have to use the `try_from()` and `try_into()` methods instead of `from()` and
  `into()`.

  [goto-bus-stop]: https://github.com/goto-bus-stop
  [pull/371]: https://github.com/apollographql/apollo-rs/pull/371

# [0.2.0](https://crates.io/crates/apollo-smith/0.2.0) - 2022-11-08

## BREAKING

- **update apollo-parser@0.3.x - [lrlna], [pull/340], [pull/348]**

  This change was first released in the apollo-smith@0.1.4 patch release.
  It should have been a breaking change, as the update to the new version
  requires users to also update apollo-parser to 0.3.0 at the same time.

  This version is identical to 0.1.5 except for the version number.
  apollo-smith versions 0.1.4 and 0.1.5 have been yanked.

  [lrlna]: https://github.com/lrlna
  [pull/340]: https://github.com/apollographql/apollo-rs/pull/340
  [pull/348]: https://github.com/apollographql/apollo-rs/pull/348

# [0.1.5](https://crates.io/crates/apollo-smith/0.1.5) - 2022-11-04 (YANKED)

## Maintenance
- **update apollo-parser@0.3.1 - [lrlna], [pull/348]**

  [lrlna]: https://github.com/lrlna
  [pull/348]: https://github.com/apollographql/apollo-rs/pull/348

- **update apollo-encoder@0.3.4 - [lrlna], [pull/349]**

  [lrlna]: https://github.com/lrlna
  [pull/349]: https://github.com/apollographql/apollo-rs/pull/349

# [0.1.4](https://crates.io/crates/apollo-smith/0.1.4) - 2022-11-04 (YANKED)

## Maintenance
- **update apollo-parser@0.3.0 - [lrlna], [pull/340]**

  [lrlna]: https://github.com/lrlna
  [pull/340]: https://github.com/apollographql/apollo-rs/pull/340

# [0.1.3](https://crates.io/crates/apollo-smith/0.1.3) - 2022-05-12

## Fixes
- **add interface definition to internal stack - [bnjjj], [pull/213]**

  Added support of interface definition in the stack to fill an operation with
  correct fields.

  [bnjjj]: https://github.com/bnjjj
  [pull/213]: https://github.com/apollographql/apollo-rs/pull/213

# [0.1.2](https://crates.io/crates/apollo-smith/0.1.2) - 2022-04-28

## Maintenance
- **Update apollo-encoder to 0.3.0 - [lrlna], [pull/207] [pull/208]**
  `apollo-encoder`'s 0.3.0 changes `desciption` and `default-value` setters to
  accept String as a parameter. This changes the internals of apollo-smith
  accordingly.

  [lrlna]: https://github.com/lrlna
  [pull/207]: https://github.com/apollographql/apollo-rs/pull/207
  [pull/208]: https://github.com/apollographql/apollo-rs/pull/208

# [0.1.1](https://crates.io/crates/apollo-smith/0.1.1) - 2022-04-01
## Features
- **Add `parser-impl` feature flag - [bnjjj], [pull/197]**
  `parser-impl` feature in `apollo-smith` is used to convert
  `apollo-parser` types to `apollo-smith` types. This is useful when you require
  the test-case generator to generate documents based on a given schema.

  ```toml
  ## Cargo.toml

  [dependencies]
  apollo-smith = { version = "0.1.1", features = ["parser-impl"] }
  ```

  ```rust
  use std::fs;

  use apollo_parser::Parser;
  use apollo_smith::{Document, DocumentBuilder};

  use libfuzzer_sys::arbitrary::{Result, Unstructured};

  /// This generate an arbitrary valid GraphQL operation
  pub fn generate_valid_operation(input: &[u8]) {

      let parser = Parser::new(&fs::read_to_string("supergraph.graphql").expect("cannot read file"));

      let tree = parser.parse();
      if !tree.errors().is_empty() {
          panic!("cannot parse the graphql file");
      }

      let mut u = Unstructured::new(input);

      // Convert `apollo_parser::Document` into `apollo_smith::Document`.
      let apollo_smith_doc = Document::from(tree.document());

      // Create a `DocumentBuilder` given an existing document to match a schema.
      let mut gql_doc = DocumentBuilder::with_document(&mut u, apollo_smith_doc)?;
      let operation_def = gql_doc.operation_definition()?.unwrap();

      Ok(operation_def.into())
  }
  ```

  [bnjjj]: https://github.com/bnjjj
  [pull/197]: https://github.com/apollographql/apollo-rs/pull/197

- **Introduces semantic validations to the test-case generation - [bnjjj], [pull/197]**

  Semantic validations currently include:
    - Directives used in the document must already be defined
    - Directives must be unique in a given Directive Location
    - Default values must be of correct type
    - Input values must be of correct type
    - All type extensions are applied to an existing type
    - Field arguments in fragments and operation definitions must be defined on
      original type and must be of correct type

  [bnjjj]: https://github.com/bnjjj
  [pull/197]: https://github.com/apollographql/apollo-rs/pull/197

# [0.1.0](https://crates.io/crates/apollo-smith/0.1.0) - 2021-02-18

Introducing `apollo-smith`!

The goal of `apollo-smith` is to generate valid GraphQL documents by sampling
from all available possibilities of [GraphQL grammar].

We've written `apollo-smith` to use in fuzzing, but you may wish to use it for
anything that requires GraphQL document generation.

`apollo-smith` is inspired by bytecodealliance's [`wasm-smith`] crate, and the
[article written by Nick Fitzgerald] on writing test case generators in Rust.

This is still a work in progress, for outstanding issues, checkout out the
[apollo-smith label] in our issue tracker.

[GraphQL grammar]: https://spec.graphql.org/October2021/#sec-Appendix-Grammar-Summary
[`wasm-smith`]: https://github.com/bytecodealliance/wasm-tools/tree/main/crates/wasm-smith
[article written by Nick Fitzgerald]: https://fitzgeraldnick.com/2020/08/24/writing-a-test-case-generator.html#what-is-a-test-case-generator
[apollo-smith label]: https://github.com/apollographql/apollo-rs/labels/apollo-smith
