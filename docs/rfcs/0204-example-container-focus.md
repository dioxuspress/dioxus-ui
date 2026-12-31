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

## Browser results

All four English and Chinese checks failed on the old colors.
The new checks verify the focused input and sample the indicator
on its parent. Setting `--foreground` to teal changes the ring
or outline. Setting `--dxui-focus` to navy takes precedence.
Tab restores the original shadow on the palette. Disabling the
picker removes the label outline.

In Chromium 149, compare the middle of the left edge with a
pixel 6 px outside the parent. Sample the first two pixels for
Command and pixels 3 and 4 for the file label. At 375 × 660 the
lowest of 132 measurements across 33 presets and both languages
was 5.45:1 in Valentine. Pastel reached 18.10:1. The sweep found
no low contrast text or axe violations.

Chrome 159 passed 240 cases including both forced color palettes.
WebKit 26.5 passed 80 cases. These covered both languages, LTR
and RTL, normal and double text and widths of 320, 375, 530, 768
and 1366 px. The runs included 120 simulated taps on the search
and file inputs.

On macOS WebKit, tapping a native file input moves focus away
before the chooser returns. A plain HTML input and the dropzone
behaved alike. The label outline follows focus. Enter and Space
retained keyboard focus. Do not force focus back after a tap.

## Published version

At 320 px the 0.11.0 command palette filled the full width and
started at the top of the viewport. Chromium reported no outline
on either the input or the highlighted option in forced colors.
Reserve 4 px at the edges at the default font size. Include
explicit outline styles in the copied example. The input and
highlighted option now have 2 px inset outlines in forced colors.

## Cost

With gzip level 9, optimized Pages CSS grew from 49,275 to
49,284 bytes. The combined JS, Wasm and CSS grew from 1,845,635
to 1,845,792 bytes. No new installation features or dependencies.

## Verification

Formatting, Clippy, 804 workspace tests, registry, template parity
and `npm run verify` passed. The optimized Pages PR check covered
117 routes in English and Chinese at 320 and 375 px.

Run `npm run verify:example-installs -- --run command_palette file_input_dropzone`
and repeat with `--copy`. Both modes passed native and Web checks,
including bilingual clipboard checks, filtering, command selection,
file size and extension validation, disable and re-enable.

Copy the displayed source, manifest, Web entry and commands from the
optimized Pages build in each language and mode. All eight apps with
the published 0.11.0 crate or CLI passed in Chromium 149 and WebKit
26.5 under strict CSP. Check the field and highlighted command in
forced colors in Chromium. Check file acceptance and rejection in
both engines.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. Touch and forced colors
were emulated. No physical devices, native WebViews or screen
readers were tested.
