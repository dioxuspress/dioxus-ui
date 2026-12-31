# RFC 0205: Text field focus

- Baseline `31bbaa42`, Dioxus 0.7.10
- Work in [M350](../../TODOs.md#m350-text-field-focus)

## Evidence

On the optimized site, open Input and Textarea at 375 × 660.
In Chromium 149, use the keyboard to focus the email and message
fields. In each language 11 of 33 presets fall below 3:1 against
the surrounding background. Pastel gives 1.37:1 for Default,
Soft and Ghost and 5.17:1 for the invalid email. Setting
`--dxui-focus: var(--foreground)` on the two normal fields
raises the minimum across presets to 5.45:1.

## Decision for this version

Use the foreground as the fallback for the two primitives and
their independent CLI templates. Keep explicit `--dxui-focus`,
raised surfaces, destructive rings and caller classes. Changing
the shared palette would also recolor unrelated uses of `--ring`.
Test the primitives without any example classes in scoped CSS.

The published 0.11.0 fields use `ring-ring` and `outline-none`.
Scope compatibility styles to the two copied examples and allow
room for the outline at the viewport edges. Remove those styles
when both published installation modes pass the same focus checks
without them.

## Acceptance

Measure the three variants and invalid states in both languages
across 33 presets. Require 3:1 or better. Check Tab, blur, disabled
fields, the 140 to 141 character boundary, both forced palettes,
large text and RTL. Verify crate and source installs under strict
CSP, including the published release. Record the optimized cost.
