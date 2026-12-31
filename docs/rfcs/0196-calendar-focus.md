# RFC 0196: Calendar focus

- Baseline `f44a68a2`, Dioxus 0.7.10
- Work in [M341](../../TODOs.md#m341-calendar-focus)

## Evidence

At 320 × 640 on Calendar in Chromium 149, enable forced colors and
reduced motion. Press ArrowRight on October 15. The 16th receives
focus but both dates look ordinary. The day still transitions for
150 ms. Tab from year to month in the wheel. Both the focused day
and column have no outline or shadow in either forced palette.

At this width in Touch, Chrome 159 and WebKit 26.5 miss three of
nine points on the 44 px month button. The year select measures
44 px in Chrome and 32 px in WebKit. At double text, Home and End
leave 2 px between the outermost day and the grid edge in LTR and
RTL. The [widest number](0121-calendar-reflow.md#month-results)
needs 34.33 px of its 36 px column.

## Decision for this version

Use the existing grid padding for a two-pixel outline around the
day. Keep it clear of the number, including when the selected day
is also focused. Provide an independent selection cue in forced
colors. Cover the navigation buttons, native selects and shared
wheel column. Allow `--dxui-focus` and caller classes. Respect both
motion preferences. Keep Touch hits within each control's bounds.

Preserve the controlled state, date arithmetic, roving Tab stop,
scroll behavior and wheel geometry. The primitives already report
the correct dates and focus. No new state, features or dependencies
are needed. Test the shared controls in picker dialogs too. Changes
to the picker openers are outside this fix.

## Acceptance

Test the isolated feature, CLI template and scoped stylesheet. Check
focus with and without selection, across month boundaries and on
wheel changes. Verify both languages, densities, directions, 100%
and 200% text, 33 themes, forced palettes and motion preferences.
Run the two Calendar examples in both installation modes, including
published 0.11.0. Record size changes, CSP, hydration and optimized
Pages results.

## Implementation

The baseline failed the Rust class assertions, the nine-point
Touch test and the browser check. Navigation buttons, days, native
selects and wheel columns now share a two-pixel outline. It takes
`--dxui-focus` or the foreground of the surface around the control.
The date's own text color can match that surface when selected.
An inset pixel of the background separates a focused selection
from the outline. Forced colors can drop that inset shadow safely.

A forced-colors-only underline left the ordinary selection fill
below 3:1 against the grid in 11 themes. A short bar now uses the
date's text color on top of the fill and `ButtonText` in forced
colors. Selected and range cells keep their own text colors on
another month's grid. Other outside dates stay muted.

The first Touch fix missed three corners on today's date. Its
1 px border puts the absolute positioning origin inside the
button. Extend the hit area by that pixel only on today's date.
Use an explicit Touch height for native selects in WebKit. Leave
each date within its column, including when it is narrower than
44 px. The existing 2 px grid padding keeps the outline visible
at both scroll limits.

## Browser results

In Chromium 149 at 1366 × 860, sample the top edge of each focused
control against the calendar background. Compare the middle of the
selection bar to the fill. Use October 15 and 16 on the month grid,
then Tab between native selects and between wheels. The minima
across 33 themes were identical in English and Chinese.

| Indicator | Before | After |
| --- | ---: | ---: |
| Next month button | 4.68:1 | 5.45:1 |
| Selected date focus | 1.37:1 | 5.45:1 |
| Adjacent date focus | 1.37:1 | 5.45:1 |
| Month select focus | 1.37:1 | 5.45:1 |
| Month wheel focus | 1.37:1 | 5.45:1 |
| Selection bar | Absent | 4.52:1 |

The Calendar page had no low-contrast text or axe findings in the
theme sweep. On the isolated scoped stylesheet, Chromium 149 and
WebKit 26.5 each passed 660 keyboard checks covering five controls,
33 themes, LTR and RTL, normal and double text.

Chrome 159 passed 720 combinations on optimized Pages and WebKit
26.5 passed 240. Test both examples and languages, three densities,
320, 375, 530, 768 and 1366 px widths, both text sizes and directions.
Chrome repeats the matrix in light and dark forced colors. Both
engines passed the narrow grid check in the three picker dialogs
and both inline examples. Each passed 384 simulated taps on the
month buttons and date corners at 320 and 1366 px. In both engines,
day, select and wheel transitions stopped under reduced motion
and `data-dxui-motion="off"`, then resumed when enabled.

## Cost

`dxui add calendar` writes the same seven Rust files including
`mod.rs`. Only `calendar.rs` changed. The scoped CSS sample in
`scripts/scoped-css-verify.mjs` renders a Touch header, three
dates and a two-option wheel column. A second SSR measurement
uses October 2026, two navigation buttons, seven weekday headings
and 42 Touch days with the 15th selected. Both render the component
defaults without the example's compatibility classes. Compressed
sizes use gzip level 9.

| Bytes | Before | After |
| --- | ---: | ---: |
| Calendar source | 22,958 | 24,130 |
| Sample HTML | 3,916 | 5,071 |
| Sample HTML, gzip | 1,014 | 1,131 |
| Month HTML | 23,573 | 32,185 |
| Month HTML, gzip | 1,142 | 1,360 |
| Scoped Calendar CSS, gzip | 5,187 | 5,404 |
| Site CSS, gzip | 49,027 | 49,178 |
| Site JS, Wasm and CSS, gzip | 1,839,991 | 1,841,218 |

The 42 repeated day class lists add 8,612 bytes to the raw month
and 218 bytes after compression. Keeping styles on the controls
preserves standalone days and per-day class overrides.

## Installation and verification

Run `npm run verify:example-installs -- --run calendar_month calendar_wheel date_picker_basic date_picker_input date_time_picker_calendar date_time_picker_wheel`
and repeat with `--copy`. All six local examples passed native and
Web checks in both modes, including bilingual clipboard contents
and strict CSP. The two Calendar examples supply the
focus, selection, motion and Touch classes for 0.11.0. Remove
the compatibility classes when both published installation paths
pass the same checks with component defaults. The published wheel
still assumes fixed row heights and the published grid lacks
[automatic edge scrolling](0121-calendar-reflow.md).

Copy the two examples and their entry points from the optimized
site in both languages. With the published 0.11.0 crate and CLI,
all eight standalone apps passed keyboard, Touch geometry and
strict CSP checks in Chromium 149 and WebKit 26.5. Check October
15 and 16, then select November with the month wheel. The wheel
stops transitioning when motion is disabled on its ancestor.

All nine isolated Calendar tests and 802 workspace tests passed.
Formatting, Clippy, `npm run verify`, template parity, registry,
generated fixtures, scoped CSS, class merging and the crate and
copy control fixtures passed. The optimized Pages build passed
static and mounted route checks. All 117 routes fit at 320 and
375 px in English and Chinese. The PR run includes both themes
on Home, Dialog, Data Table and Dashboard. Hydration and all
62 interaction fixtures passed, including the strict CSP run.
The motion suite passed in Chromium and WebKit.

The build reported the existing dx 0.7.12 and Dioxus 0.7.10
mismatch and Rust's future compatibility warning for `block` 0.1.6.
Touch and forced colors were emulated. Native WebViews, physical
devices and screen readers remain untested.
