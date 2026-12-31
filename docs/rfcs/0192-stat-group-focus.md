# RFC 0192: Stat group focus

- Baseline `53b3ee59`, Dioxus 0.7.10
- Work in [M337](../../TODOs.md#m337-stat-group-focus)

## Evidence

At 320 × 568 with forced colors in Chromium 149, focus each
horizontal definition list on the Stat page and press ArrowRight.
Revenue moves 192 px and the account moves 260 px. Both move
204 px at double text. Neither has an outline or shadow. The
vertical list fits and stays out of the tab order.

With ordinary colors, the inset ring measures just 1.37:1 against
the Pastel card. Chrome and WebKit can already scroll left in RTL
and reveal the three buttons on Tab. Keep those behaviors from
[M269](0124-stat.md).

## Decision for this version

Use an inset outline on keyboard focus for the horizontal list.
Honor `--dxui-focus` and fall back to the card foreground. Keep
the native scroll area, snap positions, definition list structure,
`tabindex` override and vertical layout. No new state, key handler
or dependency is needed.

Keep the component and CLI template in sync. The published 0.11.0
horizontal group lacks a default tab stop. Supply one and the
outline in the two copyable examples and explain the version
difference in both languages.

### Whole columns in the revenue example

The first screenshot at 530 px shows the end of the previous
amount under the left side of the new outline. In both Chrome
and WebKit, a 470 px list with 192 px tracks leaves 86 px of
that column visible at the end. A trial with two 235 px columns
removed the fragment. At 320 px, one 260 px column fits.

Use the example's known count of three to switch between one,
two and three equal columns at 24 and 36 em of available space.
Keep the general grid available for other counts and custom
track widths. Check all three widths with the live example.

## Acceptance

Check SSR, class overrides and scoped CSS without the examples.
Measure focus contrast across all 33 themes. Test forced colors,
both directions, languages and text sizes, including the handoff
from group to button and back. Verify the two installation paths,
strict CSP, hydration and optimized Pages.

## Implementation

The Rust test failed on the missing outline. Both the isolated
stylesheet and the previous Pages build returned `none` for
`outline-style`. The new 2 px outline sits 4 px inside the outer
edge. A 1 px gap separates it from the border. Test a navy card
foreground with a white ring, a green focus override and forced
colors. Changing the outline color preserves its width and inset.

The two horizontal examples supply the tab stop and outline for
0.11.0. The buttons also keep a transparent outline that the
browser can show in forced colors. Tab moves the indicator from
the list to the button. Shift+Tab from the first button returns
it to the list.

The 530 px check initially failed on the two-column layout.
The revenue group now uses flex and a container query. After
ArrowRight the scroll offset at that width is 235 px, up from
106 px. The English Pastel example is 106 px tall, down from
138 px. At 320 px, one press reveals the next complete metric.
The general grid and the vertical example are unchanged.

## Cost

`dxui add stat` still writes six Rust files. Only `stat.rs` changed,
from 5,356 to 5,386 bytes. The total grew from 121,880 to 121,910
bytes. The isolated Stat fixture uses only the `stat` feature.
Its scoped CSS went from 4,595 to 4,426 bytes at gzip level 9,
and the broad scan from 19,307 to 19,323 bytes.

In the optimized site, compressed CSS went from 47,989 to 48,036
bytes. JS, Wasm and CSS together grew by 1,106 bytes to 1,835,760
bytes, including both languages and the copyable examples.

## Browser results

In Chromium 149, compare the top edge of the focused list against
the card interior using screenshots of each element. Both horizontal
examples gave the same results in English and Chinese.

| Across 33 presets | Before | After |
| --- | ---: | ---: |
| Lowest contrast | 1.37:1 (Pastel) | 5.45:1 (Valentine) |
| Pastel | 1.37:1 | 18.10:1 |
| Presets below 3:1 | 11 | 0 |

Text contrast and axe checks passed in both languages for all
presets. In the isolated fixture, Chromium and WebKit each passed
132 focus checks across both directions, both sizes and all themes.

At 320, 375, 530, 768 and 1366 px, check both directions, languages
and text sizes. Scroll by keyboard, Tab through the account and
return with Shift+Tab. Chrome 159 passed 120 combinations including
both forced palettes. WebKit 26.5 passed 40 in ordinary colors.
Clicking a title left the list unmarked until the next arrow press.
The three actions also passed 96 simulated corner taps per engine.

With 16, 20, 24, 28 and 32 px root text, both engines passed 196
width checks each, including the edges of the two breakpoints.
At both ends of the list every visible column fit and each value
stayed on one line.

## Verification

All 797 workspace tests and the five isolated Stat tests passed.
Formatting, Clippy, `npm run verify`, registry, template parity,
generated fixtures, class merging, scoped CSS and fullstack
hydration passed. All 62 interaction fixtures passed with and
without strict CSP. Both browsers passed the motion checks.

Run `npm run verify:example-installs -- --run stat_revenue stat_vertical stat_actions`
and repeat with `--copy`, adding `dashboard`. Both local paths passed
native, Wasm, clipboard and strict CSP checks. The copied Dashboard
retained four metrics in one row at 1280 px.

Copying the two horizontal examples in both languages and modes
with the published 0.11.0 crate and CLI produced eight applications.
Chromium and WebKit kept the outline visible at double text under
strict CSP. Chromium also checked both forced palettes. The
published components still use their older sizing and scrolling.
In WebKit some initial ArrowRight presses in the standalone apps
left the offset at zero. A second press scrolled 40 px. In a plain
HTML trial without snapping both browsers moved 40 px immediately.
The exact cause in the published apps remains open.

In the updated site, Tab into either list at 320 × 568 with
double text and press ArrowRight once. Chrome and WebKit moved
204 px in both languages. The optimized Pages build passed the
static and mounted checks and `npm run verify:site` with
`--pr --webkit-search`. All 117 routes fit at 320 and 375 px in
both languages.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. Forced colors and touch
were simulated. Physical devices, native WebViews and screen
readers were outside these checks.
