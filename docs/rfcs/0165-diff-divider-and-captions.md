# RFC 0165: Diff divider and captions

- Baseline `0a3a6e49`, Dioxus 0.7.10 and published 0.11.0
- Work in [M310](../../TODOs.md#m310-diff-divider-and-captions)

## Evidence

Open `/components/diff?lang=en` at 320 by 560 px and set the root
font size to 200%. Chrome 159 and WebKit 26.5 give the frame 206 by
116 px. The bottom of each caption falls 117 px below the frame.
Home and End leave just 33 px of the 64 px grip visible. In Chrome
forced colors the focused grip loses its shadow, has no outline and
the divider turns white on white. Switching to Chinese leaves both
captions, the slider name and its readout in English.

## Decisions for this version

1. Keep the native LTR range from [RFC 0059](0059-display-components.md#diff)
   and the full 0 to 100 split. Inset only the grip near the edges
   to fit its focus ring. Draw the separator and keyboard outline in
   system colors when forced colors are active. Match the CLI template.
2. Scale the artwork with the frame and place both captions and the
   percentage outside the clipped layers. Translate the example and
   guides. Preserve the split when the language changes. Check the
   copied example with the published packages as well as the workspace.

The native range already supplies pointer and keyboard events in both
directions. Keep `diff` independent of other features and scripts.
Revisit input handling if the endpoint, click or drag checks in
`npm run verify:runtime-interactions -- --csp` fail.

## Acceptance

Check the real divider and clip separately from the grip at the middle
and limits. Exercise keyboard focus, forced colors, touch and dragging.
Run workspace tests, CLI parity, generated fixtures and `npm run verify`.
Test both languages at normal and double text size, LTR and RTL, on
optimized Pages and in standalone installs. Run
`npm run verify:example-installs -- --run diff_compare` and repeat
with `--copy`. Compare full, scoped and copied CSS.

## Shared divider

The SSR check first found both elements using the exact split. The
browser check measured the left side of the grip 16 px outside the
frame at Home. The fix uses half the grip's Tailwind size plus 2 px
for the ring. The divider and crop still use `--diff-position`
directly. This leaves the public API and dependency list unchanged.

Chrome 159 and WebKit 26.5 passed the endpoint checks, three steps
to 53%, a click near 75% and a drag back to zero. Chrome showed
a solid focus outline and a CanvasText divider in forced colors.
All 766 workspace tests, Clippy with warnings denied, template parity,
generated fixtures, `npm run verify` and 62 strict CSP interaction
fixtures passed. The hydration check matched 136 IDs on three requests.

## Example and captions

Both versions of the lighthouse use the same inline SVG. The sketch
uses theme colors and the painted version keeps its own palette.
Only the artwork gets cropped. The slider has a localized name and
the captions retain the physical left and right order in RTL.
Changing language after End and Left keeps the value at 99%.

The old example failed the accessible name check. In the first
revision the caption fit, but the text bounds of Sketch and 100%
touched at 206 px and double text. The test now checks their gap.
Below 9 rem the percentage gets its own row.

On optimized Pages, Chrome 159 and WebKit 26.5 each passed 96 layouts,
384 key presses, 192 taps and 96 drags. The matrix covered eight
widths from 320 to 1366 px, both languages, both text directions and
100%, 150% and 200% text. In Chrome, 16 touch drags beyond the maximum
and back reached 50% without scrolling. All 33 themes passed contrast
and axe checks for Diff in both languages. The Pages build passed
`npm run verify:site-pages` and
`npm run verify:site -- --artifact <pages> --webkit-search --pr`,
including all 117 routes at 320 and 375 px in English and Chinese.

## Installation checks

The demo uses only `diff` without scripts or extra dependencies.
Local crate and copy installs passed native, Wasm, clipboard and
strict CSP checks. Both guide snippets compiled for Wasm in both
modes with the workspace and published 0.11.0 packages. The example
also includes styles for the older grip. Chromium 149 and WebKit
26.5 ran all four published apps under strict CSP. Native WebViews
and screen readers were not tested.

Full, scoped and copied CSS produced matching styles at 0%, 50% and
100% in 206 and 700 px containers, LTR and RTL, with forced colors
on and off. Removing `diff.rs` from the scoped scan halved the height
of each layer at 206 px. The example's style overrides alone cannot
stand in for the component scan.

## Picking up the grip

An extra check on the 206 px example at 200% text found a new
problem. At Home, pressing the middle of the inset grip changed the
value to 14 before the drag started. At End it changed to 86. The
original drag test started near the line and missed this case.

In Chrome and WebKit, scaling the invisible native thumb fixed the
mouse press but still moved the value on a touch tap. Making the
native thumb 68 px wide mapped a quarter click to 12%. A 28 px grip
with 8 px of horizontal padding on the range held both endpoints on
press and tap and reached 50% on a drag to the middle. At the
narrowest size a quarter click mapped to 20%. The thumb travels a
shorter distance than the line, as with other native range inputs.

Keep the whole frame interactive. Change only the control geometry
in the component, template and 0.11.0 example fallback. Test pressing
the grip at both endpoints before moving, then dragging to halfway
and clicking away from the grip. Verify both engines at double text.
Revisit native input handling if these checks fail.

## Final measurements

The regression check failed at 14 instead of zero. With the revised
track, pressing the grip at either limit leaves the value unchanged.
Dragging to the middle gives 50% in Chrome 159 and WebKit 26.5.
The grip is 28 CSS px wide even at double text. The native range
still covers the frame. Its travel starts about 16 px from the edge.
For an exact split, use the keys or set `position` directly.

Both engines repeated the 96 layouts above with 192 additional
touch taps and 192 mouse presses each at the two grip centers.
The value stayed at the expected endpoint every time. In Chrome
the 16 emulated touch drags also passed from the grip center.
At 320 px and double text with reduced motion, both engines kept the
grip and captions in bounds at both limits across all 33 presets in
English and Chinese.

The final CSS scans still agree on dimensions, clipping and colors
for the three positions in both directions. The copied UI folder
contains Diff and its shared helpers. No other component is required.

| CSS scan | Bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,776 |
| Scoped crate | 4,526 |
| Copied source | 4,368 |

The site's optimized JS, Wasm and CSS together grew from 1,797,636
to 1,799,943 bytes at gzip level 9. CSS grew from 45,919 to 46,167
bytes. The build succeeded despite the dx 0.7.12 warning for Dioxus
0.7.10.
