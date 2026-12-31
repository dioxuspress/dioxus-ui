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

The published 0.11.0 input supplies `outline-none` and no ring
width. Changing the color alone leaves `box-shadow: none` in
Chromium and WebKit. At 320 px both copied controls span the
viewport, clipping any outside indicator on the left and right.

## Decision for this version

Use `--dxui-focus` with a `--foreground` fallback on the shared
summary and the two copied examples. Give the table the same
flush 2 px outline as the disclosure. Keep the input's 2 px
ring and forced colors outline. Declare both in the snippet for
0.11.0 and reserve room for the indicators at the viewport edges.
Keep the public API and installation features stable. Revisit
the primitive if `checkForcedListbox` fails without the search
example's color override.

## Acceptance

Check both disclosure states, keyboard access to commands,
dependencies and the entry point, and language changes in
both installation modes. Test filtering, selection, focus
retention and horizontal table scrolling. Require at least
3:1 for each focus indicator against the adjacent background
across 33 presets. Check forced colors, double text, both
writing directions and the copied English and Chinese apps
with 0.11.0 under strict CSP.

## Browser results

All eight checks failed on the baseline and passed in Chrome
159 and WebKit 26.5 after the change. The checks cover both
languages, both disclosure states, focus after selecting Yew
and focus after scrolling the table. Substituting `--ring` for
the fallback alone also failed the new color check.

In Chromium 149 all 182 examples opened with Enter and closed
with Space in English and Chinese in both modes. Check the
number of copy actions and the summary's focus after each
toggle. In the Dialog form the panel stayed open through a
language change. Tab reached the setup links and copy buttons
in order. Enter copied the corresponding code in both modes.

At 375 × 660, sample the input and table and both states of
Dependencies on each page. Take the lower contrast of the
two pixels immediately outside the left edge. Across both
languages and all 33 presets, the minimum of 396 samples was
5.45:1 in Valentine. Pastel reached 18.10:1. Chromium also
drew a separate blue line inside the old table ring. The
measurements cover the outer indicator only. The sweep found
no low contrast text or axe violations.

Chrome and WebKit passed 960 focus checks and 320 simulated
taps across widths of 320, 375, 530, 768 and 1366 px, both
languages, LTR and RTL, normal and double text. Chrome included
both forced color palettes. The table scrolled horizontally
in the 96 cases with overflow.

## Cost

With gzip level 9 the combined JS, Wasm and CSS for the optimized
site grew from 1,845,580 to 1,845,635 bytes. The stylesheet shrank
from 49,280 to 49,275 bytes. No installation dependency changed.

## Verification

Formatting, Clippy, 804 workspace tests, registry, template parity,
scoped CSS, generated fixtures, hydration, motion and `npm run verify`
passed. All 62 runtime interaction fixtures passed with and without
strict CSP. The optimized Pages PR check covered 117 routes in both
languages at 320 and 375 px.

Run `npm run verify:example-installs -- --run combobox_search table_striped`
and repeat with `--copy`. All four development apps passed under
strict CSP with bilingual clipboard checks. Both modes also passed
native checks. At 320 px the Chinese table can fit exactly inside
the standalone viewport. Double the font size before testing
ArrowRight so the table needs to scroll.

Copy the source, manifest, commands and Web entry from the
optimized site in both languages. All eight standalone apps
using the published 0.11.0 crate or CLI passed in Chromium 149
and WebKit 26.5 under strict CSP. Both controls have 4 px of
room on each side at 320 px. The input retains a 2 px ring and
its forced colors outline.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. Touch and forced colors
were emulated. No physical devices, native WebViews or screen
readers were tested.
