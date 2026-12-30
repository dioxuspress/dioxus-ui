# RFC 0182: Number Input focus

- Baseline `b4e80521`, Dioxus 0.7.10
- Work in [M327](../../TODOs.md#m327-number-input-focus)

## Evidence

In Chromium 149 on the optimized Number Input page, enable forced
colors, Tab from Quantity to Weight and collapse the selection.
The caret is the only clue to focus. Both the input and its row
have no shadow or outline. The ordinary ring uses the same token
that fell below 3:1 on 11 presets in [RFC 0181](0181-input-group-focus.md).

In Chrome 159 and WebKit 26.5, type 9 and click or tap Increase
quantity. The button takes focus, then disables at 10. Focus
moves to the page and ArrowDown does nothing. Starting at 2
leaves focus on the button and the same arrow key still fails.
In the Acid preset on Chrome, both 44 × 46 px Touch buttons miss
two outer corners of their central 44 px square at 320 and 1366 px.

## Decision for this version

Keep one Tab stop per field. When the user is editing this field,
keep the step buttons from taking focus on press. Commit the step
on click, once. Preserve blur when leaving for another control and
avoid opening a software keyboard for a button-only interaction.
Keep the existing bounds, rounding, composition and draft rules.

Share the size helpers' base classes. Use the Input Group focus
token and forced colors outline, retain the destructive ring on
invalid fields and respect both motion opt-outs. Limit the Touch
corner radius locally. Keep class overrides, the public API and
the feature graph intact in the crate and CLI copy.

## Acceptance

Reproduce the failures before changing the component. Check both
bounds, switching fields, commit counts, Tab order, unfinished
edits, large text, both directions, color presets and Touch
targets. Exercise both installations under strict CSP, compare
scoped and broad CSS, verify SSR, hydration and the optimized
site and record costs and test limitations here.
