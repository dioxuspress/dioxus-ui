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

## Additional widths found by the site check

Run `checkExampleLayout` before `checkNavigation` in Chromium 149.
After opening the Chinese Dialog page at 640 px with 200% body zoom,
a later 320 px page lays out the word `notifications` at 172.59 px
instead of 153.52 px. Both report a computed font size of 28 px.
A fresh page with only the axe audit uses 153.52 px. Zoom alone
reproduces the wider text. This is an observation on this machine.
Use both sequences and keep the same width limit.

The full check failed on Alert at 332 px, Label at 334, Radio Group
at 328, Slider at 322 and Stack at 321 in English. Chinese also
exposed the validation email on Input at 329 px. Include these cases
in the reflow task. Allow long labels and addresses to break, give
the pricing cards and alerts room for descriptions, and move slider
tracks to separate rows when necessary. Keep overlay and stack
effects visible. Check the preview boxes as well as the page.

## Site results

The new document check passed on the nine pages after the first
round of changes. The preview check still failed on Chinese
`checkbox_basic` at 216 px in 206 px. The label `默认（中号）`
took 168 px in a 158 px slot. `中号 · 默认` uses 137 px on the same
machine. The [navigation check](../quality-gates.md#ci-plan) now
passes both sequences. It checks document width on all 102 component
routes and preview width on the nine pages changed here.

In Chrome 159 and WebKit 26.5, run the 14 changed examples at 23
viewport widths from 320 to 1440 px, both languages and directions,
and all three density choices where available. Use 100% to 200% root
text in 25 point steps and repeat 200% with `0.12em` letter spacing
and `0.16em` word spacing. Expand all the installation steps.
All 23,184 samples per browser fit the page and preview widths
(including repeated samples where density is fixed).

A separate check of descendants flagged the expanded Touch targets
inside Label and Radio Group and the line height of Alert titles.
At 320 px all 144 hit points per browser reached the switch or
radio controls. The nine titles kept visible overflow and sufficient
space above the following text. Repeat at both 100% and 200% with
extra spacing. For Accordion and Checkbox, tap the corners and
center of a 44 px square with `data-dxui-motion="off"`. All 180
trigger taps and 60 add-on taps per browser changed state. Check
the open panels across a language switch and press ArrowRight with
the release table focused. The date comes into view with the page
still at horizontal offset zero.

The nine pages passed contrast and axe checks in both languages
across all 33 presets in Chromium. Browser automation covers keyboard,
simulated touch and accessible names. Physical devices and screen
readers still need a separate check.

## Installation and CSS

Run the [isolated apps](../quality-gates.md#ci-plan) in both modes.
Repeat with the published 0.11.0 crate and CLI, taking both languages
from the clipboard. All 24 published combinations opened under strict
CSP and responded in Chromium and WebKit. Also compile the other
eight changed examples from both clipboard modes with the local CLI.

Compare the computed styles and geometry of the six Touch previews
at 206 px with double text and at 700 px with regular text. Repeat
in both directions, with and without forced colors. The local broad
crate scan, scoped scan and source copy matched in Chromium. Dropping
the main component from each scoped scan changed the result. The
table gives CSS bytes at gzip level 9.

| Example | Crate | Scoped | Copy |
| --- | ---: | ---: | ---: |
| Accordion FAQ | 19,138 | 3,993 | 3,969 |
| Installation steps | 19,138 | 5,292 | 5,235 |
| Bordered checks | 19,162 | 4,728 | 4,684 |
| Release states | 19,085 | 5,396 | 6,785 |
| Add-on cards | 19,167 | 5,331 | 5,254 |
| Checkbox sizes | 19,059 | 4,475 | 4,411 |

For the entire optimized site, CSS, JS and Wasm together grew from
1,710,823 to 1,715,484 bytes at gzip level 9. The release example
still copies several unused modules. See the
[CLI measurements](../roadmap.md#next-candidate-for-m287).

## Preview follow-up

At 320 px and 200% root text, compare each `[data-site-example-preview]`
scroll width with its client width. Flag a difference over 1 px.
Chrome and WebKit both flagged Carousel (vertical), Collapsible,
Countdown, Megamenu, Message, Mockup, Radial Progress and Typography
in both languages, plus Empty search in Chinese. For example, the
last Countdown value extends 39 px into the 57 px between the preview
and the viewport edge. Inspect local scroll areas separately.

Also check text controls outside tables where scroll height exceeds
client height by over 3 px. Ten English previews and nine Chinese
previews had at least one match. Check visible labels and focus
outlines before treating matches as clipping. A visually hidden file
input label and a button with visible overflow can both trigger
this measurement.
