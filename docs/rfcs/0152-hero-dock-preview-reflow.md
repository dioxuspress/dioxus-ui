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

## Phone Dock results

With the old Pages build, `checkPhoneDock` reported Profile
outside the frame before the first focus move. With the in-flow
grid, all four buttons fit in one row at 320 px with normal
text. At double text the frame has two rows of two. The selected
item and status use the same index when the language changes.

At 320, 375, 480, 767, 768 and 1366 px with both text sizes,
both languages and both writing directions, Chrome 159 and
WebKit 26.5 each passed 48 layouts, 1,728 points from `hitGrid`
and 192 center taps. Tab and Enter reached Profile. The English
page passed the 33 preset contrast and axe checks in Chromium.

Run `npm run verify:example-installs -- --run dock_phone` and
repeat with `--copy`. Both modes verified both clipboard
languages. Both Chinese apps passed the narrow layout and
keyboard checks in Chromium 149 and WebKit 26.5 under strict CSP.

Use the local CLI to compare the two selections in 206 and
700 px columns in LTR and RTL, with forced colors on and off.
The full scan, scoped scan and source copy produced the same
computed styles at 19,334, 4,136 and 3,971 CSS bytes respectively
at gzip level 9. Omitting `dock.rs` from the scoped scan changed
both the layout and colors. The source copy added no other
component.

With the published 0.11.0 CLI and crate, all four combinations
of language and installation mode also passed in both browsers.
