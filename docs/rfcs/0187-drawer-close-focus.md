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
Check the custom action list after removing its layout workarounds.
Keep the public API, modal focus scope, fade and both motion opt-outs.

## Acceptance

Test the direct and nested layouts, touch targets, Tab in both directions,
Escape, cancel, submit and focus return. Cover both languages, narrow
and wide screens, ordinary and double text, and forced colors. Check
scoped CSS, both installation modes, hydration, motion and the Pages
build. Record the size changes and browser results below.
