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

## Browser results

The new check failed on the baseline at offset 4, where no slot
showed a caret. With the change, ArrowLeft moves the line from
the center of slot 4 to the leading side of `4` in slot 3. In a
full code, offsets 5 and 6 put the line on opposite sides of
the last digit. A range or a blur removes it. The ring stays
in place throughout. For an RTL run of digits, moving right
from offset 4 landed at 3 in Chrome and 1 in WebKit. The check
sets offset 3 explicitly for the RTL insertion case.

At 375 × 660, sample two adjacent columns of 13 pixels at the
center of the line and compare them with the slot background.
Check the empty position, a middle digit and both sides of the
last digit in 33 presets, both languages and both engines.
The lowest contrast was 5.45:1 in Valentine. The four additional
Chrome forced-color cases reached 21:1 in light and dark.

Across 160 Touch layouts at 320, 375, 530, 768 and 1366 px,
100% and 200% text, both directions and both languages, all
480 Tab returns showed the expected selection or empty caret.
All 1,440 hit points and 160 taps or clicks reached the input.
The 320 px example kept six digits inside the group at 200%.

Run `npm run verify:scoped-css` to check the line's width, logical
position and color on an invalid slot. Tab skips the disabled
input. For `A𐐀2`, `npm run verify:csp` checks that native offset 3
puts the caret before `2` in slot 2. The two inputs have independent
selections. See the [filter follow-up](../roadmap.md#next-candidate-for-m359)
for a case where cleaning the code changes the native position.

## Installation and size

Run `npm run verify:example-installs -- --run input_otp_basic` and
repeat with `--copy`. Both development installs passed under strict
CSP. Existing copies need the updated `input_otp.rs` and a Tailwind
rebuild. The slot uses `::after` for the caret. Review custom styles
that target the same pseudo-element.

The published 0.11.0 crate and CLI ran both English and Chinese
examples in Chromium 149 and WebKit 26.5. They retained native
editing without the visible caret. Physical devices, native
WebViews and screen readers remain untested.

Following the [delivery measurement](../../scripts/delivery-verify.mjs),
two builds per case agreed at gzip level 9. The native input alone
and with the unused `input-otp` feature both shipped 152,011 bytes
of JS and Wasm. A six-slot source copy grew from 229,018 to 229,223
bytes. The crate with only `input-otp` shipped 229,576 bytes.
The same six scan sources produced 4,449 bytes of scoped CSS, up
from 4,268. The broad scan produced 20,071 bytes. Optimized site
CSS grew from 49,480 to 49,641 bytes. Total site JS, Wasm and CSS
grew from 1,855,174 to 1,855,774 bytes.
