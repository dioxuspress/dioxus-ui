# RFC 0151: Sidebar preview reflow

- Baseline: `07433995`, Dioxus 0.7.10 and published 0.11.0
- Work: [M296](../../TODOs.md#m296-sidebar-preview-reflow)

## Evidence

On optimized Pages, visit `/components/sidebar?lang=en` in Chrome
159 and WebKit 26.5. At 320 px and 200% text, the right preview
has 204 px inside the border and 492 px of content. The panel
starts 276 px from the preview start. At 1366 px and normal text,
collapse it. The 56 px column contains a 96 px item and the rail
spans the 640 px viewport height. Collapse the left sidebar and
its 56 px column also has a wider item, at 64 px. The mobile
mail panel itself fits at 272 px on a 320 px screen.

At 320 by 560 px, focus the trigger and press Enter or Ctrl+B.
Escape returns focus to the trigger in both engines. Click or
tap instead and WebKit returns to the surrounding tab panel.
The modal records the element focused at opening. In both engines
an Escape dispatched there in the first frame leaves Mail open,
while an Escape with `isComposing` inside the panel closes it.

## Decisions

1. Focus the actual trigger when it opens an off-canvas panel.
   Preserve the previous control on shortcut activation and
   explicit focus moves on close. Reuse the modal Escape handling
   and test a nested overlay before adding the shared layer helper
   to Sidebar. Keep the same props, SSR output and breakpoint.
   Check crate and CLI under strict CSP and document copy updates.
2. The frame, text and absolute rail placement belong to the
   examples. Let the inspector and workspace wrap independently
   and anchor the rail to the right panel. On both sides use
   named icon buttons when collapsed, keeping full labels in
   mobile Mail even after desktop collapse. Show the current
   selection in the workspace and preserve it on language changes.
   Keep the existing theme tokens, type scale and density floors.

## Acceptance

Measure inner bounds, text ranges and rail placement in both
languages at normal and double text, including 320 px, both
sides of 768 px and 1366 px. Inspect active and disabled states,
focus return, scroll unlock, shortcuts, pointer and keyboard use.
Use Button Group alignment as a passing control for visually
hidden names. Run `npm run verify:csp`, `npm run verify:site` and
both `npm run verify:example-installs` modes. Repeat with the
published 0.11.0 CLI and crate. Record any interaction differences.
Revisit shared sizing if the same bounds checks still fail after
the examples supply fitting content and a rail containing block.

## Focus and dismissal results

In the preview fixture at 375 by 680 px, open Navigation, then
Filter projects, then press Escape on Only favorites. Chromium
closed both panels. Reuse the overlay order in `layer.rs` for
Sidebar and request that helper only for features that use it.
The modal scope handles Escape from outside the panel, including
the opening frame. The trigger takes focus before opening, so
the scope can restore the actual opener without assuming one
trigger per provider.

Run `npm run verify:csp`. Repeat the fixture with a tap, a click,
Ctrl+B from another button, Escape before autofocus, Escape
during composition and Escape inside the popover. Chrome 159
and WebKit 26.5 passed all six cases under strict CSP. The
shortcut returned focus to the other button. The first nested
Escape returned focus to Filter projects and left Navigation
open. The second returned focus to Toggle navigation. In a
seventh case, explicitly focusing another button before Escape
kept focus on that button in both engines.

`npm run verify:example-installs -- --copy sidebar` and
`./scripts/generated-fixture-smoke.sh` rejected the initial
Rust 2024 let chain under edition 2021. Filtering the mounted
button before focusing it also builds in a standalone 2021
copy on host and Wasm. `npm run verify:delivery` measured
the same 54 extra gzip bytes as M295 for a Button-only app
with all features enabled. The new helper adds no dependency
on another component.
