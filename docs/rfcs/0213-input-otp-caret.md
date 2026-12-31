# RFC 0213: Input OTP caret

- Baseline `1221b36c`, Dioxus 0.7.10
- Work in [M358](../../TODOs.md#m358-input-otp-caret)

## Evidence

In the Pastel example at 375 × 660, enter `1234`. Leave with
Shift+Tab, return with Tab and press ArrowRight to collapse the
[selection](0212-input-otp-selection.md). Compare this position
with one ArrowLeft. Chrome 159 and WebKit 26.5 report offsets
4 and 3. Across both languages the screenshots differ by at
most one RGB level. The ring still marks slot 4. Yet typing
`9` gives `12349` or `12394`. Backspace at offset 3 removes `3`.

## Decision for this version

Extend the existing selection listener in the crate and the CLI
template. For a focused, collapsed selection, mark one slot in
the same root. Use its logical start edge before a character,
the center of the first empty slot at a partial end, or the
last slot's logical end edge after a full code. Count Unicode
scalars up to the native UTF-16 offset. Hide the mark on blur
and when a range is selected.

Use a static current-color line in the slot's pseudo-element.
Keep the native single tab stop, group outline, validation and
progress rings, SSR structure and public API. This needs no
timer, dependency, additional listener or per-slot input. The
browser continues to place the caret and perform edits.

## Acceptance

Check insertion, deletion and replacement at the start, middle
and end. Distinguish both sides of the last digit of a full
code. Test a non-BMP letter and two independent inputs. Exercise
both installation paths, the bilingual site, scoped CSS, forced
colors, RTL, Touch and 200% text. Check at least 3:1 contrast
against the slot in every preset. Measure the change with and
without the component and explain the 0.11.0 boundary.
