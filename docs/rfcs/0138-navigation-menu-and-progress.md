# RFC 0138: Navigation Menu and Progress

- Baseline `25ff8306`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M283](../../TODOs.md#m283-navigation-menu-and-progress)

## Progress

The [baseline](../roadmap.md#m283-baseline) has separate calculations
for the indicator and the accessible value. Normalize the range once.
For an invalid maximum, render an empty bar on the default 0–100 scale.
Treat NaN as zero and clamp values to the range, including infinities.
Check SSR with zero, negative, nonfinite and fractional inputs. Show
three of five files as 3 out of 5 and fill 60% from the inline start.
Keep all tones, sizes and overrides. Test forced colors, reduced motion
and local motion off. Keep Progress free of scripts and new dependencies.

## Navigation

In Chrome 159 and WebKit 26.5, open Solutions and leave the pointer on
Dashboards for 500 ms. The outer panel disappears. The nearest content
belongs to the inner menu. Keep the outer panel open while the pointer
is anywhere in its content. ArrowDown currently leaves focus on Solutions.
Enter the nested list and preserve its own arrow keys, native Tab order
and Escape return. Ignore keys during composition. Check pending hover
and focus requests after dismissal.

Keep disclosure buttons and plain links. Wrap the top row and let the
vertical list and panel stack when their combined width exceeds the
available space. Test long labels, RTL, Touch and visible keyboard focus.
Keep the crate and source templates in sync.

## Site and delivery

Use the existing theme, type scale and spacing. Keep destinations useful
in copied apps. Pair each progress track with a wrapping text row and
align amounts using tabular numerals. Preserve upload state on language
changes. Check all five examples in English and Chinese, both installation
modes, published 0.11.0 compatibility, scoped CSS, strict CSP and optimized
Pages. Repeat the [width survey](../roadmap.md#recheck-at-double-text-size).

## Component checks

Run `cargo test -p dioxus-shadcn --all-features --lib progress::tests`.
The baseline panicked at `clamp` for −1 and translated the indicator
by −39.999996% for 3/5. Both cases now pass. In the Web build, compare
the fill rectangle against the track width times the ARIA fraction.
Check the left edge in LTR and the right edge in RTL. All ten bars
matched within one pixel in Chrome 159 and WebKit 26.5. Both motion
opt-outs removed the width transition. Forced colors gave every track
a visible outline and a distinct fill.

Run `npm run verify:runtime-interactions` for the two navigation fixtures.
Before the change, Escape during composition hid Docs. After the change
the panel stayed open. Both browsers also kept Solutions open with the
pointer on Dashboards for 500 ms. ArrowDown moved to Web. Moving to
Mobile and entering with ArrowRight in LTR or ArrowLeft in RTL focused
the first link. Escape returned to Solutions.

A container query switches the horizontal panel to absolute positioning
at 28 rem. With containment alone, an inline flex parent gave the menu
zero width in both engines. An intrinsic size of 28 rem supplies 448 px
at the default font size and still lets a narrower parent constrain it.
The class merge check rejected the named container utility. The explicit
CSS shorthand also used by Timeline passed `npm run verify:class-merge`.
