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
