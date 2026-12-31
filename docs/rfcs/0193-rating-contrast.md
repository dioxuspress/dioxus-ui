# RFC 0193: Rating contrast

- Baseline `a2d51243`, Dioxus 0.7.10
- Work in [M338](../../TODOs.md#m338-rating-contrast)

## Evidence

At 320 × 568 in Chromium 149, enable forced colors and press
Space on the third Product quality star, then ArrowRight. The
fourth radio is checked and focused. The visible score reads
4 / 5. All 20 stars disappear, including the read-only average.
The browser paints their backgrounds with the canvas color and
drops the label shadow. The mask clips any outline on the radio.

Against the theme background, the filled stars fell below 3:1
in 19 of 33 presets. All 33 failed for the empty stars and 11
for the ring. A browser trial using an outlined path for empty
stars and `CanvasText` for both masks preserved the score in
both forced palettes with browser color adjustment enabled.

## Decision for this version

Give the empty star a hollow mask. Keep the filled star solid
and preserve the warning hue where possible. Draw a real outline
on the label with `:focus-within`, `--dxui-focus` and a foreground
fallback. Keep the [M261](0116-rating.md) native radios, names,
Touch dimensions and static image. No new handler, dependency
or public prop is needed. Keep the CLI source in sync and cover
the published 0.11.0 markup in the copyable review example.

## Acceptance

Test the isolated feature and scoped CSS without site utilities.
Check both masks, disabled controls, read-only output and focus
transfer across a row break. Measure 3:1 against the preview
background across all 33 presets. Check both directions, text
sizes and languages, three densities, both installation paths,
strict CSP, hydration and optimized Pages. Record the size cost.
