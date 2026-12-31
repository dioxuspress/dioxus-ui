# RFC 0182: Number Input focus

- Baseline `b4e80521`, Dioxus 0.7.10
- Work in [M327](../../TODOs.md#m327-number-input-focus)

## Evidence

In Chromium 149 on the optimized Number Input page, enable forced
colors, Tab from Quantity to Weight and collapse the selection.
The caret is the only clue to focus. Both the input and its row
have no shadow or outline. The ordinary ring uses the same token
that fell below 3:1 on 11 presets in [RFC 0181](0181-input-group-focus.md).

In Chrome 159 and WebKit 26.5, type 9 and click or tap Increase
quantity. The button takes focus, then disables at 10. Focus
moves to the page and ArrowDown does nothing. Starting at 2
leaves focus on the button and the same arrow key still fails.
In the Acid preset on Chrome, both 44 × 46 px Touch buttons miss
two outer corners of their central 44 px square at 320 and 1366 px.

## Decision for this version

Keep one Tab stop per field. When the user is editing this field,
keep the step buttons from taking focus on press. Commit the step
on click, once. Preserve blur when leaving for another control and
avoid opening a software keyboard for a button-only interaction.
Keep the existing bounds, rounding, composition and draft rules.

Share the size helpers' base classes. Use the Input Group focus
token and forced colors outline, retain the destructive ring on
invalid fields and respect both motion opt-outs. Limit the Touch
corner radius locally. Keep class overrides, the public API and
the feature graph intact in the crate and CLI copy.

## Acceptance

Reproduce the failures before changing the component. Check both
bounds, switching fields, commit counts, Tab order, unfinished
edits, large text, both directions, color presets and Touch
targets. Exercise both installations under strict CSP, compare
scoped and broad CSS, verify SSR, hydration and the optimized
site and record costs and test limitations here.

## Checks and cost

The baseline failed the Rust class and Touch tests, the browser
outline check and the scoped focus token check. In
`npm run verify:controls`, ArrowUp followed by an incomplete draft
and a tap on Increase produced three commits. The input blurred
before the click handler ran. The same steps now produce two
commits, one per action. Tab still delivers the third on blur.
The test passed for the crate and a fresh CLI copy under strict CSP.

While editing, the button cancels the focus change on mouse down
and steps on click from the value blur would have committed. With
the cart's bounds, typing 12 and clicking Decrease still gives 9.
Clicking a quantity button while editing Weight blurs Weight as
usual. The input keeps its one Tab stop. No focus script is needed.
Chrome and WebKit also kept `4.` intact after pressing either
button, dragging away and releasing. Six consecutive clicks on
Increase then reached 10 and ArrowDown returned to 9.

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 48 | 96 | 288 |
| Chrome 159 | 48 | 96 | 288 |
| WebKit 26.5 | 48 | — | 96 |

All 336 cases covered English and Chinese, LTR and RTL, 320 and
1366 px widths, 100% and 200% text and all three densities.
They checked both bounds, arrows after a click or tap, Tab order,
composition and the decimal total. In 12 Chromium screenshots all
four edges of the active row remained visible. At 320 px, Chrome
and WebKit also passed 528 simulated taps near the outer corners
of both buttons across 33 presets, both directions and text sizes.

In Chromium we sampled the top edge of the focused Quantity row
against the adjacent background after theme transitions settled.
The old ring fell below 3:1 in 11 of 33 presets. Pastel improved
from 1.37:1 to 18.10:1. Valentine now has the lowest ratio at
5.45:1. All presets passed axe and text contrast checks in both
languages. These results cover the default valid ring. Apps
can override `--dxui-focus` or the `focus-within:ring-*` classes.

`npm run verify:scoped-css` compares the same two SSR fields
under both scans. With only `number-input` enabled, scoped CSS
grew from 4,270 to 4,492 bytes minified at gzip level 9. The broad
scan stayed at 18,837 bytes. Reusing a color class in the override
test kept a test-only utility out of generated CSS. The CLI template
shrank from 9,161 to 9,017 bytes. Existing 0.11.0 copies should
refresh `number_input.rs` and rebuild Tailwind.

`npm run verify:example-installs -- --run number_input_cart` and
its `--copy` counterpart passed the bilingual clipboard, motion
and interaction checks under strict CSP. The optimized site's JS,
Wasm and CSS grew from 1,826,769 to 1,827,191 bytes at gzip level 9.
Its CSS is byte-identical to the baseline. The build still reports
dx 0.7.12 with Dioxus 0.7.10. Physical touchscreens, native high
contrast settings, screen readers and native WebViews remain untested.

All 782 workspace tests, Clippy, `npm run verify`, generated fixtures,
template parity, class merging and hydration passed. The optimized
site passed 117 static routes and the 404 check. The PR run with
WebKit search covered both languages at 320 and 375 px. All 62
runtime fixtures passed with and without strict CSP.
