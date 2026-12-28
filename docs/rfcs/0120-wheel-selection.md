# RFC 0120: Wheel selection

- Baseline `519d2fa9`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M265](../../TODOs.md#m265-wheel-selection)

## Reproduction

Use the second Calendar example at 320 px. Set the root text size
to 200%. On October 15, 2026 the selected year is 1,072 px below
the center line. Press ArrowDown. The selected option is 2027 but
the visible rows say 2007 through 2013. Both Chrome 159 and
WebKit 26.5 reproduce it. In DateTimeWheel the selected minute is
880 px below the line. At 100% all eleven columns line up.

The shared `CalendarWheelColumn` translates the stack by a fixed
80 px minus 32 px per row. The actual row height follows `h-8`.
Changing the Tailwind spacing to 5 px moves the initial calendar
year 268 px off center. Overriding column height to 152 px moves
every wheel 20 px. A second probe finds a 150 ms transform
transition after ArrowDown even with reduced motion or a local
motion opt-out.

## Plan

1. Anchor the stack at half the column height. For row index `i`
   out of `n` equal rows, move it up by `(i + 0.5) / n` of its own
   height. CSS resolves both percentages against the live dimensions
   on resize, including before hydration. Keep the existing clamping
   and handle an empty list without division by zero. Keep the
   transition when enabled and respect both motion preferences.
2. Check the shared column in CalendarWheel, DateTimeWheel and
   TimePicker. Cover keyboard changes, drag release, a leap day,
   custom spacing, column height and text size. Check the source
   template, both Web installs and optimized site. Preserve the
   existing gesture thresholds and component signatures.

A temporary browser experiment with this translation aligned all
eleven columns in both engines across all four cases. The columns
already give every option the same height. Revisit measuring rows
only if the geometry test in `npm run verify:site -- --webkit-search`
fails with a supported layout. No DOM measurements or new
dependencies are needed for the current version.

Horizontal layout of the month grid and wheel groups is a separate
issue. At double text size, seven days share just 206 px before
padding. Centering the selected value alone cannot give each day
a full touch target.

## Results

At double size, pressing ArrowDown in the year column now places
2027 under the center line in both examples. Previously the center
showed 2010 in Calendar and 2025 in DateTimePicker, even as the
status underneath reported 2027. At normal size the rows are unchanged.

The two inline examples have eleven visible columns. Use the
accessible listboxes to exclude the closed popup's two hidden
columns. Open that popup separately to check hours and minutes.
In Chrome 159 and WebKit 26.5 each browser passed 462 alignment
measurements and 84 keyboard changes. The cases cover both languages,
three motion settings and seven combinations of text size, spacing
and height, including fractional spacing. The selected center stayed
within half a CSS pixel. The default 150 ms transition ran when
motion was allowed. With the transition paused at 70 ms, enabling
either opt-out canceled it and centered the new value immediately.

In each browser, select January 31, 2028. Move a month and a year
forward. Check February 29 and then February 28. Drag the year up
two steps, release and tap the next row. The result stayed on
February 28, 2032 at both text sizes. The popup columns centered
after changing minutes in both languages and at both text sizes.

The optimized site CSS, JS and WASM together grew by 571 bytes
at gzip level 9, including the calendar reference update.
This fix requires the updated component or source copy. The
published 0.11.0 still uses pixel offsets. The [next layout
check](../roadmap.md#next-candidate-for-m266) tracks the narrow grid.

The local crate and copied source apps passed the double text
checks under strict CSP. Optimized Pages passed the navigation
suite and eight axe and contrast checks on the two affected pages.
Native WebViews, physical devices, Firefox and screen readers remain
untested.
