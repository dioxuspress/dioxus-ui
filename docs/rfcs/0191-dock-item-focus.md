# RFC 0191: Dock item focus

- Baseline `be78bec8`, Dioxus 0.7.10
- Work in [M336](../../TODOs.md#m336-dock-item-focus)

## Evidence

On the English Dock page at 320 × 568, press Enter on Home and
Tab to Search, Inbox and Profile. In Chromium 149 with forced
colors all four buttons lose their ring. The current page bar
is white on white. Color transitions stay enabled with reduced
motion. Both text sizes reproduce these failures.

In a standalone fixed Dock with scoped CSS, substitute 34 px for
`env(safe-area-inset-bottom)`. At 100% text the item height falls
from 63 to 29 px and the icon shrinks from 20 to 9 px. The
[in-flow grid](0152-hero-dock-preview-reflow.md) already has
enough room for the four destinations at both text sizes.

## Decision for this version

Keep a short bar for the current page and draw a separate inset
outline around the focused link or button. Leave space between
the two even when they mark the same item. Respect the focus
token and both motion preferences. Add the safe area to the
default bar height. Keep the existing height override, public
helpers, native activation and routing behavior.

Use the same classes in the crate and CLI. Keep the copyable
phone example usable with published 0.11.0. No new state, runtime
script or dependency is needed for either layout.

## Acceptance

Check Tab, reverse Tab, Enter and Space. Verify the marker,
`aria-current` and status before and after activation and a
language change. Measure focus and marker contrast across the
33 presets and check forced colors. Test both directions and
text sizes, fixed and in-flow layouts, simulated bottom padding,
scoped CSS, both installation modes, hydration, CSP and Pages.
