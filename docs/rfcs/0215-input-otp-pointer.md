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

Review the integrated build against the original goals for selective
delivery, visual quality, motion and site usability. Run the complete
release gate against `v0.11.0`. Record the version recommendation
without changing the published version. After a green local review,
use a pull request, verify the merged revision and Pages deployment,
then exercise the public site before making the final release decision.
