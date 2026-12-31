# RFC 0194: Menu focus

- Baseline `f29f4a95`, Dioxus 0.7.10
- Work in [M339](../../TODOs.md#m339-menu-focus)

## Evidence

At 320 × 568, turn on forced colors in Chromium 149. Start on Setup
and press Tab twice. Themes and UI kit receive focus, but the browser
drops the ring shadow and the outline is disabled. The current page
background and the masked chevron both take the canvas color in light
and dark palettes. The chevron still transitions for 150 ms with
reduced motion enabled.

Across 33 presets, the focus ring fell below 3:1 in 11, reaching
1.37:1 in Pastel. The accent background alone never exceeded 1.37:1
against the surrounding menu. Chrome 159 and WebKit 26.5 passed the
nine Touch points on each button at 100% and 200% text.

## Decision for this version

Use an inset outline so the two-pixel gap between items stays clear.
Follow the text color on plain and accent backgrounds unless the app
supplies `--dxui-focus`. Mark the current page at the inline start,
independently of focus. Use system colors on the marker and chevron
in forced palettes. Respect reduced motion and `data-dxui-motion="off"`
on both item and chevron. Keep the existing Tab order, links, buttons,
disabled behavior, group state, sizes and feature dependencies. These
states already exist in the markup and need no new prop or script.

## Acceptance

Check the isolated feature, template and scoped CSS with a link,
button, disabled link and group. Verify focus overrides, marker side,
toggle direction and both motion preferences. Check 3:1 across the
33 presets, both forced palettes, RTL, double text and Touch. Exercise
the bilingual [M252 example](0107-select-and-menu.md) in both install
modes including 0.11.0, strict CSP, hydration and optimized Pages.
Record the size impact.
