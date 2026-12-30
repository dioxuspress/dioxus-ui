# RFC 0175: Toolbar in forced colors

- Baseline `58c479a6`, Dioxus 0.7.10
- Work in [M320](../../TODOs.md#m320-toolbar-in-forced-colors)

## Evidence

In Chromium 149 with forced colors active, press Right on Grid
in the Toolbar demo. Snap receives focus but its computed outline
style and shadow are both `none`. Grid stays pressed. Its white
background blends into the toolbar and neither toggle has a mark.
The same check on [Toggle Group](0173-forced-colors-choice-controls.md)
gives a 2 px outline on Center and a 2 px line on Left.

## Decision for this version

Keep the ordinary ring and let the system show the focus outline
on both kinds of button. Use the existing short `::before` line
for each pressed toggle in forced colors. Keep `::after` available
for the Touch target. The pressed state already reaches the class
helper, so no new prop, script or dependency is needed. Preserve
the single Tab stop, keyboard behavior and class overrides.

## Acceptance

Fail the SSR and keyboard checks on the current button classes.
Move between an action and the toggles, press both, release one
and check where the line and focus remain. Compare both languages
at narrow and wide widths, ordinary and forced colors, all three
densities and larger text. Check the CLI template, strict CSP,
both installation modes, the workspace and the built site.
