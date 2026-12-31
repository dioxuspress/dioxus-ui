# RFC 0187: Drawer close focus and layout

- Baseline `c54df848`, Dioxus 0.7.10
- Work in [M332](../../TODOs.md#m332-drawer-close-focus)

## Evidence

Open Set daily goal with Enter and press Shift+Tab from Decrease.
In Chromium 149 forced colors Cancel has no shadow or outline and
stays at 70% opacity. At 320 × 568 in Touch it measures 50 × 24 px.
In Acid, Chrome and WebKit miss six of the nine points in its 44 px
target and all four corners on both step buttons.

At double text size the panel has 318 px of inner width and scrolls
to 426 px. Cancel covers “Move goal” and Increase starts at x = 339 px.
Both examples put Cancel inside DrawerFooter. Only the action list
overrides the absolute positioning and supplies its own scroll rules.
The raised panel fixture puts Close directly after its title.

## Decision for this version

Keep a nested Close in its container and reserve a grid cell next to
the title for a direct Close. Give keyboard focus a foreground fallback,
a forced-color outline and a visible panel outline when no action can
take focus. Use the existing density helper for Touch, including in
`dxui add drawer`. Keep Button optional for a drawer on its own.

Scroll tall panels internally while the page is locked. Adapt the goal
controls to the space available and keep the step buttons together.
Check whether the custom action list still needs its layout overrides
when copied into an app on the published release.
Keep the public API, modal focus scope, fade and both motion opt-outs.

## Acceptance

Test the direct and nested layouts, touch targets, Tab in both directions,
Escape, cancel, submit and focus return. Cover both languages, narrow
and wide screens, ordinary and double text, and forced colors. Check
scoped CSS, both installation modes, hydration, motion and the Pages
build. Record the size changes and browser results below.

## Layout and installation

The two new Rust tests failed on the baseline. The isolated CSS
check caught Close overlapping the heading. The first site check
missed all four corners on Decrease.

Only a direct Close takes a separate column. Put the title first,
the description below it and Close last to preserve keyboard order.
The component uses a 32 px minimum target at the standard text size
and 44 px in Touch. A 20 px minimum panel inset leaves room for
WebKit's overlay scrollbar. The scoped test checks the component
without the examples, including the outline when focus lands on the
panel, the fallback color, an explicit focus token and forced colors.

Both examples keep Cancel in the footer. In the goal example the
number moves above the step buttons when the available width drops
below 16 rem. The buttons are 48 px square with at most 8 px of rounding
at ordinary text size. The value is a polite live region. Tabbing
through the buttons follows their visual order.

An early check stopped at the button bounds. At 320 × 375 in Touch
with double text, Tab from Cancel to Decrease left just 20% of the
value visible in Chromium. The button alone passed. A second assertion
now checks the number before any manual scroll. On the stacked layout
the buttons get 2.5 rem of top scroll margin. Together with the
panel's 1.5 rem of scroll padding this leaves room for the number
and the gap above the buttons.

The first version removed the action list overrides. The local apps
passed, but copying the examples into a project using the published
0.11.0 crate reproduced the absolute Cancel and non-scrolling panel.
At 320 × 568 in Touch with double text, the Chinese examples needed
548 and 892 px inside 481 px. Chromium and WebKit agreed. Keep the
scroll, keyboard outline and Cancel classes in both recipes while
the install snippets still target 0.11.0.

## Cost

`dxui add drawer` writes 15 Rust files including module declarations,
up from 14. The change adds 901 bytes to `drawer.rs`, 17 to `mod.rs`
and 2,336 for `density.rs`. The total grows from 154,997 to
158,251 uncompressed bytes. An app with Button already has the density
helper. Drawer alone still needs no Button, new crate or new script.

| Asset | Before | After |
| --- | ---: | ---: |
| Scoped CSS with only `drawer` | 4,638 | 5,120 |
| Broad CSS for the same fixture | 19,228 | 19,279 |
| Optimized site CSS | 47,671 | 47,853 |
| Optimized site CSS, JS and Wasm | 1,829,839 | 1,829,660 |

Sizes are bytes at gzip level 9. The fixture renders the panel,
title, description and Close in Touch. The site totals cover a
single pair of optimized builds.

## Browser results

| Browser | Ordinary | Forced light and dark | Touch targets checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 96 | 192 | 432 |
| Chrome 159 | 96 | 192 | 432 |
| WebKit 26.5 | 96 | — | 144 |

The 672 keyboard cases cover both examples, languages and directions,
all three densities, ordinary and double text, and 320 × 375 and
1366 × 568 viewports. Each case checks every Tab stop, forward and
reverse wrap, Cancel or Escape and focus return. At 320 × 568 in Touch
with double text, the goal panel now fits its 318 px inner width.

For the direct layout, Chromium and WebKit each checked the isolated
Touch panel at 320 × 375 in both directions and both text sizes.
An icon, “Close”, “关闭” and “Keep my project settings” all cleared
the heading without horizontal scrolling. The three short labels
also passed the nine-point hit test.

In Chromium, sampling the top edge of the goal Cancel ring against
the panel after theme changes settled gave 17 of 33 presets below
3:1 before the fix and none after. Pastel went from 1.25:1 to 18.10:1.
The new minimum was 5.45:1 in Valentine. Both languages passed axe
and text contrast checks with the goal panel open in every preset.

Chrome and WebKit each passed 44 state changes at 320 × 375 with
double text in Touch. Cancel discarded a draft of −10, Escape
discarded an increase, and Submit saved it. Every action updated
the result and a subsequent Cancel preserved it. Focus returned
to the opener and each close released the page scroll lock.

With ordinary motion, Touch and double text, Chrome and WebKit
each checked 572 focus positions at 22 heights from 320 to 844 px.
All focused controls fit in the panel. On returning to Decrease,
the value remained in view.

In both engines the four corners of the target on Decrease, Increase
and Cancel also received simulated taps in all 33 presets. All 792
taps produced the intended change or closed the panel and returned
focus to the trigger.

## Other checks

All 792 workspace tests, Clippy, `npm run verify`, registry and
template parity, generated fixtures, class merging and fullstack
hydration passed. The 62 interaction fixtures passed with and
without strict CSP. Chromium and WebKit exercised the panel and
overlay fade, interrupted motion, both opt-outs and dismissal.

Both installation modes passed native and Wasm checks. The site
clipboard checks exercised English and Chinese, and the generated
standalone apps passed the keyboard checks under strict CSP.
With the published 0.11.0 crate and CLI, both examples in both
languages also passed as eight standalone Web apps. Chromium and
WebKit checked the copies at 320 × 568 with Touch and double text.

The optimized Pages build served 117 routes and the 404 page.
The PR check with WebKit search passed. All routes fit at 320
and 375 px in both languages.

The toolchain reports dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. No physical touchscreen,
system high contrast setting, screen reader or native WebView was
tested for this change.
