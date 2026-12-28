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

## Month results

The 10rem trial fit only six days inside the date dialogs. The
widest two-digit number at 200% is 34.33 px and the widest heading
is 34.41 px. Seven 1.125rem tracks with six 4 px gaps need 276 px.
Capping padding at 12 px leaves exactly that much room in the
bordered date calendars and 278 px in the meeting calendar.
All three show seven days at 320 px, even with double text. In
the narrower inline previews the scroll area follows the focused
day. The page and caption stay in place horizontally.

The first acceptance run failed on all 23 overlapping pairs.
A separate check caught a 40 px Touch trigger after allowing
the meeting time to wrap. Keeping the density minimum restored
44 px. Both browsers now pass all five grids in both languages
with normal and enlarged text, including movement to both edges
and Escape in each dialog. The control fixtures passed in both
installation modes under strict CSP.
