# RFC 0186: Sheet close focus and layout

- Baseline `6f3e7a77`, Dioxus 0.7.10
- Work in [M331](../../TODOs.md#m331-sheet-close-focus)

## Evidence

Open any side with Enter and Tab from Done to Close. Chromium 149
in forced colors shows no outline or shadow. The 9.77 × 24 px
button stays at 70% opacity. In ordinary colors the ring falls
below 3:1 in 17 of 33 presets, down to 1.25:1 in Pastel. In Acid,
Chrome and WebKit miss all four corners of both 44 px Touch buttons.

At 320 × 568 with Touch and 200% text the right panel has 239 px
of usable width and scrolls to 342 px. Close covers the end of
“Panel position”. The bottom panel starts above the viewport.
The last actions in Filters extend below the screen while page
scrolling is locked.

## Decision for this version

Put a direct Close and the first heading in separate grid cells,
leaving the description and form the full width. Keep the button
last in source order and support inline placement in custom layouts.
Preserve the physical side when text direction changes. Limit the
panel height, wrap long tokens and scroll inside the panel.
Use the focus token with a foreground fallback and a forced-color
outline. Keep the Touch target clickable at its corners.

The current transition changes opacity and display. Keep its timing,
both motion opt-outs, the focus scope, public API and feature graph.
Use CSS for layout without adding a script or measuring the heading.

## Acceptance

Check all four sides and the filter form with both languages and
directions, ordinary and double text, keyboard and Touch. Verify
focus return, standalone installs, scoped CSS, hydration, motion
and the Pages build. Record browser results and size changes here.
