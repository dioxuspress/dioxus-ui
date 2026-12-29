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
