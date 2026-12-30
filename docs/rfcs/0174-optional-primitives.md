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

## Clean builds

In a temporary workspace, copy the three library crates, their
workspace settings and the lockfile. Add an app called `dxsize`
with `dioxus/web` and only the `toggle` component. Use
[the basic demo](../../site/src/examples/toggle_basic.rs) with
`fn main() { dioxus::launch(|| rsx! { ToggleBasicDemo {} }); }`.
Resolve once offline and keep that lockfile. Alternate the styled
manifest as shown below, using a new target directory for each
`cargo build --locked --offline --release --target wasm32-unknown-unknown
--message-format=json-render-diagnostics` in the app directory.
Count `compiler-artifact` events and check that none are fresh.

| Manifest in run order | Cargo seconds | Artifacts | Wasm bytes | Wasm gzip 9 | JS gzip 9 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original | 33.356 | 157 | 471,408 | 201,087 | 12,763 |
| Optional | 29.051 | 156 | 471,407 | 201,083 | 12,763 |
| Optional | 28.257 | 156 | 471,407 | 201,083 | 12,763 |
| Original | 30.782 | 157 | 471,408 | 201,087 | 12,763 |

These runs used Rust 1.101.0 on Apple silicon, wasm-bindgen
0.2.129, Binaryen 134 and esbuild 0.25.9 with the [delivery
settings](0088-selective-delivery.md#release-experiment). Both
original builds produced a 745,734-byte primitives `rlib`. Both
optional builds skipped it. Other work shared the machine and two
samples per manifest cannot establish a repeatable speedup. Four
bytes of compressed Wasm have no practical impact on downloads.

## Feature checks

In the temporary workspace run `cargo check --offline --locked
-p dioxus-shadcn --no-default-features --features toggle
--message-format=json`. Repeat with `--target wasm32-unknown-unknown`.
For each component compare the presence of the
`dioxus_shadcn_primitives` artifact, including fresh entries, with
the module's imports. Check shared modules and re-exports in
`lib.rs` as well. Both versions of `cargo metadata` output have the
same 102 component names and empty defaults.

All 108 cases passed on each target. Of 102 individual features,
71 omitted primitives. Fifteen already selected a primitive
subfeature. The other 16 needed `dep:dioxus-shadcn-primitives`.
The empty selection and all 71 independent components together
also skipped primitives. The 31 consumers together, `toggle,toggle-group`,
`button,dialog,calendar,tree` and `--all-features` each kept it.
Cargo 1.88 also resolved Toggle without primitives and Toggle
Group and Dialog with them.

Adopt the optional dependency. The old manifest produced an unused
dependency warning for Toggle on both targets. The candidate removes
that build input while keeping the component choices unchanged.
An app can still pull in primitives through another dependency.

## Regression coverage

[The feature check](../../scripts/feature-check.sh) asks Cargo for
one combined normal dependency graph. Enabling any consumer in
the independent group brings primitives into that graph and
fails the check. The original manifest failed. Adding only
`dep:dioxus-shadcn-primitives` to `toggle` in a temporary copy
also failed on both targets. The two lists now drive both the
individual and combined builds. The registry test rejects a
missing, unexpected or duplicate component.

Rust 1.88 checked the four published crates with all features
and the styled crate with Toggle, Toggle Group, Dialog and
Calendar individually. Clippy passed for each toggle feature
on both targets with warnings denied. After offline packaging
of the three libraries the normalized styled manifest still had
102 component features. Six consumers compiled against the
unpacked sources with the expected graph.

| No primitives | Primitives enabled |
| --- | --- |
| `button` | `button,dialog` |
| `toggle` | `toggle-group` |
| `tree,rating,toggle` | `date-picker` |

`npm run verify:delivery` measured 57 extra compressed code bytes
with all features enabled and only Button rendered. Rendering
Swap alongside Button added 2,643 bytes. The repeated links agreed.
`npm run verify:scoped-css` matched computed styles in all five
cases. Button CSS measured 18,708 bytes for the broad scan and
5,129 for the scoped scan at gzip level 9. This saving comes
from the existing Tailwind scan option.

All 182 site examples compiled in isolated crate mode, including
68 Wasm checks. Seven focused source copies also passed on both
targets. The standalone and grouped Toggle examples exercise
opposite sides of the dependency boundary. Both passed the English
and Chinese clipboard checks and ran under strict CSP in both
installation modes. `npm run verify:release` passed, including
775 workspace tests, generated fixtures, hydration, 62 CSP
fixtures and the three library API comparisons against `v0.11.0`.
The feature script passed on the host and on Wasm.
