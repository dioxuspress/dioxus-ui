# RFC 0203: Example installation focus

- Baseline `67fa7ae4`, Dioxus 0.7.10
- Work in [M348](../../TODOs.md#m348-example-installation-focus)

## Evidence

At 375 × 660 in Chromium 149, choose Pastel. Focus Dependencies
on Avatar, Tooltip or Context Menu, the framework search field
on Combobox and the regional metrics on Table. The outer two
pixels at the middle of the left edge measure 1.37:1 against
the background 6 px away in both languages. Setting `--dxui-focus`
to navy has no effect on these indicators.

In forced colors the search field keeps a solid 2 px outline
with a 2 px gap. The table loses its shadow and retains the
browser's automatic 1 px outline.

## Decision for this version

Use `--dxui-focus` with a `--foreground` fallback on the shared
summary and the two copied examples. Give the table the same
flush 2 px outline as the disclosure. Keep the input's 2 px
ring and forced colors outline. Only the example overrides
need to change. Keep the public API and installation features
stable. Revisit the primitive if `checkForcedListbox` fails
without the search example's color override.

## Acceptance

Check both disclosure states, keyboard access to commands,
dependencies and the entry point, and language changes in
both installation modes. Test filtering, selection, focus
retention and horizontal table scrolling. Require at least
3:1 for each focus indicator against the adjacent background
across 33 presets. Check forced colors, double text, both
writing directions and the copied English and Chinese apps
with 0.11.0 under strict CSP.
