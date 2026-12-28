# RFC 0108: Combobox

- Baseline `8d358a0b`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work tracked in [M253](../../TODOs.md#m253-combobox)

## Reproduction

Center the Touch model button on the optimized site at 320 × 380.
Click and press ArrowUp. Chrome 159 shows the last option at 100%
text. At 200% its bottom reaches y = 649. WebKit 26.5 leaves focus
on the preview tab panel and scrolls the page by 14 px. In both
engines the framework results at 200% extend from y = 8 to 466,
covering the input at y = 146 to 234. Filtering to two rows leaves
the top edge at 8 and the bottom at 202.

Start a fresh search with `y`, highlight Yew, clear the text and press
ArrowDown. Yew and Dioxus share one ID. Sycamore and Leptos share
another. The input now points at Leptos while Sycamore is highlighted.
An Escape during composition dismisses the list. Typing `missing`
puts a message inside the listbox and fails axe `aria-required-children`.

## Plan

1. Keep the single anchor, existing flip rules and initially empty
   highlight. Use the free space beside it for Combobox. Reposition on
   result size changes. Scroll the inner list, wrap long options and
   respect explicit classes. Keep focus on the button after a click.
   Give the button arrow opening, Home, End, Space and prefix search.
   Keep native text editing on the input. Preserve IME keys and stable
   unique option IDs across filtering and reopening. Share the fixes
   with source copies. Check both browsers and the other listbox users.
2. Localize both examples, keeping model names, selection and typed
   text. Use the existing semantic field and popover tokens, left-aligned
   labels, a fluid column and a visible selection summary. Put the
   empty hint beside the list, announce result counts from a persistent
   status region and test recovery. Retain the `combobox,label` feature
   set in both Web entries. Compare with the published 0.11.0 builds.

Run the site check with `--webkit-search`, the interaction, CSP,
hydration and template checks, and both `verify:example-installs --run`
modes. Check enlarged text, Touch and the active optimized assets.
Revisit a separate placement implementation only if the anchored
tests still fail with the measured space and result resize handling.
