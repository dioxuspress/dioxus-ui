# RFC 0180: Command in forced colors

- Baseline `a6209c17`, Dioxus 0.7.10
- Work in [M325](../../TODOs.md#m325-command-in-forced-colors)

## Evidence

On the optimized Command page in Chromium 149, enable forced
colors, focus each input and press Arrow Down. The active ID
changes to Search, Dialog or Button Group. All three rows have a
white background on a white panel. Only the inline example has
a return symbol. Its wrapper loses its shadow. All three inputs
and highlighted rows have no outline.

In ordinary colors the inline palette already draws a focus ring
around the group. The dialog changes the color of its separator.
Site search and a default input have no equivalent focus style.

## Decision for this version

Draw a 2 px focus outline inside the default input in the theme's
focus color. Keep the inline example's outer ring in ordinary
colors without drawing a second visible ring. In forced colors
outline the highlighted row inside its bounds as well. Both the
palette and the scroll area clip content at their edges.

Use the existing `data-highlighted` attribute and keep focus on
the input. The browser already exposes the correct option through
`aria-activedescendant`. Limit the change to Command utilities,
the matching CLI template and example styling. No additional
runtime code, features or dependencies are needed.

## Acceptance

Fail the class and browser checks on the baseline. Check first,
middle and last options, filtering to zero results, composition
events, Escape and focus return. Exercise English and Chinese,
small screens, large text, ordinary and forced palettes, both
installation modes and a Command-only Tailwind scan. Run the
workspace, strict CSP, hydration and optimized site checks.
