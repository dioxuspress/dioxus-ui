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

## Wheels and scroll position

The narrow check first failed at 150%. At 200% capping the gaps
and padding left 80 px for the four-digit year and 50 px for each
of the two-digit columns. The meeting example keeps the hours and
minutes together, and the standalone time keeps both colons and
the seconds. The width survey of all 102 pages in English and
Chinese found changes only on Calendar and Date Time Picker in
both engines. See the [remaining pages](../roadmap.md#recheck-at-double-text-size).

An additional WebKit 26.5 test revealed a jump. At 320 × 720 with
200% text, center the year wheel below the second grid. Drag up
53 px, release and tap the row below the new year. The document
moved 384 px during the drag. The next tap hit installation text.
Pressing ArrowDown on the year reproduced the jump ten times in
ten trials, even without a pointer. Disabling scroll anchoring on
the grid still produced six jumps.

Replacing keyed dates briefly empties six rows of 64 px each.
Giving the rows their usual minimum height prevented all ten
jumps in a trial. Use `min-h-8` in Compact and Default, and
`min-h-11` in Touch. A caller changing the day height can set
the row minimum too. Keep scroll anchoring enabled.

## Initial dialog position

At 320 px with double text, watch `documentElement.scrollWidth`
on each animation frame while opening the typed date dialog.
Chrome and WebKit each recorded one 361 px frame on every one
of eight opens. The panel was still in normal flow before the
placement script ran. At 100% the document stayed at 320 px.
Starting both picker panels at the 8 px viewport inset kept every
frame at 320 px in the trial. The placement script then sets the
final coordinates relative to the trigger.

## Verification

At 320 px, use both languages and three densities. Change the root
size from 16 through 32 px in 4 px increments. Check the two inline
calendars and three dialogs after placement. In each browser that
covers 150 grids, 6,300 days, 5,400 adjacent pairs and 390 wheel
column measurements. Chrome 159 and WebKit 26.5 found no collisions
or clipped numbers. In the optimized build, WebKit reported zero
vertical movement on all ten year changes. Dragging and tapping
after February 29, 2028 reached February 28, 2032 in both engines
at normal and double size.

Both local installation modes passed the six standalone Web
examples. The same examples also ran with the published crate and
CLI 0.11.0 under strict CSP at normal size. The published packages
still use the earlier layouts and wheel offsets. Refresh the
affected source files and rebuild Tailwind for these changes.

With the initial inset in place, repeat eight opens of each of the
three dialogs at 100% and 200% in each engine. All frames sampled
during those 96 opens stayed at 320 px. The three pages passed
twelve axe and contrast checks across both languages and themes.
The optimized site CSS, JS and WASM together grew by 1,904 bytes
at gzip level 9, including the example and reference updates.
This measures the documentation site. There are no new dependencies
or feature requirements. Physical devices, native WebViews, Firefox
and screen readers remain untested.
