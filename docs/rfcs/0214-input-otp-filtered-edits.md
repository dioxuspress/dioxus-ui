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
