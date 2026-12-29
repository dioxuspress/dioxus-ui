# RFC 0142: Data Table source copies

- Baseline `7e153a8d`, Dioxus 0.7.10 and published CLI 0.11.0
- Work tracked in [M287](../../TODOs.md#m287-data-table-source-copies)

## Default copy

The [source survey](../roadmap.md#next-candidate-for-m287) found
63,251 bytes of avoidable Rust source in a clean Data Table install.
Only Data Table declares sibling components it never imports across
the 102 component templates. The crate already builds with just
`features = ["data-table"]` and defaults off.

Keep the existing resolver. Follow [RFC 0074](0074-helper-templates.md)
and compare dependencies against `super::` imports in both directions
for helpers and components. Blocks have separate imports and tests.
Make `utils` the only direct dependency. Check a fresh app with just
Dioxus and verify that `dxui doctor` accepts it. Request the four
optional components explicitly to recover the previous set. Check
that adding Data Table again preserves edits, module declarations
and the script dependency diagnostics for existing copies.

## Compatibility

Keep the site's example manifest usable with the CLI in the install
guide. For the 0.11 line, `dxui add data-table button` can still copy
`script.rs` via Command and Checkbox. The published CLI's output fails
to build without its direct dependencies. Keep the compatibility rule
in the site recipe only. Verify the local copy independently with
just Dioxus and keep Checkbox and Input explicit in the Users example.
Recheck when the guide moves past 0.11 by running both clipboard
installs against the new minimum supported CLI.

## Isolated installs

Allow the existing source installer check to select component and
block names alongside demo names. Check selected roots separately
on native and Wasm so that other components cannot supply a missing
dependency. Keep the unfiltered sweep and the Web runner's supported
screens unchanged. Verify Data Table, Dashboard and Files, run both
example installation modes, compare scoped and copied Tailwind output,
and exercise the published recipes from optimized Pages. Measure
generated Rust and compressed CSS separately.
