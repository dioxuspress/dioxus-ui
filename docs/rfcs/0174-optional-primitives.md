# RFC 0174: Optional primitives

- Baseline `0084ab79`, Dioxus 0.7.10
- Work in [M319](../../TODOs.md#m319-optional-primitives)

## Evidence

`cargo tree -p dioxus-shadcn --no-default-features --features toggle
-e normal --depth 1` shows `dioxus-shadcn-primitives`. Toggle uses
none of it. [Toggle Group and Radio Group](0173-forced-colors-choice-controls.md#dependency-check)
both fail to compile if we only mark the dependency optional.
[Tree](0117-tree.md#tree-build-cost) showed no clear download saving.

## Decision for this version

First test a temporary manifest. Keep the current feature names,
empty defaults and existing primitive subfeatures. Use Cargo's
`dep:` syntax for components that import primitives without
selecting a subfeature. Include re-exports and shared modules.
Users should still select only the components they need.

Adopt the change if it removes a compiled crate from independent
consumers, keeps it for all actual users and passes the checks
below. Count the build inputs separately from elapsed time and
download bytes. Keep the public primitives crate intact. Its
unconditional exports are available to direct users today.
Splitting those exports needs a separate compatibility review.

## Acceptance

1. Build the same `toggle_basic` Web app offline with empty target
   directories and the same lockfile and release settings. Measure
   the Cargo build and the optimized Wasm and JS separately with
   the tools in `scripts/delivery-verify.mjs`.
2. Compare `cargo metadata --no-deps --format-version 1` feature
   names. Check each feature alone, no features and all features
   on the host and `wasm32-unknown-unknown`. Check a combination
   that needs primitives and one that does not.
3. Fail a regression check on the old graph first. Verify the
   selected manifest with the workspace gates, the minimum Rust
   version, packaged metadata and both installation modes.
   Keep published 0.11.0 and copied sources unchanged.
