# RFC 0152: Hero and Dock preview reflow

- Baseline: `9eee64ad`, Dioxus 0.7.10 and published 0.11.0
- Work: [M297](../../TODOs.md#m297-hero-and-dock-preview-reflow)

## Evidence

On the optimized site at 320 by 560 px, open `/components/hero?lang=en`
and `/components/dock?lang=en`. Set the root font size to 200%.
Chrome 159 and WebKit 26.5 reproduced the
[clipped controls](0151-sidebar-preview-reflow.md#inner-clipping-survey).
The three Hero grids exceed their columns by 116, 149 and 167 px.
At normal text the split example still puts a 72 px label inside
55 px. The phone frame gives four Dock items 204 px for 264 px
of labels at double text. Scrolling an element into view before
measuring it can hide the initial failure.

In both engines a zero minimum grid track, proportional padding
and wrapping contained the Hero controls. The sign-in labels
still needed room above and below the glyphs. A two-column Dock
gave each target 102 by 128 px. The Carousel track also exceeds
its frame by design. Its visible controls fit.

## Decisions for this version

1. Keep all four labels visible. Use the phone frame width and
   text size to choose two or four columns in the in-flow Dock.
   Keep the current destination on language changes. The fixed
   Dock has different constraints including page clearance for
   the home indicator. Leave its positioning and height alone.
2. Size Hero content from the available column. Let the visual
   and card stack when needed. Replace the inert navigation
   buttons with links styled by `button_class`. Give the form
   native keyboard submission, local feedback and explicit demo
   copy. Do not send, retain in application state or echo a password.
   Keep the dependencies of each example unchanged.

Both experiments used existing public overrides. Revisit shared
styles if the same bounds checks fail on these standalone recipes
with the current crate or CLI after fitting the example content.

## Acceptance

Run `npm run verify:site -- --navigation` and both modes of
`npm run verify:example-installs -- --run`. Measure text and
control bounds before scrolling. Check Tab order, touch targets,
language changes, the active destination and a long email after
submission. Repeat in both engines in English and Chinese with
normal and double text, narrow and desktop widths and supported
densities. Compare both installation paths with 0.11.0.
