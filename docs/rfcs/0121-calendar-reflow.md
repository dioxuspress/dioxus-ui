# RFC 0121: Calendar reflow

- Baseline `24012dbd`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M266](../../TODOs.md#m266-calendar-reflow)

## Reproduction

Open Calendar at 320 px in Touch. In the first October 2026 grid,
measure each visible day number with a text range, excluding the
screen reader prefix. At 100% all pairs are separate. At 200% each
cell is 15.4 px wide and 23 adjacent pairs overlap in both languages
in Chrome 159 and WebKit 26.5. The preview has 206 px to share.
The date wheel needs 466 px. The two documents reach 523 px for
Calendar and 473 px for Date Time Picker.

A trial with a scrollable grid keeps the headings and days together.
In Chrome, press End on October 15 then press Left three times.
Focus reaches the 14th with 21 px of the cell still hidden. Home
can leave 33 px hidden. Native focus alone misses partially visible
dates. Positioning the grid also keeps absolute screen reader
prefixes inside the scroll area.

## Decisions for this version

1. Keep seven columns and the existing day size where there is room.
   Wrap the caption or the native selects before they crowd each other.
   Give the week a minimum width in rem and let only the grid scroll
   horizontally when needed. Leave space for the focus ring. Reveal
   the focused date at the nearest edge using the mounted element,
   including when entering the grid. Keep app updates from moving
   focus. Cover both examples and all three picker dialogs.
2. Let date and time groups shrink inside a bounded parent. Reserve
   space for four digits in the year. Keep each date and each time
   together and preserve the colon separators. Let the examples
   shrink with the controls. Retain the existing typography, surface
   colors, selection line, motion preferences and component APIs.

The experiment fits three date columns in 206 px with 80 px for
the year and 50 px each for month and day. Use CSS for these sizes.
Revisit runtime measurement only if the text range checks fail for
supported labels with `npm run verify:site -- --webkit-search`.

## Acceptance

Check normal and enlarged text at 320 px in both languages. Test
full day visibility on focus, column alignment, number collisions,
selection and Escape. Verify wheel labels and selected rows inside
their columns, group boundaries, dialog and document width. Keep
the [wheel alignment tests](0120-wheel-selection.md). Check the
crate and CLI copy, standalone examples, CSP and optimized Pages.
Separate findings for published 0.11.0 from this local change.
