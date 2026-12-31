# RFC 0212: Input OTP selection

- Baseline `fe463e04`, Dioxus 0.7.10
- Work in [M357](../../TODOs.md#m357-input-otp-selection)

## Evidence

Fill the Pastel example with `1234`, leave with Shift+Tab and
return with Tab. Include Option on macOS WebKit. Typing `9`
replaces the entire code. Return again with `1234`, press
ArrowRight and then Shift+ArrowLeft. Now `9` produces `1239`.
The [group outline](0211-input-otp-focus.md) and the ring on
the first empty slot look the same throughout. The native
selection is invisible under the transparent input.

## Decision for this version

Extend the existing input filter script in the crate and the CLI
template. Mirror the focused, nonempty range onto the matching
slots within the same root. Count Unicode scalars up to each
UTF-16 offset. Clear the highlight on collapse and blur. On Tab
return WebKit 26.5 reports `0..0` during focus and `0..4` by
the next frame, sometimes without a selection event. Read the
range again before paint.

Use the theme foreground and background in reverse for selected
characters. Keep the change immediate and use the system selection
colors in forced colors. Preserve the validation ring, SSR active
slot and group outline. Leave editing, selection direction, focus
and the single tab stop to the native input. No new runtime,
dependency, component prop or persistent selection state is needed.

## Acceptance

Check the three states with real keys on the English and Chinese
site and in both standalone installs. Check replacement, paste,
Backspace, blur, two independent inputs and a non-BMP letter.
Verify scoped CSS, invalid and disabled states, forced colors,
Touch, RTL and double text. Check for at least 4.5:1 text contrast
across the presets. Measure the shipped code for a consumer with
and without the component and document the 0.11.0 boundary.

## Browser results

On the baseline the browser check found zero highlighted slots
for `1234`. The SSR test also failed on the missing root and
slot markers. With the change, the ranges `0..4`, `4..4` and
`3..4` highlight four, zero and one slots respectively. The
unchanged active ring stays on the first empty slot. Only the
border transitions, so the foreground and background never fade
through the same color.

At 375 × 660 in Chrome 159 and WebKit 26.5, compare the three
states in both languages across 33 presets. Sample each of the
four slot backgrounds a quarter of the way across at mid-height,
then compare to the computed text color. All 132 sets reached
4.5:1 or better. Valentine had the lowest contrast at 5.45:1.
Four additional Chrome sets used forced colors. The system
highlight has 80% opacity here. After compositing, the light
palette measured 11.31:1 and the dark palette 8.73:1.

The Touch example passed 160 layouts at 320, 375, 530, 768 and
1366 px with 100% and 200% text, LTR and RTL, including Chrome
forced colors. For 480 Tab returns the selection matched the
empty, two-digit or six-digit value. All 1,440 hit points and
160 taps or clicks reached the input. From the end of `1234`,
Shift+ArrowLeft in LTR and Shift+ArrowRight in RTL selected
the last digit in both engines. Typing `9` gave `1239`.

Run `npm run verify:csp` to exercise two separate codes and
`A𐐀2` in text mode. Selecting UTF-16 offsets `1..3` highlights
the middle letter alone. At `3..4` inserting `-9` gives `A𐐀9`.
Backspace on the full selection clears the text code and leaves
the numeric one intact. A collapsed caret within a code still
has no position indicator. See the
[caret follow-up](../roadmap.md#next-candidate-for-m358).

## Installation and size

Run `npm run verify:example-installs -- --run input_otp_basic`
and repeat with `--copy`. Both development installs passed under
strict CSP. The published 0.11.0 crate and CLI ran the default
English and Touch Chinese examples in Chromium 149 and WebKit
26.5 with native selection and no highlight. Regenerate the
module and rebuild Tailwind to pick up the fix in source mode.
Physical devices, native WebViews and screen readers remain
untested.

With `npm run verify:scoped-css` the invalid border survived the
selection and Tab skipped the disabled input. The same six scan
sources produced 4,268 bytes of compressed CSS, up from 4,175.
The broad scan produced 19,906 bytes.

Following the [delivery measurement](../../scripts/delivery-verify.mjs),
each pair of builds agreed at gzip level 9. JS and Wasm for a
native input stayed at 152,011 bytes with or without the unused
`input-otp` feature. Rendering six slots and the native input
in source mode grew from 228,717 to 229,018 bytes. The current
crate with only `input-otp` rendered the control in 229,359
bytes. Optimized Pages CSS grew from 49,382 to 49,480 bytes.
Total JS, Wasm and CSS grew from 1,854,785 to 1,855,174 bytes.
