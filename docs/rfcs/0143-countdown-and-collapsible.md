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

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features countdown,collapsible --lib -- countdown:: collapsible::`.
The baseline failed four new tests. The native button kept its initial
disabled state, the panel and trigger duplicated custom IDs in SSR,
long words had no break opportunity and the timer inherited RTL. All
13 tests now pass. Keep the default generated link, or supply both
ends of a custom link. When the app omits `dir`, Countdown supplies
`ltr`. The trigger uses the nearest root's current disabled state.

Run `npm run verify:example-installs -- --copy countdown collapsible`.
Both roots passed independent host and Web builds and doctor checks.
With `dxui init` followed by `dxui add countdown` the six Rust files
total 119,160 bytes. Against the baseline, the template adds 112
bytes and the shared helper and its declaration add 448. After
`dxui add collapsible` there are 11 files totaling 132,665 bytes,
including one copy of `default_attribute.rs`. Neither install adds
a clock dependency.

In a Web app with both copies, set `dir="rtl"` on a 176 px container
and put a long unbroken name in the trigger and panel. Use Enter,
disable the root from a second button, attempt a click, enable the
root and press Space. Chrome 159 and WebKit 26.5 kept the panel open
until Space. Both labels fit, the timer fields stayed in order and
reduced motion removed the transition. Chrome showed a 2 px solid
focus outline in forced colors.
