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

## Browser results

Four focused Rust tests and all eight bilingual checks on the
previous previews failed the new color assertions. At 375 × 660,
sample the two pixels just outside the left border at mid-height.
Compare each with the pixel 6 px outside the border. Keep the
lower ratio. In Chromium 149 all 330 samples across five previews,
33 presets and two languages reached 3:1. The minimum was 5.45:1
in Valentine. Pastel reached 18.10:1. The five previews include
both Select examples, Native Select and both Combobox examples.

For the four updated previews, contrast rose in 28 presets. It
fell in Abyss, Caramellatte, Dim, Luxury and Silk, with a minimum
of 7.88:1 in that group. The search example already specified
this focus color and its readings stayed the same.

Render the controls without example classes in separate SSR apps
with `dxui init --crate --scoped`. All four normal controls had
11 failing presets each on the baseline. The 132 new samples
passed. All 99 invalid measurements matched the baseline with
a minimum of 4.98:1 in Abyss. The scoped check also verifies the
raised surface and custom focus colors.

Chrome 159 passed 600 cases including light and dark forced colors.
WebKit 26.5 passed 200. The runs covered widths of 320, 375, 530,
768 and 1366 px, both languages, LTR and RTL, normal and double
text and 320 simulated taps on custom controls. After a pointer
action in WebKit, use Option+Tab and its reverse to restore keyboard
focus. Pressing Shift alone can leave `:focus-visible` inactive.

## Opening the grouped Combobox

The published 0.11.0 button opens with Enter. Development builds
also accept the arrow keys. On WebKit, pressing Arrow Down as soon
as the published list appeared and then pressing Enter left the
model unchanged. Waiting for placement allowed the selection.

To isolate the timing, click the trigger, dispatch Arrow Down in
the opening frame and read `aria-activedescendant` immediately
and two frames later. The first model was initially highlighted.
It lost its highlight in all 20 published crate trials across
Chrome and WebKit. All 20 controls with a settled panel passed.
The development build passed all 40 trials thanks to the existing
[opening key fix](0179-select-opening-keys.md). The browser check
now covers both early dismissal and keeping the list open through
placement. The snippet styles leave the 0.11.0 keyboard behavior
unchanged.

## Installation and cost

With one feature enabled at a time, render a normal and invalid
trigger or picker and include a plain input for Combobox. Compile
the scoped stylesheet, minify it with Lightning CSS and gzip at
level 9. These are byte counts for the entire fixture stylesheet.

| Feature | M351 | M352 |
| --- | ---: | ---: |
| `select` | 4,974 | 4,981 |
| `native-select` | 3,482 | 3,489 |
| `combobox` | 5,081 | 5,088 |

The combined fields fixture used 5,746 bytes with scoped scanning
and 19,771 bytes with broad scanning. The optimized Pages CSS
was byte-identical at 49,336 bytes gzipped. With the bilingual
docs and examples, total JS, Wasm and CSS increased from 1,846,229
to 1,847,303 bytes. No dependencies or features were added.

## Verification

Run `npm run verify:example-installs -- --run select_basic select_multiple native_select_basic combobox_groups`
and repeat with `--copy`. Both development modes passed the
standalone checks under strict CSP. Each feature also passed
its library tests and the Wasm check independently. For example,
run `cargo test -p dioxus-shadcn --no-default-features --features select --lib`.

Copy the displayed source, entry, manifest and install commands
for the four updated examples in English and Chinese. All 16
published 0.11.0 apps passed the focus checks and ordinary selection
under strict CSP in Chromium 149 and WebKit 26.5. These runs cover
both the crate and source modes. For the grouped model button,
use Enter, wait for placement, then use Arrow Down and Enter.
The opening frame limitation above still applies.

Formatting, Clippy, 809 workspace tests, registry, template parity,
`./scripts/generated-fixture-smoke.sh`, `npm run verify:scoped-css`
and `npm run verify` passed. The optimized Pages build passed the
117 route checks in English and Chinese at 320 and 375 px and the
static 404 check. Hydration, motion and 62 runtime fixtures passed.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. Touch and forced colors
were emulated. No physical devices, native WebViews or screen
readers were tested.
