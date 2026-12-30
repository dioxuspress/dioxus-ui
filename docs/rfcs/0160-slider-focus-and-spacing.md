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
