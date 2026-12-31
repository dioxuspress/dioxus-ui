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
