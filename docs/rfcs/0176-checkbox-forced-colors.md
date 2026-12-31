# RFC 0176: Checkbox in forced colors

- Baseline `00e83e1d`, Dioxus 0.7.10
- Work in [M321](../../TODOs.md#m321-checkbox-in-forced-colors)

## Evidence

In Chromium 149 emulate forced colors on `/components/checkbox`.
Focus Small with the keyboard. Both its outline and shadow compute
to `none`. Small, Default and Email are checked and Select all is
mixed. All four look empty. The two masks still have opacity 1,
but their fill and the box both compute to white. Under the same
conditions the focused Switch has an outline and its thumb is black.

## Decision for this version

Keep the tick and dash masks on `::before`. In forced colors fill
them with system button text and let the browser expose the focus
outline. Keep the theme foreground, focus ring, motion preferences
and `::after` Touch target. The native input already handles Space
and the existing script synchronizes the mixed property.

The two class constants duplicate both SVG masks and differ only
in dimensions. Follow Switch and use the sized helper for all three
sizes, including the public default helper. This moves the default
size utilities next to the state colors. Keep user classes last.
Update the crate and copy template together.

## Acceptance

First fail the helper and browser checks on the existing classes.
Tab past the disabled box and check the focus outline on Select all.
Compare its dash with the checked tick and unchecked box. Toggle
with Space and verify both the mark and the native property. Check
light and dark system colors, both languages, Touch, narrow layouts,
large text, normal themes, both installation modes and scoped CSS.
Run workspace, hydration, strict CSP and optimized site checks.

## Switching palettes during a color transition

The first change passed the mark and focus checks. One screenshot
still showed a nearly black background under a black dash. In
Chromium 149, switch from dark forced colors to normal light colors,
cycle through checked, unchecked and mixed with Space, then enable
light forced colors immediately. Tab from Large to Select all and
sample the center of the dash and the fill 4 px above it at delays
from 0 to 88 ms.

In 27 of 50 captures the fill's red channel was 24–33 and the
dash's was 0. The same 50 cycles in steady light forced colors
gave 255 and 0 every time. Computed colors alone missed the
difference. Disabling transitions only in forced colors cleared
all 50 palette changes in a CSS trial. Both the browser and class
checks for that rule failed on the first change.

## Checks and cost

On the optimized build Chromium 149 and Chrome 159 each passed
50 palette changes and 50 steady light cycles. The two sampled
values were 255 and 0 in all 200 captures. Each browser passed
72 combinations of English and Chinese, 320 and 1366 px viewports,
three densities, 100% and 200% text and three palettes (ordinary,
forced light and forced dark). WebKit 26.5 passed the 24 ordinary
cases. The runs checked 392 Touch targets and cycled Select all
through checked, unchecked and mixed with the keyboard. All eight
combinations of forced colors, reduced motion and `data-dxui-motion`
kept the state changes. Only normal colors with motion enabled and
no reduced motion request ran the color transition.

Both languages passed contrast and axe checks on all 33 themes.
At 320 px in both forced palettes, select Ada Lovelace on Data
Table and apply the Paused filter on Popover. Both examples kept
the checkbox mark and outline in English and Chinese. These checks
used browser emulation. Native high contrast settings, WebViews
and screen readers remain untested.

The [copy template](../../crates/dioxus-shadcn-cli/templates/checkbox.rs)
shrank from 7,256 to 5,834 bytes. In a separate SSR app with only
the `checkbox` feature, `dxui init --crate` and
`dxui init --crate --scoped` produced the same styles for three
sizes and two disabled boxes, one checked and one mixed. Both
scans kept the 44 px Touch areas.
Using the [CSS comparison](../../scripts/scoped-css-verify.mjs)
method, minified CSS at gzip level 9 went from 18,720 to 4,577 bytes.
`dxui doctor` passed on the scoped app.

The optimized site's combined JS, Wasm and CSS went from 1,823,329
to 1,823,646 bytes at gzip level 9. CSS grew by 21 bytes. The build
still reports dx 0.7.12 and Dioxus 0.7.10.

`cargo test -p dioxus-shadcn --no-default-features --features checkbox`
passed 11 tests. The workspace passed 776 tests, Clippy, template
parity, class merging and `npm run verify`. Both installation modes
passed isolated native and Wasm builds of `checkbox_basic` and
`checkbox_cards`. Both examples ran with the English and Chinese
clipboard instructions under strict CSP. Fullstack hydration and
all 62 CSP fixtures passed. The generated fixture passed on native
and Wasm. The Pages build passed the 117 static route and 404
checks. The PR site checks covered all routes at 320 and 375 px
in English and Chinese.
