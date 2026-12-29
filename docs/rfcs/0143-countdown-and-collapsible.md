# RFC 0143: Countdown and Collapsible

- Baseline `ac3ad919` on Dioxus 0.7.10
- Work tracked in [M288](../../TODOs.md#m288-countdown-and-collapsible)

## Reproduction

At 320 px, measure the text ranges inside each live preview in English
and Chinese. At 100% root text both examples fit in 262 px. At 200%
the preview is 206 px wide. Chrome 159 and WebKit 26.5 put the last
number 39 px outside Countdown and Show 15 px outside Collapsible.
Press Enter. The last repository extends 12 px past the right edge in
Chrome and 17 px in WebKit, even though the scroll width only grows
by 3 px. The panel clips the rest. Page width stays at 320 px.

## Components

Under an RTL ancestor the first and last fields of `2:10:24:59`
start at x = 1123 and 1043. Both browsers show seconds first from
the left. Keep the numeric sequence left to right by default and
respect an explicit direction in SSR and Web. Keep the clock in the
app. Check the cost of any shared helper in an isolated source copy.

The trigger still transitions for 150 ms with reduced motion and
local motion off. Follow Accordion for wrapping, focus and motion.
Exercise a change to `disabled` after mount. The context captures
the initial boolean. Check the native button separately from the root
and preserve controlled and uncontrolled state. Keep the same public
props, CLI templates and mounting rules. Test the default classes,
overrides, keyboard interaction, hydration and strict CSP.

## Examples

Size the unit grid from available space. Keep four fields on one row
when they fit and two columns at large text sizes. Let the disclosure
header wrap and allow breaks inside repository names. Keep both
examples usable with 0.11.0. Check labels, timer progress and the
open panel across language switches, focus on Enter and Space, and
timer cancellation on navigation. Run both install modes in English
and Chinese and repeat the [preview survey](0141-accordion-and-example-reflow.md#preview-follow-up).
Count local overflow separately from page width.
