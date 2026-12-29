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

## Component results

Run `cargo test -p dioxus-shadcn --all-features --lib -- accordion::tests`.
The new test failed on alignment before the fix. All eight pass.
Repeating the long word check gives a 206 px trigger and panel with
206 px scroll widths in both browsers. Chrome draws a solid 2 px
outline in forced colors. Both browsers report `text-align: start`
and no transition with reduced motion. Both leave the two simulated
composition events uncanceled and focus the next trigger on a normal
ArrowDown. The multiple panel example still needs 270 px at this point.

## Selective delivery

Repeat the [paired builds](0139-item-and-kbd.md#selective-delivery)
with one open Accordion item, an Install trigger and a Run dxui init
panel. Add a Verified badge and an Expand all button as siblings.
Both fresh links matched for each case. The totals cover optimized
Wasm and bundled JS at gzip level 9.

| Rendered | Features | Bytes |
| --- | --- | ---: |
| Accordion | accordion | 213,446 |
| Accordion | accordion, badge, button | 213,460 |
| Accordion and Badge | accordion, badge | 215,308 |
| Accordion and Button | accordion, button | 240,343 |
| All three | accordion, badge, button | 241,689 |

Leaving Badge and Button enabled but unused cost 14 bytes in this
fixture. Rendering both added 28,229 bytes with those same features.
These numbers exclude CSS and the rest of the example code.
