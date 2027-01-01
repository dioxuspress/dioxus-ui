# RFC 0215: Input OTP pointer placement

- Baseline `46485b0e`, Dioxus 0.7.10
- Work in [M360](../../TODOs.md#m360-input-otp-and-release-review)

## Evidence

With `123456` in the Touch example, pressing the center of slots
two through six placed the caret at the end in all 80 trials on
Chrome 159 and WebKit 26.5. The transparent input does not share
the spacing of the visible slots. Chrome also forwards a label
click with a click count of one, without a pointer down on the field.

## Decision for this version

Keep the single native input in the crate and source copy. On a
direct primary click or tap, find the nearest visible slot in the
same root. Use its leading or trailing half, reversing the physical
sides in RTL. The center goes after the digit. Either edge of the
separator means offset three. Clamp to the entered code and convert
the slot boundary to a UTF-16 offset before setting the native caret.
Read geometry only for eligible clicks. Keep native focus, mobile
keyboard activation, labels, modified clicks and text selection.
No new props, dependencies, document listeners or per-key layout work.

## Acceptance

First reproduce a wrong middle edit on the previous build. Exercise
both halves, gaps, empty slots, non-BMP letters, selection and the
next edit in both directions. Check both install modes, the bilingual
site, narrow viewports, double text, touch and strict CSP.

## Pointer results

The old build showed the end marker after a click before the third
digit. A first fix missed a one-pixel mouse move. The final handler
allows four CSS pixels of drift and leaves any native range intact.
WebKit selected a character on a one-pixel horizontal drag at double
text, so the shared click check exercises vertical drift separately.

Chrome 159 and WebKit 26.5 each passed 864 direct presses on the
optimized site. The matrix used English and Chinese, LTR and RTL,
320, 375 and 1366 px, 100% and 200% text, mouse and emulated touch,
and three points in each of six slots. Inserting `9` before the
third digit produced `12934`. The separator produced `12394`.
Double-click selection and label focus survived. Synthetic cancellation,
context menu and modifier events left the range intact. Fifty input
events per engine read zero slot rectangles.

Both `verify:example-installs` modes passed for `input_otp_basic`.
The strict CSP and ordinary runtime checks verified UTF-16 offsets
1 and 3 around `𐐀`. Site JS, Wasm and CSS together grew by 798 gzip
bytes over M359. CSS stayed at 49,641 bytes. This run did not cover
hardware keyboards on phones, native long-press menus or screen readers.
The [Android follow-up](0216-optimization-plan.md#physical-android-chrome)
later confirmed paste from the native long-press menu.

## Integration review

Review the integrated build against the original goals for selective
delivery, visual quality, motion and site usability. Run the complete
release gate against `v0.11.0`. Record the version recommendation
without changing the published version. After a green local review,
use a pull request, verify the merged revision and Pages deployment,
then exercise the public site before making the final release decision.
