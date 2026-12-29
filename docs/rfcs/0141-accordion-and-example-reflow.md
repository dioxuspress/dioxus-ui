# RFC 0141: Accordion and example reflow

- Baseline `f63a6524`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M286](../../TODOs.md#m286-accordion-and-example-reflow)

## Component plan

The [width survey](../roadmap.md#m286-baseline) leaves three pages.
Replace both the first FAQ trigger and its open region with
`UninterruptedWordTest` at 320 px and 200% root text. The 206 px
trigger needs 291 px and its clipped panel needs 281 to 282 px.
Wrap long text in both defaults. Keep caller overrides, align to the
start edge in either direction and respect both motion preferences.
Use the existing focus tokens and a forced colors outline. Chrome 159
currently draws neither a shadow nor an outline in forced colors.

Focus the first trigger. Dispatch a bubbling, cancelable ArrowDown
with `isComposing` or key code 229. Chrome and WebKit 26.5 both
cancel it and move focus. Guard the shared keyboard handler before
it chooses the next item. Run normal navigation, activation and
disabled item checks against the same handler and CLI copy.
Keep the current state model and public API.

## Example plan

Keep the site's type scale and semantic card, foreground, muted,
border and focus colors. Start-align headings and reserve space for
a disclosure indicator. Localize the FAQ, multiple panels and bordered
checks. Keep item keys stable across language changes. Render commands
as code. Let whole actions wrap in the multi-panel and release demos.
Keep table scrolling local. On narrow add-on cards give the description
its own line, retain the price and keep the checkbox linked to its
label and description. Measure Touch spacing before choosing padding.

Extend the existing 320 px title check to document width on every
component route in both languages. Check preview widths, button
heights, open states, local scrolling and card targets separately.
Exercise optimized Pages, theme presets, strict CSP, both local and
published installation modes and the scoped CSS scan. Keep Button
and Badge optional for readers who only install Accordion.
