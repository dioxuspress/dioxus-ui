# RFC 0183: Color Picker focus and selection

- Baseline `ae95c77f`, Dioxus 0.7.10
- Work in [M328](../../TODOs.md#m328-color-picker-focus)

## Evidence

Open the Chinese Color Picker page in Chromium 149 with forced
colors active. Tab from Blue to Green. Blue is pressed and Green
has focus. Both dots, the preview and the applied sample are white.
Only the border changes from black to navy. Neither the focused
button nor the hex row has a shadow or an outline. The native
picker still shows its own color and focus indicator.

The five labelled Touch presets pass the nine point hit check in
Acid. Remove the caption and growth from a preset to simulate a
standalone 44 px square. All four corners miss in Chrome 159 and
WebKit 26.5. Even a 4 px radius misses one point.

## Decision for this version

Draw a circle around the selected dot. Keep keyboard focus around
the button or input row. Use the existing field focus token and
invalid state. Preserve actual colors only on the decorative samples.
Keep text, borders and focus in the system palette in forced colors.
Use the existing Touch hit area from Toggle to keep rounded buttons.
Respect both motion preferences. Keep native Tab behavior, the API,
feature graph and draft and commit rules intact in both installs.

## Acceptance

Reproduce lost focus, color and target coverage before the fix.
Separate selection from focus through Tab and Space, then compare
preview and applied samples before and after Enter. Test valid and
invalid values, light and dark palettes, the two languages, text
scaling, direction and density. Check a real standalone swatch,
class overrides, scoped CSS, SSR, hydration, strict CSP, both installs
and the optimized site. Record costs and remaining limits here.

## Checks and cost

The original code failed both new Rust tests. In the browser the
selected dot had no outline. With the scoped stylesheet, a real
standalone swatch missed all four corners of the test square.
The fix centers the dot and uses the shared Touch pseudo-element.
The selection circle leaves space between its edge and the sample.
Only the decorative spans opt out of forced color adjustment. Their
borders use ButtonText or CanvasText in that mode.

Tab to Green with Blue selected and press Space. Type `#abc` and
send a composing Enter. The preview shows `#AABBCC` while the
applied sample stays green until an ordinary Enter. Chromium
visits the native picker before the text input. WebKit on macOS
can skip it. The component leaves this choice to the browser.

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 48 | 96 | 336 |
| Chrome 159 | 48 | 96 | 336 |
| WebKit 26.5 | 48 | — | 112 |

The 336 cases on the optimized site covered English and Chinese,
LTR and RTL, 320 and 1366 px, 100% and 200% text and all three
densities. At 320 px, Chrome and WebKit also passed 528 simulated
corner taps across all 33 presets. Both kept the full hex visible.

Chrome and WebKit each passed another 72 simulated taps on the
standalone black and white swatches under scoped CSS. Both dots
stayed centered at both text sizes and in both directions. The
Chromium 149 headless shell exited with SIGBUS on the first tap
in this separate experiment, including on a plain HTML button.
Its nine point hit test passed. The regular site and controls
tests also passed. The table counts hit tests separately from taps.

In Chromium screenshots we sampled the top edge of the focused
hex row and the focused Blue button against adjacent pixels after
theme transitions settled. Both fell below 3:1 in 11 of 33 themes
before the change. Pastel improved from 1.37:1 to 18.10:1. The
lowest ratio is now 5.45:1 for focus and 4.94:1 for the selection
circle, both in Valentine. All presets passed axe and text contrast
checks in both languages. These measurements cover the default
valid state. Apps can override `--dxui-focus`.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS for `color-picker` alone | 4,425 | 4,681 |
| Broad CSS for the same fixture | 18,837 | 18,887 |
| Optimized site CSS | 47,291 | 47,336 |
| Optimized site CSS, JS and Wasm | 1,827,191 | 1,827,579 |

Sizes are bytes at gzip level 9. `npm run verify:scoped-css`
compares 12 SSR elements with and without the scoped scan. The CLI
template grew from 13,118 to 13,744 uncompressed bytes. Refresh
`color_picker.rs` and `density.rs` in older copies and rebuild
Tailwind. The crate feature and dependency graph stay the same.

Both installs passed `npm run verify:controls` and the bilingual
`color_picker_swatches` clipboard, motion and edit checks under
strict CSP. All 784 workspace tests, Clippy, `npm run verify`,
template parity, generated fixtures, class merging, hydration
and 62 runtime fixtures with and without strict CSP passed.
The Pages build passed 117 routes and the 404 check. The PR
run with WebKit search covered both languages at 320 and 375 px.
The build still reports dx 0.7.12 with Dioxus 0.7.10. Physical
touchscreens, system high contrast settings, screen readers and
native WebViews remain untested.
