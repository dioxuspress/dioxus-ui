# RFC 0196: Calendar focus

- Baseline `f44a68a2`, Dioxus 0.7.10
- Work in [M341](../../TODOs.md#m341-calendar-focus)

## Evidence

At 320 × 640 on Calendar in Chromium 149, enable forced colors and
reduced motion. Press ArrowRight on October 15. The 16th receives
focus but both dates look ordinary. The day still transitions for
150 ms. Tab from year to month in the wheel. Both the focused day
and column have no outline or shadow in either forced palette.

At this width in Touch, Chrome 159 and WebKit 26.5 miss three of
nine points on the 44 px month button. The year select measures
44 px in Chrome and 32 px in WebKit. At double text, Home and End
leave 2 px between the outermost day and the grid edge in LTR and
RTL. The [widest number](0121-calendar-reflow.md#month-results)
needs 34.33 px of its 36 px column.

## Decision for this version

Use the existing grid padding for a two-pixel outline around the
day. Keep it clear of the number, including when the selected day
is also focused. Provide an independent selection cue in forced
colors. Cover the navigation buttons, native selects and shared
wheel column. Allow `--dxui-focus` and caller classes. Respect both
motion preferences. Keep Touch hits within each control's bounds.

Preserve the controlled state, date arithmetic, roving Tab stop,
scroll behavior and wheel geometry. The primitives already report
the correct dates and focus. No new state, features or dependencies
are needed. Test the shared controls in picker dialogs too. Changes
to the picker openers are outside this fix.

## Acceptance

Test the isolated feature, CLI template and scoped stylesheet. Check
focus with and without selection, across month boundaries and on
wheel changes. Verify both languages, densities, directions, 100%
and 200% text, 33 themes, forced palettes and motion preferences.
Run the two Calendar examples in both installation modes, including
published 0.11.0. Record size changes, CSP, hydration and optimized
Pages results.
