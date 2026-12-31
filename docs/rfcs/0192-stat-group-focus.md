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

## Acceptance

Check SSR, class overrides and scoped CSS without the examples.
Measure focus contrast across all 33 themes. Test forced colors,
both directions, languages and text sizes, including the handoff
from group to button and back. Verify the two installation paths,
strict CSP, hydration and optimized Pages.
