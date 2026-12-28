# RFC 0112: Popover

- Baseline `b9fa32cd`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M257](../../TODOs.md#m257-popover)

## Reproduction

Open each Popover preview at 320 × 380 with Touch density. In
Chrome 159 and WebKit 26.5 the panels fit at normal text size.
At 200% the right edges are at 584 and 520 px. The filter panel
ends at y = 467. Applying viewport bounds, wrapping and scrolling
in the browser moves both right edges to 312 and the filter bottom
to 372. The latter needs 497 px of content inside 362 px.

Focus Width and press Escape. Both browsers report the body after
the panel closes. Editing Width only changes the input. The filter
summary changes before Apply. Neither preview changes language.

## Plan

1. Keep the 8 px placement inset in the Popover classes. Allow
   overrides. Restore focus to a real trigger when closing from
   inside, without moving focus on open, on outside interaction or
   when a controlled parent keeps the panel open. Check a virtual
   rectangle, composition, Tab, resizing and both writing directions.
   Use the existing anchored script and teardown. Test the crate,
   CLI template, generated copies, strict CSP and hydration.
2. Give the examples useful results, in English and Chinese. Keep
   local state through language changes. Check the clipboard on
   both Web installation paths with the current and released code.
   Compare scoped CSS and the optimized site, including WebKit.

## Preview design

Show a strip of typeset lines with a width guide and a tabular
percentage. Keep the edit control beside the reading. Accept only
whole percentages from 1 through 100. Keep the last valid reading
during incomplete input and explain the allowed range in the panel.

Pair the filter button and its count with a short list of named
records. Align statuses at the inline end. Stage checkbox changes
and Reset until Apply. Dismissing the panel discards edits. An
empty selection shows every row.

Use the site's sans face and semantic background, foreground, muted,
primary and border colors. Keep the blueprints and rows legible
on narrow screens with Touch enabled and long translated labels.
