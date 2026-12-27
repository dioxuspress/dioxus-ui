# RFC 0102: Joined Controls

- Baseline: `9f32dc10`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work: [M247](../../TODOs.md#m247-joined-controls)

## Findings

At 320 px, choose Touch on Join. In Chrome and WebKit the two numeric
buttons are each 44 px wide. Their left edges are at 107.625 and
150.625 px. Click 20 px to the right of the center of page 1 and it
gets the event. At 21 px page 2 receives it. The same negative margin
stacks 48 px vertical items at 47 px intervals. The search and filter
fields are 44 px tall next to 48 px actions.

Neither Search nor the page buttons update anything. The vertical
filter only stores text. On the related Button Group page, alignment
changes have no effect on the seeded undo stack. Clear is always disabled.

## Decisions for this version

1. First check the actual selection between two clickable 44 px items
   in each direction with `npm run verify:controls`. If an edge press
   changes the wrong selection, use a single inner border as in attached
   Button Group. Keep native focus order, outer radii and caller classes.
   Avoid a density dependency in Join. The layout defect also affects
   fixed sizes outside Touch. Keep the public API and feature set.
2. Make both Join examples bilingual. Submit a local search by Enter or
   button, paginate results and expose the current page. Support an empty
   result and recovery. Filter the selected section immediately and clear
   back to the field. Align the field and button. Keep draft, results,
   page and section across language changes. Test borders and presses
   with the published styles too.
3. Connect Button Group alignment, preview, Undo, Redo and Clear history.
   Preserve the current alignment on clear. A new choice after Undo
   discards the redo branch. Repeating the current choice adds no step.
   Keep history in the bilingual example, independent of the library.

## Acceptance

Check the crate and copied template in strict CSP, including keyboard
focus and actual edge presses. Exercise EN and ZH at 320 px in Chromium
and WebKit. Run `verify:example-installs --run` in both modes and build
the recipes against published 0.11.0. Check optimized size, themes,
contrast, clipping and state after switching languages. No release.

## Attached Button Group in right-to-left layouts

At `b77f83d5`, set `dir="rtl"` on the horizontal group at 320 px.
Chrome and WebKit place the first button on the right. Its outer right
radius is 0 px and its inner left radius is 6 px. The last button has
no left border. In left-to-right layout the outer corners are 6 px
and both outside edges are 1 px.

For M247.4, use logical start and end on attached horizontal groups as
on Join. Check the rendered borders and radii in both directions. Keep
vertical and detached classes unchanged. Existing 0.11.0 applications
need the newer styles for right-to-left groups.
