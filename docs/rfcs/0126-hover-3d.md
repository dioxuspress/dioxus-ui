# RFC 0126: Hover 3D reflow and motion

- Baseline `d58630b0`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M271](../../TODOs.md#m271-hover-3d-reflow-and-motion)

## Reproduction

Open Hover 3D at 320 px in Chrome 159 and WebKit 26.5. Both
examples fit with normal text. Both remain in English on the
Chinese page. Double the root font size. The page needs 441 px.
The two previews need 384 and 239 px in 206 px of space.

In a block at the same text size, the single card with `w-72`
measures 576 px. Limit it to the available 320 px. Three copies of
“Perspective” without spaces need 423 px inside a 222 px paragraph
and the surface clips the text. Allowing breaks inside words
brings the paragraph back to 222 px.

In the site preview those two changes leave just 44 px for the
description, which wraps to 18 lines. Limiting horizontal padding
to 4% around the card and 6% inside gives the text 165 px and
reduces the original description to five lines.

## Decisions for this version

1. Bound the untransformed wrapper in the crate and the CLI copy.
   Allow long words to break. Preserve width and wrapping overrides.
   Keep room around the rotating surface in the host layout so the
   corners can move freely. Keep the existing pointer algorithm if
   the motion checks pass.
2. Show how to find the neutral zone and compare the three angles
   in both languages. Size the comparison from the available space.
   Keep the examples usable with published 0.11.0, which uses a
   mouse grid over the child. Document which motion and child
   interaction guarantees require the development version.

## Acceptance

Exercise SSR, overrides, isolated features, template parity and
generated fixtures. Run the workspace gates and the strict CSP
motion fixture. Check all nine zones, exit, cancellation, touch,
both ways of suppressing motion and interaction with a child.
In both browsers check normal and double text, long words, tilted
bounds, language changes, keyboard access and contrast. Exercise
both installation paths, check optimized Pages and repeat the
component width survey.

## Component results

`cargo test -p dioxus-shadcn --no-default-features --features hover-3d --lib hover_3d::tests`
failed on the missing width limit with the other three tests green.
All four pass with `max-w-full wrap-anywhere` on the wrapper. Consumers
can still choose `max-w-none wrap-normal`. The reference example
now runs with just `hover-3d` enabled.

`npm run verify:motion` passed in Chromium 149 and WebKit 26.5.
The existing handler selected the expected angles and scale in
all nine zones. Leaving the wrapper or cancelling the pointer
reset the tilt. Both motion preferences hid the shine and removed
the transform even over an active corner. The button inside still
worked with the keyboard, mouse and a simulated tap.

As a control, clone the rendered wrapper in `/effects` into a
206 px block. Give the wrapper a 576 px width. Replace the surface
content with “Perspective” repeated five times in 32 px text.
In Chrome 159 and WebKit 26.5 both wrapper and text occupied
206 px. Removing `wrap-anywhere` increased the text width to
804 px. Removing `max-w-full` as well increased the wrapper to
576 px. On the mounted original, 50 synthetic pointer moves
followed immediately by exits left the card level.

## Recipes

The first site check reported 441 px for the English page and
384 and 239 px for its previews. A screenshot also showed gaps
at the corners of the comparison cards. A computed radius check
failed until the cards inherited the surface radius.

The examples reserve up to 6% on each side for the tilted edges.
The comparison uses three columns when its container has at least
32 em available. The text, guide lines and tilt all use the same
`max_degrees()` value. On a touch screen the lines and labels
still show how the presets differ. Only `hover-3d` and `card` are
needed. The examples use explicit widths and wrapping for 0.11.0.

With 200% text, the arrow keys switched between Preview and Code
in both languages in Chrome and WebKit. Tab moved through the
panel without adding a stop on the decorative card. Both local
install modes verified the English and Chinese clipboard text
and ran the Chinese examples as standalone Web apps under strict CSP.
Repeat with the published 0.11.0 crate and CLI and the entries
copied from optimized Pages in both languages. All eight apps
passed the mouse activation, exit and width checks under strict
CSP. The motion preferences and direct child interaction described
above require the development version.

### CSS cost

Use the English examples copied from optimized Pages with the
local CLI and crate. Compile Tailwind 4.3.3 in separate apps
with application discovery enabled. Sizes are gzip level 9 bytes
for CSS only.

| Example | Crate | Scoped crate | Source copy |
| --- | ---: | ---: | ---: |
| Single card | 18,224 | 5,367 | 5,084 |
| Three angles | 18,244 | 5,424 | 5,131 |

At 206 px with double text, the sampled styles and dimensions
matched across the three scans for 59 elements in Chromium.
Removing `hover_3d.rs` from the scoped scan removed the transform
in both examples. Refresh [the scoped scan](0088-selective-delivery.md#scoped-scan)
when changing features.

### Measurements

At 320 px and double text the English description takes five lines.
Both languages fit. The [102-page survey](../roadmap.md#recheck-at-double-text-size)
changed only for Hover 3D, from 441 to 320 px in Chrome 159 and
WebKit 26.5. The optimized site's CSS, JS and WASM total 1,661,385
bytes at gzip level 9, up 3,150 bytes including examples and reference text.

In each browser, apply the nine transforms to each of four cards
at 19 widths from 320 to 1600 px, five root sizes from 16 to 32 px,
both languages and both writing directions. The surfaces stayed
inside the preview and clear of adjacent cards. Axe and contrast
checks passed in both languages in light and dark at double text.
Chromium also passed both checks for all 33 theme presets in each
language on this page.
Two simulated 120 px swipes in Chrome scrolled the page by 105 px
each without activating tilt. These checks exclude physical devices,
native WebViews, Firefox and screen readers.
