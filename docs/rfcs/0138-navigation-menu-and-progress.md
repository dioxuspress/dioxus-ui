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
