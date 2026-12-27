# RFC 0087: Installable Examples in Both Modes

- Status: Implemented in M229 and verified in M235
- Created: 2026-12-26
- Baseline: `v0.10.1`, Dioxus 0.7.10
- Work: [M229](../../TODOs.md#m229-installable-examples) and [M235](../../TODOs.md#m235-end-to-end-verification)

## User outcome

A developer opens the [Dialog page](https://ui.dioxuspress.dev/components/dialog/),
chooses the rename form, and pastes the displayed setup and Rust into a clean
Dioxus 0.7 app. The trigger opens a labeled dialog, the field is editable,
Save updates the name and focus returns. The developer who only wants a
Dialog still installs just `dialog`. This is the adoption goal inspired by
[shadcn/ui](https://ui.shadcn.com/docs).

## Implementation

The [catalog builder](../../scripts/docs-catalog-builder.mjs) reads the
public re-exports and follows the CLI dependencies. The generated table
contains only local imports and a flag for the script helper. Each demo
keeps one flat component import. New import forms need a matching resolver
and an isolated build. A shared site signal keeps the mode through route
and language changes until reload.

The [install checks](../quality-gates.md#isolated-site-examples) exercise
the CLI and the crate from this checkout. They compile all examples on the
host and browser-dependent examples on WASM. The Web checks use the
clipboard to assemble complete apps for the Dialog form and DataTable
users. The site derives its requirement from Cargo's package version.
The docs check derives the same major and minor from the workspace and
compares each Markdown install line.

For the same `dialog_form` clipboard demo, the local Tailwind v4 run
produced 115,962 bytes of `assets/app.css` in crate mode and 22,236 bytes
in copy mode. Both used the CLI input and scanned the app root. These
are unminified, uncompressed files from the Web acceptance check. The
separate [release experiment](0088-selective-delivery.md#release-experiment)
measures compressed assets with different scan settings.

## Baseline evidence

At `v0.10.1` the [example macro](../../site/src/examples/mod.rs) rendered the
same Rust file it displayed. The [component page](../../site/src/pages.rs)
showed one feature per page. The site builds with the union of the examples' features,
so that build cannot check the instructions a reader follows.

In separate host builds, 99 of 182 examples failed with E0432 on the page
feature alone. This affected 60 of 102 pages, including the first example
on 47 and every example on 44. All 182 compiled with the extra features in
the [0.10.1 measurement](../archive/example-features-0.10.1.md). Separately,
all 102 individual component copies and 11 block copies compiled with module
wiring and script dependencies supplied. That second test never compiled a
pasted site example against the local modules.

During M228.1 the Web fixture from `dxui add text-rotate` also failed to
compile under Rust edition 2021. The shared `class_merge.rs` uses let chains
at the replacement, logging, fraction and hint checks. The generated smoke
fixture uses edition 2024. For M229.3, check the edition of the destination
project and reconcile the [earlier 2021 compatibility goal](0066-template-parity.md)
with the published setup and the editions actually exercised.

M229.3 reproduced 21 edition errors in nine generated files and removed
the let chains from the shared code and templates. The aggregate smoke
project now checks edition 2021 on both targets. Independent component
and block roots use 2021 and examples use 2024. This preserves the edition
goal without changing the compiler version required by the workspace.

| Selected item | Crate features the example needs | Source command after setup |
| --- | --- | --- |
| Bare Dialog | `dialog` | `dxui add dialog` |
| `dialog_form` | `dialog, button, input, label` | `dxui add dialog button input label` |
| `dialog_scrollable` | `dialog, button` | `dxui add dialog button` |
| `data_table_users` | `data-table, checkbox, input` | `dxui add data-table checkbox input` |
| `data_table_states` | `data-table, button` | `dxui add data-table button` |

## Proposal

1. Keep the single-component command on the page. Give each example a stable
   module key and a list of extra component slugs alongside its existing
   `examples!` entry. Default to an empty list. Resolve the page slug first
   and extras in sorted order through the catalog. Reject duplicates, missing
   features and unknown slugs. Cargo handles feature dependencies and the CLI
   resolves helper files. For example, `date-picker` already enables `calendar`.
   Keep example-only dependencies out of the library feature graph.
2. Present **Crate** and **Source copy** with the preview, remembering the
   mode while navigating. Update setup, imports and Copy together. Use the
   workspace version to derive the documented dependency line. Show the
   Tailwind input, `dxui init` ordering, module declarations and any required
   external dependencies once in a linked quick start. Include demo-specific
   dependencies in the selected example. Use explicit target sections for
   Web-only dependencies.
3. Keep one executable example body. In source mode, map its public imports
   to the generated modules at build time. For example, `Button` comes from
   `crate::components::ui::button` and `use_density` from
   `crate::components::ui::density`. Check actual template exports, including
   re-exports. Fail on ambiguous imports and allow an explicit import list for
   exceptions. Leave the body and string literals intact. A second handwritten
   demo would let behavior drift.
4. In 100 catalog component Markdown files the version requirement is still
   `0.6`. The site starts the reference at `## API Surface` and renders its own
   install line. Derive both install lines from the workspace version and
   check Markdown independently, including the commands in the guides.
   Keep EN and ZH labels separate from technical values.

## Acceptance

- Build each displayed recipe in a fresh manifest outside the workspace,
  sharing only a target cache. Substitute a local path for the package source
  under test and preserve the displayed features. Check the published version
  text separately. Exercise the CLI on empty directories for source mode.
  Host-check all examples in both modes and build browser-dependent examples
  for `wasm32-unknown-unknown`. Keep the aggregate generated fixture too.
- Run the displayed Dialog form and DataTable users example in a browser in
  each mode. Assert the copied text, successful interaction, compiled styles
  and focus return. New examples join by enumeration.
- Remove `label` from the Dialog form and `switch` from `sheet_filter` one
  at a time. Each fixture must fail by module and mode, then pass restored.
  A copied body that still imports `dioxus_shadcn` must fail without that
  dependency. A deliberate `0.6` install line must fail the docs check.
- Preserve bare `dxui add` behavior and [template parity](0066-template-parity.md).
  The site can roll back a presentation change while keeping verified setup
  visible as text. No public component API change is required.

### M235 consumer check

On the development branch after 0.11.0, keep the unedited Web runs as
controls. Repeat both recipes in separate projects, changing the Input
radius and padding in the app and adding Nord and Dracula with the CLI.
Check the computed overrides and theme colors in a mounted app. Verify
normal transitions before turning motion off, first through the OS setting
and then on an ancestor. Save a rename and filter, sort and select a row
with motion off. Cover the input, modal and selection controls used by
these two screens.

With reduced motion enabled, Chromium still reported transitions on the
filter, all four checkboxes and all four rows. Three Rust checks reproduced
the missing classes. Adding the existing system and ancestor variants to
Input, Checkbox and DataTableRow in the crate and templates resolved the
failure in both modes. The API, feature sets and CSS build path stayed
the same. See [the results](../roadmap.md#m235-adoption-results).
