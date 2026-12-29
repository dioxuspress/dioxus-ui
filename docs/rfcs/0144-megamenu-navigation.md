# RFC 0144: Megamenu navigation

- Baseline `9dc6bdbc` on Dioxus 0.7.10
- Work tracked in [M289](../../TODOs.md#m289-megamenu-navigation)

## Reproduction

Open `/components/megamenu` at 320 × 760 in English and Chinese.
Press Enter on the trigger. Chrome 159 and WebKit 26.5 keep the page
at 320 px with default text. At 200% the closed trigger exceeds the
206 px preview by 36 px. Opening it grows the document to 426 px.
One column requires 288 px before padding in a 254 px panel.
Escape on the trigger keeps focus. Escape on the first link loses it.

## Component

Use the native button and eight ordinary links in Tab order. Remove
the menu popup claim. Point the expanded button at the mounted panel
with a stable per-root ID. Honor paired attribute overrides in SSR.
On Escape inside an open disclosure return focus to the mounted
trigger and leave an outer disclosure open. Ignore IME composition.
Keep the current public props, mounting rules and safe link filter.

Let the host allocate width to the root. Bound the absolute panel
by that width, align to inline start and fit the columns to the
space available. Wrap long labels, allow vertical scrolling and keep
focus visible in forced colors. Respect both motion opt-outs. Check
the standalone feature and CLI copy for helper cost and parity.
Keep the interaction local to the disclosure. Revisit global dismissal
if tabbing out obscures the next control in the working example.

## Example

Use the site's existing popover, foreground, border and accent tokens
with the site's sans type. Align three groups by heading and stack
them in narrow containers. Give the button a visible open state and
each link a touch target. Check all eight destinations from installed
apps, including the language query. Test long text, both directions,
Tab, Escape and a language change while open. Preserve compatibility
with 0.11.0 and separate published behavior from component fixes.
Repeat the [preview survey](0143-countdown-and-collapsible.md#preview-survey)
and check open panel bounds independently.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features megamenu --lib -- megamenu::`.
Three new cases failed on the baseline. A separate check caught
a missing panel class during implementation. All five tests now
pass, including custom IDs and an override of the panel position.
Run `npm run verify:example-installs -- --copy megamenu` to build
the isolated host and Wasm copies and check them with `dxui doctor`.

After `dxui init` and `dxui add megamenu`, the eight Rust files total
125,039 bytes. Against the M288 template, the component grows by
1,254 bytes. The ID and attribute helpers add 1,127 bytes plus
47 bytes of declarations when both are new to the app. No script
or runtime dependency is required.

In that copy, put a trigger, heading and link with long unbroken
labels in a 176 px RTL host. Nest a second disclosure in the first
panel. Chrome 159 and WebKit 26.5 kept each label within its box
under strict CSP. On the nested link, Escape during composition kept
both panels open. Two further Escape presses returned focus to the
inner and outer buttons in turn. Both motion opt-outs disabled the
transition. Chrome showed a 2 px solid outline in forced colors.
Native WebViews were not exercised.

## Example results

Run `npm run verify:site -- --artifact <pages-dir> --webkit-search`.
The baseline failed the expanded panel reference check. In Chrome
159 and WebKit 26.5, the updated desktop preview has three columns.
At 320 px with 200% root text it has one column. Opening the panel
keeps both the preview and the document at 206 and 320 px respectively.
Escape returns focus from the links in both languages. Changing the
language while open preserves the panel ID and updates all eight
links. The example uses normal flow so Tab after the final link
lands on the visible installation summary.

With the closed preview vertically centered, opening it moved the
button up 29 px on desktop. A second click at the original center
missed. Aligning this preview to the start of the grid kept the
button stationary at both 1280 and 320 px in both languages. This
rule applies only in the documentation site.

Inspect the actual lines at 200% text. With proportional padding
the last letters of “components” and “Megamenu” each occupied a line
alone. Limiting horizontal padding to 8 px on the button and 12 px
on the panel gives the button two lines and each link one. The
button and links keep a minimum height of 44 px at default text.
All text ranges stayed inside the preview across 70 widths from 206
to 620 px in 6 px steps, in LTR and RTL at both text sizes with
0.12 em letter spacing and 0.16 em word spacing.

The open example passed the site's contrast and axe checks for all
33 presets in Chromium at 1366 px in English and 320 px in Chinese.
The optimized site's combined CSS, JS and Wasm grew by 2,610 bytes
at gzip level 9, from 1,717,654 to 1,720,264.

## Installation cost

Use `npm run verify:example-installs -- --run megamenu_columns`
and repeat with `--copy`. The example requests only `megamenu`.
Copy the source, entry point, manifest and install commands from
optimized Pages in both languages. With edition 2024, the published
0.11.0 CLI and registry crate produced four running apps under
strict CSP in Chromium and WebKit. All eight destinations include
the selected language. The published components still need the new
source for Escape focus restoration.

Compare the local Chinese recipe at 206 and 700 px with the panel
open, in LTR and RTL, with and without forced colors. The 18 elements
matched in layout and computed styles in Chromium. Removing
`megamenu.rs` from the scoped scan changed the layout.

| Tailwind scan | CSS bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,245 |
| Scoped crate | 4,733 |
| Source copy | 4,553 |

Run `npm run verify:delivery` separately. For the app rendering just
Button, enabling all 102 features added 54 gzip bytes across JS
and Wasm in both builds. This measures unused component code.
Tailwind still needs a scoped scan to limit CSS.

## Preview survey

Repeat the [M288 survey](0143-countdown-and-collapsible.md#preview-survey)
at 320 px with 200% root text. All 102 component pages stayed at
320 px in both languages in Chrome and WebKit. The number of initial
previews with local horizontal overflow dropped from six to five
in English and seven to six in Chinese. The remaining widths were
unchanged.

| Preview | Chrome excess in px | WebKit excess in px |
| --- | ---: | ---: |
| Carousel vertical | 25 | 25 |
| Empty search, Chinese only | 11 | 9 |
| Message thread | 7 | 7 |
| Mockup frames | 9 | 9 |
| Radial Progress | 18 | 18 |
| Typography article | 11 | 16 |

The width check alone misses clipped lines. See the [vertical
Carousel follow-up](../roadmap.md#next-candidate-for-m290) for the
text range measurements.
