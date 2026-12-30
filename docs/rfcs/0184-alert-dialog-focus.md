# RFC 0184: Alert Dialog focus and reachability

- Baseline `fe86f3a7`, Dioxus 0.7.10
- Work in [M329](../../TODOs.md#m329-alert-dialog-focus)

## Evidence

Open Delete project from the keyboard. Cancel gets focus, Tab moves
to Delete, Shift+Tab returns to Cancel and Escape restores the trigger.
Chromium 149 removes both focus shadows in forced colors. Neither
button has an outline. Delete also loses its shape. In ordinary colors
the ring on each button falls below 3:1 against the panel in 11 of the
33 presets. The lowest screenshot sample is 1.37:1 in Pastel.

In Chrome 159 and WebKit 26.5 the Touch footer buttons are 40 px high.
They miss six of nine points in the 44 px target. In the English
transfer example at 320 × 568 with 200% text the locked page leaves
an 822 px panel starting at −127 px. Cancel starts at 566 px.

## Decision for this version

Keep the current initial focus, focus trap, motion preferences,
confirmation rules and public API. Use the Button focus colors and
offset on both actions. Preserve system outlines and button edges
in forced colors. Let oversized content scroll within the viewport.
Keep the focused control and its indicator in view, including after
wrapping past a disabled action. Respect Touch through the existing
density helpers. Include them in the source recipe without requiring
the Button component or a new Cargo feature.

## Acceptance

Test the two keyboard sequences before and after the change. Cover
both languages, text sizes, directions, all densities and both installs.
Measure the rendered indicators across presets. Verify short labels
under scoped CSS, overrides, SSR, hydration, motion, strict CSP and
the optimized site. Record bundle sizes and untested platforms here.
