# RFC 0207: Selection field focus

- Baseline `d25d010b`, Dioxus 0.7.10
- Work in [M352](../../TODOs.md#m352-selection-field-focus)

## Evidence

Focus the fruit, time zone and model controls in the English and
Chinese previews at 375 × 660. In Chromium 149, 11 of 33 presets
fall below 3:1 for each control. Pastel measures 1.37:1 against
the surrounding background. Setting `--dxui-focus` to the theme
foreground raises the minimum to 5.45:1. Chromium and WebKit
also animate a custom Native Select outline from the text color
when the picker receives keyboard focus.

## Decision for this version

Use the same fallback as [Input](0205-text-field-focus.md) for
SelectTrigger, NativeSelect, ComboboxTrigger and ComboboxInput.
Update their independent CLI templates. Keep the WebKit outline
and apply its color immediately on focus. Preserve caller classes,
the raised focus token, invalid colors and the option highlight.
Changing the shared ring token would affect unrelated controls.

Published 0.11.0 triggers and pickers suppress the system outline.
Keep compatibility utilities local to the single and multiple
Select, time zone and grouped model examples. Reserve space at
both edges. Remove the compatibility styles when the published
crate and copied modules pass the same checks without them.

## Acceptance

Require 3:1 across the 33 presets and both languages. Check normal
and forced colors, disabled options, selection, Escape, large text,
RTL and Touch. Exercise bare fields under scoped CSS, including
the search input. Run standalone installs in both modes under
strict CSP, verify 0.11.0 separately and record optimized size.
