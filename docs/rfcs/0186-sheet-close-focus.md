# RFC 0186: Sheet close focus and layout

- Baseline `6f3e7a77`, Dioxus 0.7.10
- Work in [M331](../../TODOs.md#m331-sheet-close-focus)

## Evidence

Open any side with Enter and Tab from Done to Close. Chromium 149
in forced colors shows no outline or shadow. The 9.77 × 24 px
button stays at 70% opacity. In ordinary colors the ring falls
below 3:1 in 17 of 33 presets, down to 1.25:1 in Pastel. In Acid,
Chrome and WebKit miss all four corners of both 44 px Touch buttons.

At 320 × 568 with Touch and 200% text the right panel has 239 px
of usable width and scrolls to 342 px. Close covers the end of
“Panel position”. The bottom panel starts above the viewport.
The last actions in Filters extend below the screen while page
scrolling is locked.

## Decision for this version

Put a direct Close and the first heading in separate grid cells,
leaving the description and form the full width. Keep the button
last in source order and support inline placement in custom layouts.
Preserve the physical side when text direction changes. Limit the
panel height, wrap long tokens and scroll inside the panel.
Use the focus token with a foreground fallback and a forced-color
outline. Keep the Touch target clickable at its corners.

The current transition changes opacity and display. Keep its timing,
both motion opt-outs, the focus scope, public API and feature graph.
Use CSS for layout without adding a script or measuring the heading.

## Acceptance

Check all four sides and the filter form with both languages and
directions, ordinary and double text, keyboard and Touch. Verify
focus return, standalone installs, scoped CSS, hydration, motion
and the Pages build. Record browser results and size changes here.

## Checks and cost

The two new Rust tests failed on the baseline. The scoped browser
test caught the collision with the title. At 320 × 375 the first
keyboard check found Done outside the visible panel.

The grid applies only to a direct Close. Its display rule uses
`:where` so an explicit flex layout still wins. A nested Close stays
in its header or footer. Place the title and description directly in
the panel for a full-width description. The scoped test exercises
these placements, the panel outline and the focus ring with both the
foreground fallback and an explicit `--dxui-focus`.

In the first pass, the 240 px side panel left 103 px for a title
at 200% text. “Filter catalog” broke before the final letter.
The two demos now request at least 9 rem, limited to the viewport.
At 320 px with double text this gives the title 151 px. Both headings
fit in two lines. A word break before `::` keeps the code readable.
The component's width presets are unchanged.

At ordinary text size the 24 px switch tracks had a 12 px gap.
In Chrome and WebKit the next switch intercepted the bottom three
points of the first two 44 px targets. Raising the gap to 20 px
separates the targets. The regression check runs at normal size
before enlarging the text because double text alone missed the bug.

The 568 px high test passed after this change. At 375 px height,
WebKit still missed the rightmost three points when the panel
scrolled. Hit testing across the edge showed the scrollbar occupied
17 px, even 1.6 seconds after scrolling. The previous 16 px inset
put the last point in that strip. Use at least 20 px of padding
and an 8 px column gap to preserve the same title width at 320 px.

On the same short screen in Chrome, `elementFromPoint` reported
the On sale switch at y = 248 px but a simulated tap activated
Apply filters at y = 254 px. The track and button were only 12 px
apart. Adding 8 px below the switch list keeps the button clear.
The regression test measures this distance as well as hit testing.

`dxui add sheet` still writes 15 Rust files including the module
declarations. Only `sheet.rs` changed, from 11,891 to 12,920 bytes.
The total grew from 161,204 to 162,233 uncompressed bytes. Refresh
that file and rebuild Tailwind for existing source copies.
There is no new dependency or shared script change.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS for `sheet` alone | 4,736 | 5,267 |
| Broad CSS for the same fixture | 19,112 | 19,228 |
| Optimized site CSS | 47,536 | 47,671 |
| Optimized site CSS, JS and Wasm | 1,829,366 | 1,829,839 |

These are bytes at gzip level 9. The isolated fixture renders
the panel, title, description and Close with just the `sheet` feature.

## Browser results

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 240 | 480 | 240 |
| Chrome 159 | 240 | 480 | 240 |
| WebKit 26.5 | 240 | — | 80 |

The 1,680 keyboard cases cover all four edges and Filters in both
languages and directions, 320 and 1366 px widths, ordinary and
double text, and all three densities. Done receives initial focus
in Sides. Filters starts at Keyword and visits all three switches
and both actions before Close. Tab wraps back to the first control,
Shift+Tab returns to Close and Enter or Escape restores the opener.
At normal text size Close measures 32 × 32 px or 44 × 44 px in Touch.

With the left panel open in Chromium, the focus ring on Close
cleared 3:1 in all 33 presets. Sampling the top edge against the
panel after theme changes settled gave a minimum of 5.45:1 in
Valentine. Pastel rose from 1.25:1 to 18.10:1. The same presets
passed axe and text contrast checks in both languages.

In Chrome and WebKit, 264 simulated taps on the four corners of
Close covered all 33 presets. Each tap closed the panel and restored
focus to the opener. With 200% text, Touch and ordinary motion,
each engine checked 572 focus positions at 22 viewport heights
from 320 to 844 px in Sides and Filters. After the final spacing
change we repeated the keyboard cases for Filters and the height
checks for both examples.

Both engines also tapped the nine points of all three switches at
320 and 1366 px widths, 375 and 568 px heights, 100% and 200% text,
both directions and both languages. All 1,728 simulated taps changed
only the intended value.

All 790 workspace tests, Clippy, `npm run verify`, registry and
template parity, generated fixtures, class merging and hydration
passed. Both installation modes passed native, Wasm and bilingual
clipboard checks under strict CSP. The 62 interaction fixtures
passed with and without strict CSP. Chromium and WebKit verified
motion, both opt-outs, interruption and dismissal on all four sides.
The Pages build served 117 routes and the 404 page. The PR check
with WebKit search passed at 320 and 375 px in both languages.

The build still reports dx 0.7.12 with Dioxus 0.7.10 and a Rust
future compatibility warning for `block` 0.1.6. Physical touchscreens,
system high contrast settings, screen readers and native WebViews
remain untested.
