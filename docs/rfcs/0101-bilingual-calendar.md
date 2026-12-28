# RFC 0101: Bilingual Calendar

- Baseline: `2f8e68b8`, Dioxus 0.7.10 and published 0.11.0 Web installs
- Work: [M246](../../TODOs.md#m246-bilingual-calendar)

## Findings

At 320 px, choose Touch in the first Calendar example. October 13
is 44 px wide but October 14 starts 34.28 px after it. Click 21 px
to the right of the center of the 13th and the 14th receives the
click. The wheel example has the same grid. Open the two Date Picker
popovers and the Date Time Picker popover. The steps between centers
there are 39 to 42 px. All five grids have overlapping dates in
Chrome and WebKit.

Click the 13th in the month example and press Right on it. The 16th
gets focus because the app still uses the 15th. In all five grids,
click Next. The grid now has zero Tab stops. Scrolling the month wheel
by 35 px on its own moves the selection to November 15 in both engines.

## Decisions for this version

1. In the crate and CLI copy, align weekday labels with dates and bound
   each button by its column. At a 16 px root size the default Touch
   layout needs 358 px for the border, padding, six gaps and seven 44 px
   days. Below that width retain 44 px height and allow narrower columns
   as a specific exception to [RFC 0078](0078-touch-density.md). At
   262 px a browser experiment gave seven 30.28 px buttons with 4 px
   gaps and no overflow. Keep all seven days visible together and let
   callers override sizes. Give native calendar selects the Touch floor.
2. Derive the month from one focus date in both Calendar examples.
   Keep selection independent while browsing. Use the date helpers for
   month ends. Localize headings, weekdays, month controls, wheel names
   and selection feedback. Check the wheel separately, including a leap
   day and a year change. No new date library or shared controller.
3. Apply the same invariant inside both Date Picker panels. Test the
   empty trigger, typed input, keyboard selection, dismissal and reopening.
4. Apply it to the meeting picker and localize its companion wheels.
   Verify time changes, reset and date changes independently. Preserve
   the selected date and time across language changes.

Keep the examples standalone. Published 0.11.0 has fixed English names
on CalendarNavButton. Use named native controls in CalendarNav where
needed and include the narrow sizing in the copied examples. Keep the
existing public API. Revisit wheel event handling if an isolated mouse
wheel, pointer or keyboard test produces an incorrect value.

## Acceptance

Run `npm run verify:controls` with the crate and a fresh CLI copy.
Check narrow and full-size rows and explicit overrides. In
`npm run verify:site`, verify one grid Tab stop, real focus across a
month boundary, selection at the edges of a day and state after a
language change. Repeat in WebKit. Exercise both installation modes with
`verify:example-installs --run` and published Web consumers. Check
contrast, strict CSP and optimized site size. No release is part of M246.

## A pending key move can reach another grid

On the M245 site press Home from October 15 in the first Calendar.
Focus moves to Sunday, October 11. Move to the second example's month
wheel and press Down. The wheel keeps focus. Repeat with an extra Home
while already on Sunday. In Chrome and WebKit, Down now moves DOM focus
to the 15th of the new month in the second grid. The process-wide
pending flag survived a key that left the date unchanged.

M246.1a scopes the request to the grid. CalendarDay outside CalendarGrid
still needs a shared fallback in its own app. Consume a request after
the key even when no date changes. Check the no-op case within a grid
and between grids. Also check moves that reuse a button and moves that
mount a new month. Dismissed, unmounted grids must leave no pending
request in another picker.

## Wheel release can undo a drag

In the second Calendar example, use Home on the month wheel. Drag
the middle of January upward by 53 px. In Chromium and WebKit the
month changes to March, then returns to January on release. A click
on the option under the original press follows the drag. A 30 px
mouse wheel event on its own advances one month and keeps that value.

M246.2a prevents the click after a drag from choosing a second value.
Keep ordinary clicks and key presses working. End tracking when the
pointer exits or cancels, and leave horizontal pans and pinch zoom
available while handling vertical swipes. The column is also used
for times. Check both the selected option and its consumer.

## Short date dialogs

In the M246.4 meeting example at 320 × 568, the open Touch panel ends
at 705 px in Chromium and 693 px in WebKit. Clicking Reset times out.
At 320 px height the plain date panel also ends outside the viewport
at 412 px. Use the same 8 px clearance as the placement code on each
edge. Give both content components a maximum height and internal
scrolling, with explicit class overrides. Bound the width by the same
inset. Include those classes in the recipes for published 0.11.0.
Check the short layout and a real pointer click after scrolling.

At 320 × 740 the input trigger initially places its dialog at x=21
with a width of 299 px. When the page scrolls during a WebKit edge
tap it moves to x=8 with a width of 304 px. Both pointer events hit
October 17, yet no click follows. Setting the width to max-content
with the same viewport limit gave x=8 and 304 px from the first frame.
Test the 8 px inset on both sides of the positioned dialog.

## Date and time belong on separate rows when space is short

At 320 px the full wheel puts the minute column 196 px below the hour
and leaves a colon at the end of the first row. Keep year, month and
day together, and group hours, minutes and optional seconds. Let the
two groups wrap at their natural widths. In the 0.11.0 recipe give
the old separator a full row to break between the groups. Verify the
actual column positions as well as overall page width.

## Checking a missing helper

The scoped CSS negative test removed the density source and expected
Swap to lose its 44 px minimum height. Calendar also supplies
`min-h-11` now, so the test failed even with a correct scoped scan.
Keep the real Swap size check. In the temporary vendor copy, add a
unique height utility only to the density helper and measure it in a
probe before and after excluding that source. A broad scan or a
missing source must fail one side of the test.

## Results

Chrome and WebKit passed 1,260 simulated taps on the optimized site.
For each language and width (320, 375 and 640 px), tap the left edge,
center and right edge of October 11 through 17 in all five Touch grids.
Check both the hit target and the selected date. Reopen the two date
dialogs after each choice and check focus. The date dialogs also fit at
320 × 320. Reset and Done were reachable at 320 × 568. The meeting
example restored 14:30 after a change to 14:35 and a language switch.

The six examples passed 432 layout checks across both languages and
36 theme choices. The three pages passed 30 accessibility and contrast
checks in light and dark modes, including open panels and keyboard
navigation across months. The year range check rejected 2040 and
allowed a new choice after clearing the input. The controls builds,
59 strict CSP fixtures, motion checks and fullstack hydration passed.
Physical devices and native WebViews remain untested.

Run the following command again with `--copy` before `--run` to test
the second install mode.

```sh
npm run verify:example-installs -- --run calendar_month calendar_wheel date_picker_basic date_picker_input date_time_picker_calendar date_time_picker_wheel
```

All twelve local apps passed. Following the
[published version check](0095-bilingual-overlay-examples.md#published-version-check),
we also built and ran the six Chinese recipes in both modes with 0.11.0
under strict CSP. The recipes include the sizing changes. The focus
and drag fixes require the updated Calendar implementation. Existing
copies need the affected source files and a Tailwind rebuild. Review
direct child selectors on `DateTimeWheel` because the columns now sit
in two groups.

At gzip level 9 the site assets grew from 1,533,350 to 1,545,249 bytes
(+11,899 bytes, 0.78%). The final total includes 1,481,856 bytes of
WASM, 39,864 of CSS and 23,529 of JavaScript. In a fresh project created
with `dxui init --copy` and `dxui add calendar`, minified CSS grew from
4,338 to 4,443 bytes (+105). The scoped Button check stayed at 4,969
bytes.
