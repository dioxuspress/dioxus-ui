# RFC 0145: Carousel reflow

- Baseline: `9c642b4d`, Dioxus 0.7.10, published Web consumers on 0.11.0
- Work: [M290](../../TODOs.md#m290-carousel-reflow)

## Reproduction

Open `/components/carousel` with reduced motion in Chrome 159 and
WebKit 26.5. In the 320 px wide mountain example on desktop, set
`dir="rtl"` on the region. Select each indicator. Starting at slide
one, the left edges of the drawings fall 0, 672, 1,344 and 2,016 px
to the left of the viewport. In LTR all four align. Flex reverses
the row while the translation still moves each item to the left.

On the vertical Next button dispatch a bubbling ArrowDown keydown
with `isComposing`. Both browsers advance to the second tip. At
320 × 760 and 100% root text, both languages fit. At 200%, the
controls need 231 px in a 206 px preview. With Enter on each dot,
inspect both paragraphs using `Range.getClientRects()`. The first
two English tips lose two lines below the viewport. The last loses
four above it. The Chinese tips still fit.

## Component decision

Keep the [item-relative translation](0034-carousel-slide-changes.md)
and [Touch targets](0100-bilingual-carousel.md). Match the translation
sign and horizontal arrow keys to the inherited HTML direction on
the Web, including direction changes after mount. Keep the vertical
axis independent. Leave composing keys to the IME. Keep visible
focus on arrows and dots under forced colors. Check both motion
opt-outs and class overrides. Keep the existing API and CLI graph.

## Example decision

Give all tips the height of the tallest in a single grid cell.
Offset each by its position before the component's translation.
This keeps the controls stationary as the selected tip changes.
Retain the card and border tokens, left-aligned sans text and the
mountain illustration. Keep the arrows out of the caption. Fit the
controls by sharing space or wrapping with enough room for the whole
Touch target. Test both languages at both text sizes, selection
through a language change, loop boundaries, pointer and keyboard.
Check clipping against the slide viewport separately from page width.

Exercise both local install modes and the published CLI and crate.
Keep the sizing in the recipe so existing 0.11.0 users can copy it.
Consider library support for automatic sizing if the rendered
checks in `npm run verify:site -- --artifact <pages-dir> --webkit-search`
fail on variable text with the CSS layout. Repeat the [preview
survey](0144-megamenu-navigation.md#preview-survey).

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features carousel --lib -- carousel::`.
The new focus test failed before the change. All 13 tests now pass.
Run `npm run verify:csp` to exercise the controlled three-slide
fixture. The composing Right key advanced to index one before the
fix. It now leaves the index at zero. Switching its parent to RTL
after mount and pressing Left moves slide two into the 240 px
viewport and the first slide 256 px to its right. The mounted Web
root checks `:dir(rtl)` on horizontal arrow presses. Other
renderers keep the original keyboard mapping.

The raw Tailwind selector `:dir(rtl)` passed that fixture. The
optimized Web build rewrote it to a list of `:lang()` selectors.
In an English or Chinese page, the second drawing still missed
the viewport by 672 px. The track now inherits its translation
sign from the nearest explicit `dir="ltr"` or `dir="rtl"` ancestor
containing a carousel track. Check both nested orders in the
optimized build. The keys and the drawing must agree even when
the page language stays the same. This covers explicit HTML
direction. CSS-only changes to `direction` are outside this test.

With forced colors active the old dots blended into the background.
The selected dot now uses ButtonText, the other dots have a border
and the focused control has a solid outline. The system and local
motion opt-outs passed in Chromium and WebKit. Run
`npm run verify:example-installs -- --copy carousel` to check the
standalone copy on the host and Wasm. The template grew from
14,824 to 16,191 bytes and uses the same four dependencies.

## Example results

The new browser check failed on the third English tip in the
[M289 build](0144-megamenu-navigation.md). With a shared grid
cell, percentage `top` offsets worked in Chrome but WebKit put the
second and third tips above the viewport. The individual CSS
`translate` instead uses each item's own size and composes with
the component's animated `transform`. At 320 px, all selected text
ranges fit in both languages at 100% and 200% root text. The
controls stay within the 206 px preview at 200%. The normal
transition, system reduced motion and local opt-out all reached
the same slide positions in both browsers.

The horizontal arrows overlapped by 2 px at 200% in Touch. Below
14 rem of available width they now sit below the image and caption.
Keep each dot's Touch target at 44 px as its visible diameter
grows from 8 to 16 px. Group the vertical arrows so they wrap
as a pair. At 206 px all seven dots passed the nine-point hit
check and center taps in both directions and languages. With
0.12 em letter spacing and 0.16 em word spacing, check widths from
206 to 620 px in steps of 6 px, plus the arrow breakpoint and
its neighbors. Both browsers kept all seven slides' text inside
the viewport at both text sizes.

Use `npm run verify:site -- --artifact <pages-dir> --webkit-search`.
The Carousel page also passed contrast and axe checks on all
33 presets in Chromium in English at 1366 px and Chinese at 320 px.
The browser tests use simulated input. Native WebViews and
hardware keyboards with a real IME were not exercised.

## Installation cost

Run `npm run verify:example-installs -- --run carousel_basic carousel_vertical`
and repeat with `--copy`. Each example requests only `carousel`.
Compare the local recipes at 206 and 700 px with the last slide
selected in Touch, in both directions with and without forced colors.
All 43 horizontal and 24 vertical elements matched in layout and
computed styles across the scans. Removing `carousel.rs` from the
scoped scan broke both layouts.

Copy each example, entry point, dependency list and install commands
from optimized Pages in both languages. The two examples, two
languages and two installation modes produced eight edition 2024
apps with the published 0.11.0 CLI and crate. Chromium and WebKit
ran all eight under strict CSP. At 206 px in Touch, every selected
tip and caption fit at both text sizes. The recipes supply this
layout on 0.11.0. Direction, IME and forced-color fixes require
the updated component and stylesheet.

| Example | Full crate | Scoped crate | Source copy |
| --- | ---: | ---: | ---: |
| Horizontal CSS, gzip bytes | 19,302 | 4,811 | 4,772 |
| Vertical CSS, gzip bytes | 19,203 | 4,843 | 4,805 |

Run `npm run verify:delivery` with the updated styles. In both
builds rendering just Button, enabling all 102 features added
54 bytes of compressed JS and Wasm. The optimized documentation
site grew from 1,720,264 to 1,722,125 bytes at gzip level 9 across
CSS, JS and Wasm. This includes both examples and their source.

## Preview survey

Repeat the [M289 survey](0144-megamenu-navigation.md#preview-survey)
on the optimized site. At 320 px and 200% root text, all 102
component pages fit in both languages and both browsers. Four
English and five Chinese previews still exceed their own width.

| Preview | Chrome excess in px | WebKit excess in px |
| --- | ---: | ---: |
| Empty search, Chinese only | 11 | 9 |
| Message thread | 7 | 7 |
| Mockup frames | 9 | 9 |
| Radial Progress | 18 | 18 |
| Typography article | 11 | 16 |

The [Empty follow-up](../roadmap.md#next-candidate-for-m291)
also checks button labels after activation.
