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

## Example results

Run `npm run verify:site -- --artifact <pages-dir> --webkit-search`.
The timer uses a two by two grid below 15 rem of available width.
It keeps one row at 262 px with default text. In 206 px with 200%
text, both compact and labeled times fit. Adding 0.12 em letter
spacing and 0.16 em word spacing initially widened the compact
clock to 210 px. Dropping separator padding below 8 rem kept it
within the available width. After each of four language switches
both displays agreed, the inline width stayed constant and one
timeout remained. Navigating away left zero timeouts.

In the disclosure, compare the trigger's position before and after
Enter. With a wrapping header alone, the shorter label moved up
28 px in some widths. Both labels now size one grid cell. Only
the current label is visible and exposed to assistive technology.
The trigger stayed on its row across 53 widths from 206 through
414 px in 4 px steps, in both languages at Default and Touch.
The text ranges for all three repository names stayed inside the
preview at 320 px with both font sizes.

Both pages passed the site's contrast and axe checks for all 33
presets in Chromium, with the disclosure open. Check English at
1366 px and Chinese at 320 px with reduced motion.

### Installation cost

Use `npm run verify:example-installs -- --run countdown_sale collapsible_basic`
and repeat with `--copy`. The examples each request one component.
Only the countdown example adds `gloo-timers`, on Web.

The local checks passed in both modes. Copy the source, entry
point, dependency list and install commands from optimized Pages
in each language. Use CLI 0.11.0 with edition 2024 and check
that Cargo resolves the registry's 0.11.0 in crate mode. All
eight apps ran under strict CSP in Chromium and WebKit. The
explicit `dir` in the example also keeps the numeric order with
the published component. The component fixes require the updated
crate or templates.

Compare CSS bytes at gzip level 9 in the Chinese recipes with the
panel open at Touch. Use `dxui init --crate`, `dxui init --crate --scoped`
and `dxui init --copy` followed by the example's add command.

| Example | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Countdown | 19,173 | 3,671 | 3,442 |
| Collapsible | 19,054 | 4,126 | 4,107 |

The three scans gave matching layout and computed styles in
Chromium at 206 and 700 px, LTR and RTL, with and without forced
colors. Removing the component's source line from each scoped
scan changed the result. The optimized site's combined CSS,
JS and Wasm grew by 1,902 gzip bytes, from 1,715,752 to 1,717,654.

## Preview survey

Repeat the [M286 survey](0141-accordion-and-example-reflow.md#preview-follow-up)
in both languages at 320 px with 200% root text. Chrome 159 and
WebKit 26.5 both found the following local overflow in the initial
state. The document itself stayed at 320 px on all 102 routes.

| Example | Chrome excess in px | WebKit excess in px |
| --- | ---: | ---: |
| Carousel vertical | 25 | 25 |
| Empty search, Chinese only | 11 | 9 |
| Megamenu columns | 36 | 36 |
| Message thread | 7 | 7 |
| Mockup frames | 9 | 9 |
| Radial Progress | 18 | 18 |
| Typography article | 11 | 16 |

Opening [Megamenu](../roadmap.md#next-candidate-for-m289) also
exposes a page overflow and a keyboard focus issue.
