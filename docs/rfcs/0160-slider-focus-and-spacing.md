# RFC 0160: Slider focus and endpoint spacing

- Baseline: `7c660ec8`, Dioxus 0.7.10 and published 0.11.0
- Work: [M305](../../TODOs.md#m305-slider-focus-and-endpoint-spacing)

## Evidence

Open `/components/slider?lang=en` at 320 by 560 px in Chrome 159 and
WebKit 26.5. Select Touch and double the root font size. Locked has
the same opacity as Volume. Press Home on each price thumb, then Home
on Minimum again. Maximum paints over its center. With forced colors
in Chrome, the focused thumb has neither an outline nor a box shadow.

At normal size the initial range fits. At double size the lower
thumb extends past the start of the track. Press End on Maximum and
then Minimum. In a 206 px scrolling container both previews now need
250 px. Hiding just the Touch pseudo-element reduces the range to
226 px. Hiding both thumbs leaves 206 px. The price row stays at
206 px throughout. Switching languages keeps the English names.

Three samples at +21 px from Minimum initially hit Maximum's enlarged
target. Tapping there still moves Minimum to $40 and keeps Maximum at
$80. Dragging Minimum from $190 back to 20% gives $40–$200.

## Decisions for this version

1. Use the disabled state already rendered on the root div. Raise
   the keyboard-focused thumb above its sibling and keep an outline
   in forced colors. Update the crate and CLI template together.
2. Keep track sizing in the examples. Give endpoints room for the
   visible thumb and a 44 px target without clipping. Separate
   changing values from stable labels and show the vertical value.
   Translate the live and copied examples without resetting state.
   Keep the same two features and support the published 0.11.0 API.

Keep the current pointer mapping, minimum gap and horizontal key
directions. Revisit pointer selection if pressing a thumb center and
dragging away from its neighbor moves the wrong value in the browser
checks below. Measuring the DOM hit alone cannot tell which thumb
the track moves.

## Acceptance

Run the Rust tests, template parity, generated fixtures, `npm run
verify` and `npm run verify:runtime-interactions -- --csp`. Exercise
keyboard focus, touch input, drags and bounds in both directions and
languages. Measure the outer scrolling container, since the thumb
intentionally straddles the track endpoint. Check the Pages build,
`npm run verify:site -- --navigation --webkit-search` and `npm run
verify:example-installs -- --run slider_basic slider_range`. Repeat
with `--copy` and check both modes with the published packages.

## Shared styles

The new disabled style test failed on the old selector. A div with
`aria-disabled` never matched `:disabled`. Use the existing
`data-disabled` flag on both roots. Keep the raised thumb inside
the slider's stacking context. The override test covers opacity
and stacking order.

Repeating the baseline with the original examples in Chrome and
WebKit gave opacity 1 for Volume and 0.5 for Locked. Minimum now
paints above Maximum when focused by keyboard. Chrome in forced
colors showed a 2 px solid outline. The endpoint still needed 250 px
in the 206 px container, as expected before the example changes.

## Examples

The old basic example failed the stable name check with “Volume: 40”.
The new labels stay constant as the percentage changes. The vertical
control now has a visible label and readout. Switching languages with
the two controls at 100% and the range at $40–$200 keeps all values.
The short guide snippet uses only Slider. The live examples and
their installs use Slider and Label.

Keep a 44 px target and leave 22 px for each end of the track. At
320 px with double text, a horizontal track now takes 162 px of the
206 px preview. The $190–$200 thumbs still overlap. Tab and Shift+Tab
reach both. Pressing and dragging either center away from the other
moves only the intended value. The $10 gap stays in effect.

The first Chrome drag in the test used y = −3262 while the page was
scrolling. Its pointer event reached the document element. Hovering
the lower thumb before pressing waits for a stable, reachable center.
For the nine-point tap test, restore $20–$80 before testing each
thumb. A previous tap changes the distance between the targets.

Test 320, 375, 480, 640, 767, 768, 1024 and 1366 px, three densities,
100%, 150% and 200% root font sizes, both directions, both languages
and both extremes. Each browser passed 1,152 layouts across the two
examples. Removing the horizontal margins in eight narrow Touch
cases made all eight overflow. Restoring them cleared all eight.

Each browser also passed 24 keyboard cycles and 5,184 hit points
on the basic controls. At 320 px with normal and double text and
1366 px with normal text, each passed 216 range hit points, 276
simulated taps across both examples and 24 mouse drags. Chromium
passed contrast and axe checks for 33 presets in each language.

## Styles

Compare the initial state and both extremes at 206 and 700 px with
forced colors on and off in both directions. The full, scoped and
source-copy scans produced the same styles and geometry. Omitting
`slider.rs` from the scoped scan broke both tracks.

| Example | Full CSS | Scoped CSS | Copied CSS |
| --- | ---: | ---: | ---: |
| Orientation and states | 19,403 | 4,495 | 4,365 |
| Price range | 19,377 | 4,420 | 4,285 |

All sizes use bytes at gzip level 9. The optimized site's JS, Wasm
and CSS together grew from 1,784,399 to 1,787,361 bytes. CSS grew
from 45,593 to 45,613 bytes.

## Delivery

The old keyboard example failed with an unresolved `Label` in a
Slider-only app. Compile all six Rust snippets from the English and
Chinese guides, supplying the volume signal for the vertical snippet.
With just `slider`, `cargo check --target wasm32-unknown-unknown
--features web` passed for crate and source installs using both the
local workspace and published 0.11.0. Neither copy included `label.rs`.

The two complete demos passed isolated native and Wasm checks, plus
`npm run verify:example-installs` with `--run` and with `--copy --run`.
The English and Chinese clipboard examples produced eight apps
using the published 0.11.0 crate and CLI. Each passed the keyboard,
layout and drag checks in Chromium 149 and WebKit 26.5 under strict
CSP. In Chromium, CSS from both published install modes also preserved
the 44 px Touch target, disabled opacity and forced color outline.

The site passed `npm run verify:site-pages` and the navigation suite
with WebKit search. All 117 routes fit at 320 and 375 px in English
and Chinese. The build reported dx 0.7.12 with Dioxus 0.7.10.
Native WebViews and screen readers were not tested.
