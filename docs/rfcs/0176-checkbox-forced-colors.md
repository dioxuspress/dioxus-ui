# RFC 0176: Checkbox in forced colors

- Baseline `00e83e1d`, Dioxus 0.7.10
- Work in [M321](../../TODOs.md#m321-checkbox-in-forced-colors)

## Evidence

In Chromium 149 emulate forced colors on `/components/checkbox`.
Focus Small with the keyboard. Both its outline and shadow compute
to `none`. Small, Default and Email are checked and Select all is
mixed. All four look empty. The two masks still have opacity 1,
but their fill and the box both compute to white. Under the same
conditions the focused Switch has an outline and its thumb is black.

## Decision for this version

Keep the tick and dash masks on `::before`. In forced colors fill
them with system button text and let the browser expose the focus
outline. Keep the theme foreground, focus ring, motion preferences
and `::after` Touch target. The native input already handles Space
and the existing script synchronizes the mixed property.

The two class constants duplicate both SVG masks and differ only
in dimensions. Follow Switch and use the sized helper for all three
sizes, including the public default helper. This moves the default
size utilities next to the state colors. Keep user classes last.
Update the crate and copy template together.

## Acceptance

First fail the helper and browser checks on the existing classes.
Tab past the disabled box and check the focus outline on Select all.
Compare its dash with the checked tick and unchecked box. Toggle
with Space and verify both the mark and the native property. Check
light and dark system colors, both languages, Touch, narrow layouts,
large text, normal themes, both installation modes and scoped CSS.
Run workspace, hydration, strict CSP and optimized site checks.
