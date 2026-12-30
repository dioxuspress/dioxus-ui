# RFC 0173: Choice controls in forced colors

- Baseline `c1484026`, Dioxus 0.7.10
- Work in [M318](../../TODOs.md#m318-choice-controls-in-forced-colors)

## Evidence

In Chromium 149, emulate forced colors and use the keyboard to
focus Free on `/components/radio-group`. The focused button has
`outline-style: none` and no shadow. The checked Pro button and
its dot are both white. On `/components/toggle-group`, move from
Left to Center with Right. The background fill disappears against
the page, leaving no mark on Left and no outline on Center. The
standalone Toggle also loses its focus ring and pressed fill.
Tabs retains its outline and selection in the same test.

In a browser experiment `Highlight` and `HighlightText` gave the
pressed button a dark fill but left a white rectangle behind its
white text. A short lower border remained distinct from both
the label and the focus outline. It also works without text.

## Decisions for this version

- Use the existing `focus-visible:outline-hidden` pattern alongside
  the normal rings. Give checked radio dots the system button text
  color and hide the unchecked dot in forced colors.
- Draw a short line on pressed toggles with `::before` in forced
  colors. Leave `::after` to the Touch hit area. Keep the box size,
  selection model, native color adjustment and keyboard behavior.
- Keep both toggle features independent. A user copying either
  button needs only its current files. Check each with `cargo
  check -p dioxus-shadcn --no-default-features --features` followed
  by its feature name. Update the CLI templates in the same change.
  Published 0.11.0 remains unchanged.

## Acceptance

Fail focused tests first. Exercise arrow navigation, selection
and focus on different items, unpressing, disabled controls and
an icon-only toggle. Compare normal and forced colors, compact
and Touch sizes, both install modes and both site languages.
Run the workspace gates, template parity, generated fixtures,
strict CSP interactions and hydration.
