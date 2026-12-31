# RFC 0197: Date picker focus

- Baseline `d757bbfc`, Dioxus 0.7.10
- Work in [M342](../../TODOs.md#m342-date-picker-focus)

## Evidence

In Chromium 149 at 320 × 640, enable forced colors and reduced
motion. Open each of the three calendar dialogs with Enter. The
focused day has the [Calendar outline](0196-calendar-focus.md).
Press Escape. The opener matches `:focus-visible` but has neither
outline nor shadow. Its 150 ms color transition remains active.

Type `02/29/2028`, then `02/29/2027`. Tab out and back. Only the
second date sets `aria-invalid`. Both have the same border color in
each forced palette. In Touch, Chrome 159 and WebKit 26.5 miss
three of nine points on the 44 px calendar icon and each localized
month button. The wide buttons and both text fields pass.

## Decision for this version

Give triggers, text fields and the fallback dialog focus target
a two-pixel outline. Keep the invalid border distinct even when
the browser replaces colors. Honor `--dxui-focus`, class overrides,
reduced motion and the app motion switch. Cover the button corners
within their Touch bounds. Leave native text selection alone.

Keep both features independently installable. The existing focus
scope, date parsing, application validation and popup placement
already supply the required state. This change needs no new props,
scripts or dependencies.

## Acceptance

Test each feature alone and both CLI templates. Check scoped CSS,
keyboard return, valid and invalid values, disabled controls and
Touch hits. Verify the four bilingual examples in both installation
modes, including 0.11.0. Check narrow views, both directions,
double text, 33 themes, forced palettes and motion choices. Record
size changes, CSP, hydration and optimized Pages results.

## Implementation

Both Rust class tests failed before the change. The scoped CSS
fixture and browser check also reproduced the missed corners.
Use `--dxui-focus` with a foreground fallback for the outline.
Leave two pixels between it and the border. Invalid values retain
the destructive border, with dashes in forced colors. Color changes
stop on keyboard focus, under reduced motion and under
`data-dxui-motion="off"`.

The Touch trigger's hit area extends from the padding box across
its one-pixel border. The localized month buttons have no border
and use a zero inset. Neither changes the surrounding layout.
The examples also include focus and selection classes for days
on 0.11.0. Keep these overrides until both published install modes
pass `checkDatePickerFocus` without them. The older Calendar still
has the [wheel and scrolling limitations](0196-calendar-focus.md#installation-and-verification).

## Browser results

In Chromium 149 at 1366 × 860, open each picker by keyboard and
press Escape. In both fields, type February 29 in 2028 and 2027
and Tab out and back. Sample the top of the focus indicator
against the surrounding background on the optimized site.
English and Chinese gave identical minima across 33 themes.

| Indicator | Before | After |
| --- | ---: | ---: |
| Due date, calendar icon and meeting time | 1.37:1 | 5.45:1 |
| Valid date and date-time inputs | 1.37:1 | 5.45:1 |
| Invalid date and date-time inputs | 4.98:1 | 5.45:1 |

Eleven themes had focus contrast below 3:1 on the openers and
valid fields. All now exceed that threshold. Neither page had
low-contrast text or axe findings in the sweep. In forced colors
the border also distinguishes an out-of-range meeting year from
a valid value when the app supplies `invalid`.

Chromium 149 and WebKit 26.5 each passed 792 scoped CSS focus
checks for the six parts in LTR and RTL at normal and double text.
Tab skipped both disabled triggers and both disabled fields in a
separate run. The scoped fixture tests a green `--dxui-focus`
override and both motion switches.

On optimized Pages, Chrome 159 passed 1,440 combinations and
WebKit 26.5 passed 480. Cover four examples, two languages, three
densities, 320, 375, 530, 768 and 1366 px widths, both directions
and both text sizes. Chrome also tested light and dark forced
colors. Each browser passed 384 simulated taps on the openers
and month controls at 320 and 1366 px. Wait for focus entry and
stable placement before measuring the tap coordinates.

## Cost

`dxui add date-picker` and `dxui add date-time-picker` each write
15 Rust files including `mod.rs`. Neither pulls in the other.
Installing both writes 16 files. Only the two picker files changed.
The `date-pickers` fixture in `scripts/scoped-css-verify.mjs` renders
two triggers, two inputs and two open panels in Touch with no
example overrides for focus. Compressed sizes use gzip level 9.

| Bytes | Before | After |
| --- | ---: | ---: |
| Date Picker source | 12,838 | 13,182 |
| Date Time Picker source | 18,628 | 18,997 |
| Both source installs combined | 230,451 | 231,164 |
| Sample HTML | 3,041 | 3,807 |
| Sample HTML, gzip | 747 | 806 |
| Scoped CSS with Date Picker only, gzip | 5,939 | 5,861 |
| Scoped CSS with Date Time Picker only, gzip | 5,973 | 5,894 |
| Scoped CSS with both, gzip | 5,991 | 5,894 |
| Site CSS, gzip | 49,178 | 49,231 |
| Site JS, Wasm and CSS, gzip | 1,841,218 | 1,843,061 |

The single-feature measurements render just the corresponding
three parts. Both passed the forced-colors checks independently.
Adding Date Picker to Date Time Picker reuses the same generated
utilities in this sample.

## Verification

The independent feature runs passed 29 tests with `date-picker`
and 22 with `date-time-picker`, including shared tests. All 802
workspace tests, formatting, Clippy, `npm run verify`, registry,
template parity, class merging, generated fixtures and scoped CSS
passed. All 62 interaction fixtures passed normally and under
strict CSP. Hydration, motion and both control fixtures passed.
The Pages PR run covered 117 routes in both languages at 320 and 375 px.

Run `npm run verify:example-installs -- --run date_picker_basic date_picker_input date_time_picker_calendar date_time_picker_wheel`
and repeat with `--copy`. All four local examples passed in both
modes, including native compilation, Web execution, bilingual
clipboard checks and strict CSP.

The 0.11.0 verification used the four examples
copied from the optimized site in English and Chinese. Build with
the published crate or `dxui` CLI, use strict CSP and run all 16
apps in Chromium 149 and WebKit 26.5. Each passed the focus,
validation and Touch checks. Choose the day after February 29,
2028 in the typed example and the day after October 15, 2026 in
the other two dialogs. The separate case of choosing the same
day again after an invalid edit is tracked in the
[M343 candidate](../roadmap.md#next-candidate-for-m343).

The build reported the existing dx 0.7.12 and Dioxus 0.7.10
mismatch and Rust's future compatibility warning for `block` 0.1.6.
Touch and forced colors were emulated. Native WebViews, physical
devices and screen readers remain untested.
