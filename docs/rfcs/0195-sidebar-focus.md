# RFC 0195: Sidebar focus

- Baseline `9c63bae8`, Dioxus 0.7.10
- Work in [M340](../../TODOs.md#m340-sidebar-focus)

## Evidence

In Chromium 149 at 320 × 640, enable forced colors and Tab to
Toggle sidebar. Enter opens Mail. Escape returns keyboard focus
to the trigger, whose outline and shadow both compute to `none`.
At 1366 px the same happens on desktop. In both examples, collapse
the sidebar in a dark forced palette. All enabled icons have white
ink on black. Only the accessibility tree identifies the current
item. With reduced motion, the trigger, items, rail and sidebar
still have 150 ms transitions.

Render a Touch trigger using only the Sidebar feature and scoped
CSS. In Chromium 149 and WebKit 26.5 three corners miss at offsets
of 21 px from the center of its 44 px square. Both examples already
cover those corners. Their 47 px collapsed items pass all nine hit
points in Chrome 159 and WebKit.

## Decision for this version

Keep the [M296 focus behavior](0151-sidebar-preview-reflow.md).
Use the [Menu indicators](0194-menu-focus.md) for the trigger and
items, with a separate current page mark that fits the icon rail.
Support `--dxui-focus`, browser color adjustment, reduced motion
and `data-dxui-motion="off"`. Cover the Touch trigger corners
inside the existing bounds. Keep the rail decorative, preserve
native controls and wrapper children, and reuse the existing
state and density information. No new API or feature dependency
is needed.

## Acceptance

Test a native link, disabled link and button against the isolated
feature and scoped CSS. Check overrides and both motion preferences.
Verify Tab order, selection, Escape return, hit targets, RTL and
double text in both bilingual examples. Measure 3:1 for indicators
across 33 presets, check both forced palettes and record byte costs.
Exercise crate and CLI copies including published 0.11.0, strict
CSP, hydration and the optimized Pages build.

## Implementation

The old trigger failed the Rust outline assertion, the scoped
nine-point test and the browser focus check. The trigger and items
now share a two-pixel inset outline. It follows the foreground
unless the app sets `--dxui-focus`. The active item has a short
bar at the inline start. Its forced color is `CanvasText`. The
browser can still adjust the outline. The sidebar, decorative rail
and controls stop transitions under either motion preference.

The first Touch fix centered a 44 px pseudo-element. It passed in
isolation. Both examples already set `after:inset-0` for 0.11.0.
Class merging removed the centered offsets but retained the
translation, shifting the target up and left. Three points missed
again. The final trigger fills its own bounds with `after:inset-0`
in Touch density. Other densities keep the original hit area.

In the browser check, Tab into the trigger before Ctrl+B. After a
pointer click, programmatic focus and a shortcut can leave the
browser in pointer mode. Check the real Tab path in both directions
and follow the outline after selection and Escape. In the isolated
stylesheet, verify a maroon active link, navy trigger and button,
a green focus override and Tab skipping the disabled link.

The examples supply focus, current page and motion styles for
published 0.11.0. Remove those classes once the published crate
and CLI include the defaults and pass both stand-alone examples.

## Browser results

Collapse Inspector at 1366 × 860 in Chromium 149. Tab from its
trigger to Tokens, then Layout. Sample the top edge and the
current page marker against their own backgrounds in screenshots.
Both languages had the same minima over 33 presets.

| Indicator | Lowest contrast before | Lowest contrast after |
| --- | ---: | ---: |
| Trigger focus | 1.37:1 | 5.45:1 |
| Current item focus | 3.97:1 | 4.94:1 |
| Current page bar | Absent | 4.94:1 |
| Next item focus | 3.97:1 | 4.94:1 |

The old trigger fell below 3:1 in 11 presets. Chromium 149 and
WebKit 26.5 each passed 396 focus checks using only the scoped
stylesheet, across all presets, two directions and two text sizes.
The site sweep found no low-contrast text or axe violations on the
Sidebar page in either language.

Chrome 159 passed 720 combinations on optimized Pages. WebKit
26.5 passed 240. Each engine checked both examples and languages,
three densities, 320, 375, 530, 768 and 1366 px widths, 100% and
200% text, LTR and RTL. Chrome repeated the checks in light and
dark forced palettes. At 320 × 568 open Mail with Enter, click or
tap and close with Escape or the backdrop. All six paths restored
the opener in each engine. Escape also restored its visible outline.

In Chrome 159 and WebKit 26.5, both sidebars ran a width transition
on collapse, skipped it under reduced motion and with an ancestor
set to `data-dxui-motion="off"`, then ran it again on restoring
motion. Each browser passed 160 simulated taps across the corners
of the central 44 px square, both languages and directions, normal
and double text. In Mail, tapping a folder returned focus to the
opener. In Inspector, tapping a collapsed icon changed the selection.

## Cost

`dxui add sidebar` still writes 14 Rust files including `mod.rs`.
Only `sidebar.rs` changed. The SSR sample in
`scripts/scoped-css-verify.mjs` includes a Touch trigger, an
active link, a disabled link and a button. Compressed sizes use
gzip level 9.

| Bytes | Before | After |
| --- | ---: | ---: |
| Sidebar source | 18,913 | 19,699 |
| Sample HTML | 1,931 | 3,000 |
| Sample HTML, gzip | 539 | 690 |
| Scoped Sidebar CSS, gzip | 4,504 | 4,745 |
| Site CSS, gzip | 49,036 | 49,027 |
| Site JS, Wasm and CSS, gzip | 1,838,905 | 1,839,991 |

## Installation and verification

Run `npm run verify:example-installs -- --run sidebar_collapsible sidebar_right_rail`
and repeat with `--copy`. Both local modes passed the native, Wasm,
bilingual clipboard and strict CSP checks. The published app checks
use the same entry points and examples from the optimized clipboard.

With the 0.11.0 crate and CLI, all eight standalone apps passed
the keyboard, layout, motion preference and strict CSP checks in
Chromium 149 and WebKit 26.5. In a separate pointer check, open
Mail by click and press Escape. Chromium returned focus to the
trigger in all four builds. WebKit missed it in all four. This is
the [known 0.11.0 behavior](0151-sidebar-preview-reflow.md#installation-and-css).
The example classes can supply the visual indicators. Pointer
restoration requires the updated component.

The optimized Pages build passed static and mounted route checks
and `npm run verify:site` with `--pr --webkit-search`. All 117 routes
fit at 320 and 375 px in English and Chinese. The two-theme PR audit
samples Home, Dialog, Data Table and Dashboard.

The eight isolated Sidebar tests and all 801 workspace tests passed.
So did formatting, Clippy, `npm run verify`, template parity, registry,
generated fixtures, class merging, scoped CSS and hydration. All 62
interaction fixtures passed with and without strict CSP. Chromium
and WebKit passed the motion suite.

The build reported the existing dx 0.7.12 and Dioxus 0.7.10 mismatch
and Rust's future compatibility warning for `block` 0.1.6. Forced
colors and touch were emulated. These checks did not use physical
devices, native WebViews or screen readers.
