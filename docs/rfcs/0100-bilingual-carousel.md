# RFC 0100: Bilingual Carousel

- Baseline: `a87296da`, Dioxus 0.7.10, published Web consumers on 0.11.0
- Work: [M245](../../TODOs.md#m245-bilingual-carousel)

## Reproduction

Open `/components/carousel` at 320 px. Choose Touch in either preview.
Click the center of the first indicator. Chrome and WebKit select
slide 2. Clicking the second selects slide 3. Comfortable gets both
right. Check the delivered button and `aria-current` after each click.

An 8 px dot with an 8 px gap puts the next center 16 px away. Its
[Touch target](0078-touch-density.md) extends 22 px in both directions.
The later dot covers six of the earlier one's nine `hitGrid` points.
In the M244 build, giving each dot an 18 px margin on every side and
removing the gap gave 44 px between centers. All seven dots passed
the nine simulated taps each in Chrome and WebKit. A wrapping row
alone can leave Next stranded on a line of its own.

## Decisions for this version

1. Let the indicator reserve its target in both axes in Touch. Keep the
   small visible button and centered pseudo-element. Apply defaults before
   caller classes. Keep Compact and Comfortable unchanged. Test neighboring
   dots with no gap in the crate and a fresh CLI copy. Check explicit
   overrides in SSR. Allow translated region and slide role descriptions
   to replace the English defaults in SSR as labels already do.
2. Keep the four horizontal slides uncontrolled and the three looping
   vertical slides controlled. Six 44 px targets cannot share the 262 px
   preview. Give horizontal indicators their own row and allow the
   vertical counter to wrap independently. Reserve the same space in
   published 0.11.0 recipes. Translate visible content, role descriptions,
   button and slide names. Replace old release claims with a concrete
   example. Keep the selected slide through language and density changes.

## Acceptance

Run `npm run verify:controls` under strict CSP. Check both examples at
320 px in `npm run verify:site`. Test coordinates, disabled ends, arrow
keys on both axes, looping, the displayed slide and the live count.
Repeat in WebKit and exercise actual touch simulation separately. Check
the two clipboard recipes in both installation modes, including published
Web builds. Measure the delivery cost. Keep the shared density helper
unchanged unless an appropriately spaced target still fails these checks.
This work adds no gesture handling, dependencies or public props.

## Results

The no-gap fixture lost all nine points on its first indicator and
intercepted two points on the NumberInput above it. Reserving the
margin and keeping the dot from shrinking fixes both. The rendered
dot stays 8 px wide. SSR previously emitted two role descriptions
when the caller supplied one. The region and slide now use the same
attribute fallback as the controls.

The horizontal example follows the sun over a mountain range. Its
arrows sit over the illustration, leaving a full row for the four
dots. The vertical example gives three tips for operating the carousel.
Its fixed 8 px gaps fit at 320 px but spilled 11 px beyond the preview
at 640 px with 200% CSS zoom. At this breakpoint the preview has more
padding and only 230 px of content width. Distributing the remaining
width between five 44 px targets keeps the controls inside the example.

At 320 px in English and Chinese, simulated taps in Chrome and WebKit
reached all nine points on each indicator. The center and four edge
midpoints of each circular arrow stepped once when enabled and kept
the same slide when disabled. That is 252 indicator taps, 80 enabled
arrow taps and 40 disabled arrow taps. With reduced motion, the
illustrations and all tip text fit in the slide viewport at 320 px
and at 640 px with 200% CSS zoom. The extra zoom check also revealed
a separate problem with the site header in WebKit.

Both examples fit at 320 px in English and Chinese across 36 theme
options. All 24 light and dark checks passed axe and text contrast
after changing slides at 320, 375 and 1366 px. The catalog scan found
110 previews with shared Latin strings, down from 112. Identifiers
and sample data count too. No physical devices, native WebViews or
Firefox were tested.

Run `npm run verify:example-installs -- --run carousel_basic carousel_vertical`
and repeat with `--copy`. Both modes passed under strict CSP. The
[published version check](0095-bilingual-overlay-examples.md#published-version-check)
also passed with four fresh 0.11.0 Web projects. Choose Chinese and Touch
before copying. Only the development version includes the default
spacing and SSR fix. Existing copies need to update `carousel.rs`
and recompile Tailwind.

## Delivery cost

Using the [copy measurement](0099-bilingual-choices.md#delivery-cost)
with `dxui add carousel`, swapping only the template between `a87296da`
and `9a4b809c` raised the gzip size from 3,825 to 3,839 bytes.
Button-only scoped CSS remains 4,969 bytes. The optimized M245.2
site entry grew by 4,176 bytes to 1,533,501 at gzip level 9, including
the code examples. Those examples ship only with the site.

## Follow-up for the site header

At 640 px with 200% CSS zoom on `body`, WebKit 26.5 renders a
988 px English page and a 995 px Chinese page. The language button
is off screen. The same failure on the M244 Dialog page and removing
just the header in the browser isolate it from Carousel.

In a standalone 640 px container with a 16 px font and the same
zoom, WebKit matches `40rem` and `640px` but not `40em`. Chromium
matches none of the three. Replacing the site's named container
thresholds with `em` in the served CSS restored the compact header
in both browsers. At normal size the switch from `dx/ui` to the full
name still occurs at 380 px. Keep the menu and sidebar on the same
breakpoint and include the search shortcut. Test the search, theme
and language buttons at 640 and 1024 px under zoom in both engines.
Leave the library and the example toolbar unchanged.

The new `verify:site -- --navigation --webkit-search` check failed on
the M245.2 artifact in WebKit with only 29.7% of the theme selector in
view. With the updated CSS, both engines kept all four controls visible.
Across both languages the header fit at 320, 379, 380, 640, 768 and
1024 px at normal size, and at 640, 768, 1024, 1280, 1536 and 2048 px
at 200% CSS zoom. The full brand name still appears at 380 px and
desktop navigation at 768 px with a 16 px default font.

At 640 and 1024 px under zoom, switching to Chinese, selecting dark
mode, opening and closing the catalog, and searching for `轮播` passed
in both browsers. Escape returned focus to the keyboard trigger. On
pointer activation WebKit left focus on the body before the dialog
opened and restored it there on close. This test uses CSS zoom on a
desktop browser and does not cover pinch zoom.

The final M245 entry measures 1,533,350 bytes at gzip level 9,
4,025 bytes above M244. WASM is 1,470,080 bytes, CSS 39,740
and JavaScript 23,530.
