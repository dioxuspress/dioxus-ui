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
