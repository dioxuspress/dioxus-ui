# RFC 0173: Choice controls in forced colors

- Baseline `c1484026`, Dioxus 0.7.10
- Work in [M318](../../TODOs.md#m318-choice-controls-in-forced-colors)

## Evidence

In Chromium 149, emulate forced colors and use the keyboard to
focus Free on `/components/radio-group`. The focused button has
`outline-style: none` and no shadow. The checked Pro button and
its dot are both white. On `/components/toggle-group`, move from
Left to Center with Right. The background fill disappears against
the page, leaving no mark on Left and no outline on Center. The
standalone Toggle also loses its focus ring and pressed fill.
Tabs retains its outline and selection in the same test.

In a browser experiment `Highlight` and `HighlightText` gave the
pressed button a dark fill but left a white rectangle behind its
white text. A short lower border remained distinct from both
the label and the focus outline. It also works without text.

## Decisions for this version

- Use the existing `focus-visible:outline-hidden` pattern alongside
  the normal rings. Give checked radio dots the system button text
  color and hide the unchecked dot in forced colors.
- Draw a short line on pressed toggles with `::before` in forced
  colors. Leave `::after` to the Touch hit area. Keep the box size,
  selection model, native color adjustment and keyboard behavior.
- Keep both toggle features independent. A user copying either
  button needs only its current files. Check each with `cargo
  check -p dioxus-shadcn --no-default-features --features` followed
  by its feature name. Update the CLI templates in the same change.
  Published 0.11.0 remains unchanged.

## Acceptance

Fail focused tests first. Exercise arrow navigation, selection
and focus on different items, unpressing, disabled controls and
an icon-only toggle. Compare normal and forced colors, compact
and Touch sizes, both install modes and both site languages.
Run the workspace gates, template parity, generated fixtures,
strict CSP interactions and hydration.

## Checks and cost

Three Rust tests failed on the old classes. All 15 focused tests
now pass. The runtime check follows a radio dot across ArrowDown,
moves focus away from a pressed toggle and releases a standalone
toggle with Space. The 62 strict CSP fixtures and hydration check
(136 IDs across three requests) passed.

On optimized Pages, Chromium 149 passed 168 combinations of seven
examples, two languages, 320 and 1366 px, three densities and
normal or forced colors. The button sizes stayed fixed. The
forced-color run checked 80 Touch targets and eight substitutions
of an SVG for a pressed text label. The mark stayed below the
icon and inside the button. In normal colors, Chrome 159 and
WebKit 26.5 each passed 42 keyboard cases at 320 px and 40 Touch
target checks. Both languages passed contrast and axe checks on
all three pages in all 33 presets.

All seven examples compiled in isolation using both workspace
installation modes. The clipboard and strict CSP checks passed
for `toggle_basic`, `toggle_group_single` and `radio_group_basic`
in both modes. The workspace passed 775 tests, Clippy,
`npm run verify`, template parity and generated fixtures. The
PR site checks passed for both languages on 117 routes at 320
and 375 px. Pages also passed the static 404 check.

The optimized site's JS, Wasm and CSS went
from 1,822,328 to 1,823,246 bytes at gzip level 9. CSS grew by
76 bytes. The build still reports dx 0.7.12 and Dioxus 0.7.10.
Forced colors were emulated in Chromium. Native high contrast
settings, WebViews and screen readers were not tested.

## Dependency check

`cargo tree -p dioxus-shadcn --no-default-features --features
toggle --target wasm32-unknown-unknown --depth 1 -e normal` includes
`dioxus-shadcn-primitives`. Cargo warns that Toggle does not use
it. In temporary copies of the three library crates, run `cargo
check` with the same package, feature and target, adding
`--message-format=json`. Count `compiler-artifact` events including
fresh entries. Repeat for both groups.

| Manifest | Toggle | Radio Group | Toggle Group |
| --- | ---: | ---: | ---: |
| Current | 141 | 141 | 141 |
| Primitives optional | 140 | Unresolved import | Unresolved import |
| Optional with `dep:dioxus-shadcn-primitives` on both groups | 140 | 141 | 141 |

This measures one redundant build input. The [Tree comparison](0117-tree.md#tree-build-cost)
found no download saving for that example. Toggle build time and
download size still need a separate comparison. Keep the current
manifest until every standalone feature passes the experiment
and the benefit is measured.
