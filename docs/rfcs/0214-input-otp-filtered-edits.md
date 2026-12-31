# RFC 0214: Input OTP filtered edits

- Baseline `e9fc865a`, Dioxus 0.7.10
- Work in [M359](../../TODOs.md#m359-input-otp-filtered-edits)

## Evidence

The [visible caret](0213-input-otp-caret.md) exposes a jump when
the script writes a cleaned string back to the native input.
In the six-digit demo, place the caret before `3` in `1234`.
Chrome 159 and WebKit 26.5 agree in both languages.

| Edit | Code | Offset | After typing `9` |
| --- | --- | ---: | --- |
| Type `5` | `12534` | 3 | `125934` |
| Paste `5-` | `12534` | 5 | `125349` |
| Type `-` | `1234` | 4 | `12349` |

## Decision for this version

Keep the existing input listener in the crate and CLI template.
Apply the same mode and length limit to the whole value and to
the prefixes ending at the native selection boundaries. Count
the retained characters in Unicode scalars for the code limit.
Use UTF-16 units to restore the range and its direction after
writing a cleaned value. Leave an already valid edit alone.

This preserves the existing first-`length` rule even when an
insertion in a full code drops trailing characters. No new
input handler, application state, dependency or public API is
needed. Pointer placement is a separate question.

## Acceptance

Compare the control and the two failing edits in the bilingual
site and in both standalone installs. Check replacement and
truncation, Backspace, a backward range, non-BMP letters and
the resulting caret and selection markers. Verify strict CSP,
generated copies, the current feature boundary and size.

## Browser results

The regression check on the baseline expected offset 2 after
`-` and received 4. Now the rejected character leaves offset 2
intact and typing `9` gives `12934`. Pasting `5-` puts the caret
after `5`, just like typing `5`. Both give `125934` after `9`.
Replacing `34` in `123456` with `7-89` produces `127895` at
offset 5. The caret stays before the remaining `5`.

Chrome 159 and WebKit 26.5 passed 528 edits in the Touch example.
Each engine exercised 11 cases at 320, 375 and 1366 px, 100% and
200% text, both directions and both languages. Tests covered
rejected letters, non-ASCII digits, emoji, separators, selection
replacement, insertion at capacity and pasting into an empty field.

Under strict CSP each engine also checked 282 synthetic input
events on the text fixture. For nine strings including `A-𐐀-2Z`,
`𐐀𐐁𐐂𐐃`, `-４-中-0-` and the empty string, try each ordered
pair of character boundaries with forward and backward selection.
Compare native offsets with the lengths of separately cleaned
prefixes. Check direction for every surviving range. In a keyboard
check starting with `A𐐀2`, rejecting `-` before `2` kept offset 3.
Backspace removed the entire letter and pasting `5-` gave `A52`
with the caret before `2`.

Run `npm run verify:csp` for the backward selection and Unicode
regression. Run `npm run verify:example-installs -- --run input_otp_basic`
and repeat with `--copy` for the numeric example. Both development
installs passed. Pressing a specific slot remains a
[separate issue](../roadmap.md#next-candidate-for-m360).

## Installation and size

The script maps both offsets during a single pass and stops at
capacity. The component signature, markup, style classes and
dependencies are unchanged. The published 0.11.0 crate and CLI
reproduced `12349` and `125349` in the English and Chinese
standalone examples with Chromium 149 and WebKit 26.5. Regenerate
`input_otp.rs` from the updated CLI for a source copy. Physical
devices, native WebViews and screen readers remain untested.

With the [delivery measurement](../../scripts/delivery-verify.mjs),
two builds per case agreed at gzip level 9. JS and Wasm for the
six-slot copy grew from 229,223 to 229,303 bytes. With the crate
and only `input-otp` enabled, they grew from 229,576 to 229,653.
The native input shipped 152,011 bytes both with and without the
unused feature. Site JS, Wasm and CSS grew from 1,855,774 to
1,856,069 bytes. The CSS file was identical.
