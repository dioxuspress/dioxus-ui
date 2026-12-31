# RFC 0208: Command input focus

- Baseline `a320318a`, Dioxus 0.7.10
- Work in [M353](../../TODOs.md#m353-command-input-focus)

## Evidence

At 375 × 660, open the site search and Command dialog with Enter.
In Chromium 149 both English and Chinese previews fall below 3:1
in 11 of 33 presets. Pastel measures 1.37:1. Using the theme
foreground for the inset outline raises the minimum to 5.45:1.

## Decision for this version

Change the fallback in `command_input_class` and its independent
CLI template. Keep `--dxui-focus` first, the 2 px inset, caller
overrides and the forced color highlight. The inline palette uses
its own outer ring and a transparent input outline. The shared
ring token also affects unrelated components, so leave it alone.

The 0.11.0 input suppresses the default outline. Give the copyable
dialog example explicit focus utilities. Remove them when both
published installation modes pass the same checks without them.
Site search can rely on the library default.

## Acceptance

At mid-height compare each of the first two pixels inside the
left edge with the field background 6 px inside. Require at least
3:1 for each pixel across both languages and all 33 presets.
Check the bare component under scoped CSS, theme and caller
overrides, forced colors, large text, RTL, and touch targets.

Verify composition, filtering, selection, clipboard refusal,
dismissal and focus return. Test both install paths under strict
CSP, repeat with the published 0.11.0 examples, and compare the
optimized site and single-feature stylesheet sizes.
