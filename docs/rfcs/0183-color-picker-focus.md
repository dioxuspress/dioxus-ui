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
