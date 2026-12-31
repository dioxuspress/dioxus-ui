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

## Constraints found in testing

The first color adjustment added a second background utility
under `@supports`. The class merge gate found one lost override.
An explicit `data-[filled=true]:bg-primary` also left two background
utilities in the Rust helper. Compute the color in a CSS variable
and keep a single removable background utility.

Rendering both masks on every star grew the HTML for two controls
and one static score from 13,528 bytes to 25,848 bytes. The inputs
need the same shapes. Put the mask variables on the group and
inherit them on the individual stars. Supply both definitions
directly when `rating_star_class` is used on its own. Check the
definition count in SSR and both browser rendering paths.

## Implementation

The new Rust assertion failed with no outline. The previous Pages
build and isolated stylesheet both returned `none` for the focused
label's outline style. The label now draws a 2 px outline with a
1 px gap. The star keeps its existing mask size. No extra element
or pseudo-element covers the input.

On light surfaces, limit the warning color's OKLCH lightness to
0.55. Keep its chroma and hue. Dark surfaces retain the original
color. Browsers without relative colors or `light-dark()` fall back
to the original warning color. The hollow shape works in both cases.
In forced colors, let the browser choose `CanvasText` for both
shapes and adjust the label outline.

The scoped fixture sets the warning lightness to 0.9. It stayed
there before the change. The same test now reads 0.55 in light
mode and 0.9 in dark mode. A navy foreground supplies the outline
unless the caller sets a green focus override. The class merge
gate reported zero lost removable overrides, false removals or
dropped user tokens. Chromium 149 and WebKit 26.5 both rendered
a standalone star with a navy primary override and skipped the
empty static score and disabled radios on Tab.

## Cost

Measure a five-star large control at four, a ten-star medium
control at seven and a small read-only image at four. Sharing the
masks cut 11,584 bytes from the first implementation. The two
groups in the Rust test now emit four SVG definitions in total.

| Measurement in bytes | Before | After |
| --- | ---: | ---: |
| HTML for the 20 stars | 13,528 | 14,264 |
| Same HTML, gzip level 9 | 787 | 988 |
| Scoped Rating CSS, gzip level 9 | 4,253 | 4,360 |
| Broad CSS, gzip level 9 | 19,323 | 19,599 |
| Copied `rating.rs` | 5,633 | 6,766 |
| All Rust files after `dxui add rating` | 124,790 | 125,923 |

Only `rating.rs` changed among the generated files. Totals
include `mod.rs`. For CSS, compare the same 22-element SSR
fixture with only the `rating` feature and no example styles.
The broad and scoped scans matched for plain and raised surfaces.
Both engines passed 132 isolated focus checks each across 33
themes, two text sizes and both writing directions.

With both languages, the source copy and the 0.11.0 example
styles included, optimized site CSS went from 48,036 to 48,943
bytes. JS, Wasm and CSS together grew by 1,952 bytes to 1,837,712
bytes at gzip level 9.

## Browser results

At 320 × 568, select four stars in Chromium 149 and capture the
preview. Sample the center of a filled star, the strongest pixel
on an empty star and the top edge of the focus outline against
the adjacent background. Both languages gave the same results.

| Across 33 presets | Lowest before | Lowest after | Presets below 3:1 |
| --- | ---: | ---: | ---: |
| Filled star | 1.23:1 (Acid) | 3.39:1 (Aqua) | 19 → 0 |
| Empty star | 1.69:1 (Black) | 4.53:1 (Sunset) | 33 → 0 |
| Focus | 1.37:1 (Pastel) | 5.45:1 (Valentine) | 11 → 0 |

The centers of the hollow stars matched the background. The
three star sizes gave the same minimum ratios. Both forced
palettes gave 21:1 for star ink against the canvas. The Pastel
focus outline reached 18.10:1. Text contrast and axe checks
passed across all 33 themes in English and Chinese.

In Chrome 159 and WebKit 26.5, switch languages at each density.
From five, ArrowDown selects six and ArrowUp returns to five.
Space on three and ArrowRight selects four. The two names stay
distinct and `FormData` contains exactly the two scores. The
four-star average stays unchanged.

At 320, 375, 530, 768 and 1366 px, change both scores, move
between the groups with Tab and Shift+Tab and check the visible
selection and focus. Include both directions and languages,
normal and double text and all three densities. Chrome passed
360 combinations including both forced palettes. WebKit passed
120 in ordinary colors. At 320 px, both engines selected the
intended radio on all 480 simulated corner taps each.

## Installation and verification

Run `npm run verify:example-installs -- --run rating_review` and
repeat with `--copy`. Both modes passed native, Wasm, bilingual
clipboard and strict CSP checks. With the published 0.11.0
crate and CLI, the two modes and two languages produced four
standalone apps. Chromium and WebKit passed a corner click,
an arrow across the row break, both score changes, the static
average and double text. Chromium also checked forced colors.
Keep the example styles on 0.11.0. Its radio names are still
in English as noted in [M261](0116-rating.md).

The seven isolated Rating tests and all 799 workspace tests
passed. Formatting, Clippy, `npm run verify`, registry, template
parity, generated fixtures, scoped CSS and hydration passed.
All 62 interaction fixtures passed in normal and strict CSP
builds. Both browsers passed motion checks.

The optimized Pages build passed the static and mounted route
checks and `npm run verify:site` with `--pr --webkit-search`.
All 117 routes fit at 320 and 375 px in English and Chinese.
The first local Chrome matrix process stayed open after printing
all results. Running the browsers separately and closing the
Chrome page explicitly completed both runs successfully.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. These checks used
emulated forced colors and touch. They exclude physical
devices, native WebViews and screen readers.
