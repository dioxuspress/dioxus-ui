# RFC 0211: Input OTP focus

- Baseline `7f0866f3`, Dioxus 0.7.10
- Work in [M356](../../TODOs.md#m356-input-otp-focus)

## Evidence

In the Pastel preview at 375 × 660, fill the code with an empty
string, `12` or `123456`. Leave with Shift+Tab and return with
Tab. Include Option on macOS WebKit. Compare the group and 6 px
outside it. All 12 pairs in Chrome 159 and WebKit 26.5, English
and Chinese, are identical. The active slot stays at 0, 2 or 5.
The native input receives focus but its opacity is zero.
In Chrome forced colors the largest channel change is 1 of 255.

## Decision for this version

Draw a 2 px outline on the existing root during `:focus-within`.
Offset it by 4 px to leave a 2 px gap around each slot ring.
Use `--dxui-focus` with `--foreground` as a fallback. Keep the
position and validation indicators independent of focus. Preserve
the native input, hit area, single tab stop and caller overrides
in both the crate and the CLI template. No new state, script or
dependency is needed.

Leave 6 px of space for the outline in a standalone example. Supply
the same focus classes for published 0.11.0 users until the crate
and source example checks pass without them.

## Acceptance

Verify Tab entry, exit and return with all three values, the active
slot, filtering, deletion, label and pointer activation. Check the
bare component with scoped CSS, including invalid and disabled
states. Exercise the bilingual preview and both standalone installs
under strict CSP. Require at least 3:1 between the focused outline
and the same pixels before focus on all four sides across themes.
Check forced colors, narrow screens, double text, RTL and Touch.
Measure scoped CSS and the optimized site against the baseline.

## Browser results

The new class assertion failed on the baseline. Tab reached the
input, but the site check read `none` for the group outline.
The 320 px Touch check also failed with double text. Simply
reserving 8 px on each side left 16 px per slot for a 17.6 px
digit. The example keeps the gap between slots at 4 px and
removes padding from the separator. The radius of the group
is capped at 8 px so the first and last slots fit inside the
outline even in Pastel.

At 375 × 660, sample both pixels at the midpoint of every edge
of the outline. Compare the same coordinates before and after
Tab, with no change in the group bounds. Across 33 themes in
both languages, Chrome 159 and WebKit 26.5 passed all 132 pairs
for `12`. The lowest contrast was 5.45:1 in Valentine. Pastel
measured 18.10:1 for empty, partial and full codes. All 12
additional pairs in Chrome light and dark forced colors reached
21:1. In total, 152 pairs passed all 1,216 pixel checks.

The Touch runs covered 320, 375, 530, 768 and 1366 px widths,
100% and 200% text, LTR and RTL in both languages. Chrome also
ran both forced palettes. In 160 layouts, all 480 keyboard
returns and 160 taps or clicks showed the outline. All nine
points on the transparent input hit their target in each layout.
Filtering and Backspace passed for a selected code and for a
caret at the end. The selection itself remains invisible. See
the [selection follow-up](../roadmap.md#next-candidate-for-m357).
Physical devices, native WebViews and screen readers
were outside this browser run.

## Installation and size

Run `npm run verify:example-installs -- --run input_otp_basic`
and repeat with `--copy`. Both development installs passed under
strict CSP. From the optimized preview copy the English default
and Chinese Touch examples into separate apps for each 0.11.0
install mode. Chromium 149 and WebKit 26.5 passed all four apps
at 320 px with both text sizes. On 0.11.0 the example supplies
the outline. Existing apps can copy the root classes and reserve
6 px for the outline without changing their input handlers.

With `npm run verify:scoped-css` the bare component skipped the
disabled field and preserved the invalid slot border. With the
same six sources, minified CSS grew from 4,041 to 4,175 bytes
after gzip compression.
The broad scan in the new revision produced 19,762 bytes.

Following the [delivery measurement](../../scripts/delivery-verify.mjs),
build each case twice with gzip level 9. A native input used
152,011 bytes of JS and Wasm with or without the `input-otp`
feature enabled. Rendering six slots and the native input in
source mode moved from 228,628 to 228,717 bytes. The development
crate with only `input-otp` rendered the same control in 229,047
bytes. Both builds agreed for each case. Optimized Pages CSS
grew from 49,364 to 49,382 bytes. Total JS, Wasm and CSS grew
from 1,854,077 to 1,854,785 bytes.
