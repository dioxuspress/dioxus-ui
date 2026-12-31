# RFC 0204: Example container focus

- Baseline `432a54db`, Dioxus 0.7.10
- Work in [M349](../../TODOs.md#m349-example-container-focus)

## Evidence

At 375 × 660 in Chromium 149 with Pastel, focus Filter commands
or Choose files. Both parent indicators measure 1.37:1 in both
languages. The command input's outline is transparent and the
file input is invisible. Tab away and the indicators disappear.
In forced colors the development version outlines the command
input and active option. The published 0.11.0 classes include
`outline-none` for both, so verify the copied example separately.

## Decision for this version

Keep the palette ring and the label's 2 px outline and gap.
Use `--dxui-focus` with the same `--foreground` fallback as
[RFC 0203](0203-example-installation-focus.md). Check whether
the standalone palette needs space for its ring and explicit
forced color styles in 0.11.0. Keep the behavior of the
underlying listbox and dropzone. Revisit those primitives if
the existing forced command or dropzone tests fail without
the example overrides.

## Acceptance

Measure the visible parent while its input has focus and after
Tab. Require at least 3:1 across 33 presets. Check both languages,
text sizes, writing directions and forced palettes. Keep the
command highlight, selected value, empty state and keyboard file
picker usable. Verify rejection of unsupported and oversized
files, disable and re-enable, and both installation modes under
strict CSP including 0.11.0.
