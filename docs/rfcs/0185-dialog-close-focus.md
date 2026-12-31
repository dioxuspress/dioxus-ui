# RFC 0185: Dialog close focus and layout

- Baseline `7d3155e3`, Dioxus 0.7.10
- Work in [M330](../../TODOs.md#m330-dialog-close-focus)

## Evidence

Open Rename project with Enter. Tab from the field to Save and
then Close. In Chromium 149 forced colors, Close has no outline
or shadow and stays at 70% opacity. At the default density the
target measures 9.77 × 24 px.

At 320 × 568 with Touch and 200% text, Close covers the last 30 px
of the Chinese title. In Share preview it covers part of the Public
badge. The English rename panel extends 23 px beyond each end of
the viewport. At 100% text Chrome and WebKit both miss all four
corners of each 44 px target in the Acid theme.

## Decision for this version

Give the header and a direct Close button separate grid cells. Size
the second column from the button so text labels also fit. Preserve
the document order and leave custom headers and dialogs without
Close in control of their layout. Wrap the share header and keep
the URL usable. Restore a visible focus indicator and cap rounding
in Touch. Keep the panel within the viewport and scroll its content.
Check fixed descendants before changing overflow. The Popover inside
Settings uses viewport coordinates.

Retain the existing API, features, Escape behavior, motion preferences
and source dependencies. CSS handles the header without measuring it.

The first implementation kept the shared focus script unchanged.
WebKit 26.5 then left only 11 px of the read-only field visible
when Tab wrapped from Close in Share at 320 × 375. Scroll padding
from 0 to 120 px, scroll margins and disabling the transition
all failed. Revealing the target with `scrollIntoView` worked.
Apply this only when wrapping in an overflowing modal that locks
page scrolling. Preserve normal Tab navigation, initial focus and
the non-modal date pickers.

## Acceptance

Exercise all three examples in both languages and directions at
normal and double text sizes. Verify Tab order, focus return, the
share badge, Touch hit testing, both installs, nested layers and
the scoped stylesheet. Record contrast, costs and the browser and
workspace checks here.

## Checks and cost

Both new Rust tests failed on the baseline. The scoped test caught
the title overlap, the browser test caught the overflowing panel
and the runtime test found only 40% of the nested Popover in the
viewport. Auto margins now center the panel without changing the
containing block for fixed descendants. Top-aligned search panels
use `bottom-auto` to keep their explicit top offset.

The grid reserves a column only for a direct Close. The first child
can be a title or a header with a badge. Subsequent elements span
both columns. In a first pass the button set its own row and column.
This added an unexpected column in a custom grid. A regression test
now moves the button into a single-column header. The panel applies
placement only to its direct child.

At 320 px and 200% text the Chinese title needs 180 px. A 1 rem gap
left only 166 px and put the last character on a line by itself.
The 0.5 rem column gap leaves 182 px. The vertical gap stays at 1 rem.
The share field and Copy can move onto separate lines. In Touch a
2 px radius cap keeps the corners of the 44 px target clickable.
At a 4 px radius one corner still missed in both Chrome and WebKit.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS for `dialog` alone | 4,551 | 5,051 |
| Broad CSS for the same fixture | 18,909 | 19,112 |
| Optimized site CSS | 47,348 | 47,536 |
| Optimized site CSS, JS and Wasm | 1,828,194 | 1,829,366 |

These are bytes at gzip level 9. The single-feature check covers
four SSR elements, title clearance, a full-width description, the
panel outline, Close, the foreground fallback and a custom focus color.

With no registry changes, `dxui add dialog` still writes 15 Rust
files including the module declarations. The total grew from 156,538
to 157,709 uncompressed bytes. Only `dialog.rs` (7,570 to 8,395)
and `modal_focus.rs` (6,832 to 7,178) changed. Refresh these two
files and regenerate Tailwind CSS for existing source copies.
No Button component, new feature or runtime dependency is required.

## Browser results

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 144 | 288 | 144 |
| Chrome 159 | 144 | 288 | 144 |
| WebKit 26.5 | 144 | — | 48 |

The 1,008 keyboard cases covered Rename, Share and Review in both
languages and directions, 320 and 1366 px widths, 100% and 200% text
and all three densities. Close gets focus first in Review. In Rename
and Share the field still comes first. Tab moves to the action, then
Close, then back to the field. Shift+Tab returns to Close. Enter
and Escape restore focus to the opener. With default text, Close
now measures 32 × 32 px in Rename, or 44 × 44 px in Touch.

Chrome and WebKit also tested text labels in place of the icon.
At 320 px, `Cancel`, `Keep editing`, `关闭窗口` and `Weiterbearbeiten`
left room for a longer title without horizontal overflow in either
direction at both text sizes.

In Touch at 200% text, Chrome and WebKit each checked 440 focus
positions in Rename and Share across 22 heights from 320 to 844 px.
After scrolling settled, the top and bottom edges of each focused
control and its indicator were inside the panel. In a separate check
both engines tapped all four corners of Close in Rename across the
33 presets. All 264 simulated taps closed the dialog and restored
focus to the trigger.

In Chromium we sampled the middle of the top edge of the focus ring
against the panel after theme changes settled. In the baseline, 17
of 33 presets fell below 3:1. Pastel rose from 1.25:1 to 18.10:1.
The new minimum was 5.45:1 (Valentine). All 33 presets passed axe
and text contrast checks with Rename open in both languages. Check
custom values of `--dxui-focus` against the application background.

The 788 workspace tests, Clippy, `npm run verify`, registry and
template checks, generated fixtures, class merging and hydration
passed. Both install modes passed native, Wasm and bilingual
clipboard checks under strict CSP for all three examples and the
Command dialog. All 62 runtime fixtures passed with and without
strict CSP, including the nested Popover. The motion checks passed
in Chromium and WebKit. The Pages build served 117 routes and the 404 page.
The PR run with WebKit search passed in both languages at 320 and
375 px.

The build still reports dx 0.7.12 with Dioxus 0.7.10 and a future
Rust compatibility warning for `block` 0.1.6. Physical touchscreens,
system high contrast settings, screen readers and native WebViews
remain untested.
