# RFC 0147: Navbar and Footer reflow

- Baseline: `6695810d`, Dioxus 0.7.10, published consumers on 0.11.0
- Work: [M292](../../TODOs.md#m292-navbar-and-footer-reflow)

## Reproduction

Repeat the [navigation checks](../roadmap.md#next-candidate-for-m292)
before focusing any element. At 320 px in Chrome and WebKit the
first Navbar preview and its scroll area both measure 262 px.
Its wrapper clips Docs and Sign in by 50 and 121 px. With 200%
text the latter reaches 527 px beyond the preview. All three
Footer examples lose links at 200%. A 206 px copy of the first
Footer inside a 1366 px viewport still uses three columns, with
the last link ending 165 px beyond the footer.

## Layout decision

Keep the slots in source order and the center between equal
flexible ends when space permits. Wrap the row and the individual
slots, cap them at the container width and let an oversized word
break. In a 262 px test frame `overflow-wrap: anywhere` on the
bar shrank the brand to 14 px wide and 180 px tall. With
`break-word` the brand kept its intrinsic width on its own line.
Leave nested groups and fixed child widths to their owners.

Size the Footer grid from the space available to the footer.
Use auto-fit with a preferred minimum of 11 rem, capped at 100%.
Keep centered mode in one column and scale inline gutters down.
Keep the existing type scale, semantic colors, borders and density
controls. Test overrides, isolated features, source parity, long
identifiers, RTL and desktop alignment. No new API or dependency.

## Example decision

Keep the six examples usable when copied with 0.11.0. Use real
guide, component and block destinations that work from a separate
app. Keep the language in the URL. Check each path against the
local Pages build, including reference fragments after mounting.
Preserve the Calendar keyboard link in Markdown and in the site.

Keep actions local and reversible. Let visitors filter links and
validate a newsletter address without sending data. Change
language with values and actions in progress. Check keyboard
access, focus, Touch targets, text ranges and field bounds at
320 and 1366 px, including double text. Repeat both installation
modes, the preset checks and the preview survey.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features navbar,footer --lib -- navbar:: footer::`.
Three layout checks failed on the previous components. All four
tests pass with the new defaults. Callers can set `flex-nowrap`
on a bar or individual slot, override column count with
`grid-cols-2` and adjust spacing and wrapping independently.

Use the compiled site CSS and the root and slot classes on plain
elements, with direct links in the center. At 206 px, 72 unbroken
letters still needed 698 px after capping the slot. Constraining
direct children with `:where()` fixed that case and left a link's
explicit `max-w-xs` intact. Test both components at 206, 262, 320,
470, 640, 806 and 1250 px, at normal and double text, in LTR and
RTL, with the original and long labels. All 56 cases per component
fit in Chrome 159 and WebKit 26.5. At the two widest sizes with
normal labels and text, the middle slot stayed centered within
one pixel and all three footer columns started on the same row.

Run `npm run verify:example-installs -- --copy navbar footer` for
the two isolated roots. Native, WebAssembly and doctor passed.
Navbar grew from 2,426 to 2,694 bytes and Footer from 2,442 to
2,501 bytes. Neither requires another component.

## Example results

Run `npm run verify:site -- --artifact <pages-dir> --webkit-search`.
The previous site failed on Docs and Sign in at normal text.
At double text the search input extended 147 px beyond the
preview. The newsletter input was only 50 px wide and Join
reported success with a malformed address.

The six examples keep their own wrapping and grid classes for
published 0.11.0. A compact centered Navbar fits the brand,
links and action on separate lines. The search field filters
three component links by slug or Chinese name. Pin, More and
Follow change local state, and the newsletter uses a required
email field and native form validation. There is no account,
subscription service or storage. Editing the address clears the
result. Switch languages with the field focused to check that
the same input keeps focus and the entered value.

At 320 and 1366 px with 100% and 200% text, Chrome 159 and WebKit
26.5 passed the control and text range checks. Test the expanded
and submitted examples at 37 widths from 206 to 818 px in steps
of 17 px. Vary direction, language, density and both text sizes.
All 5,328 layouts per browser fit. The two pages passed contrast
and axe checks across 33 presets in Chromium in English at
1366 px and Chinese at 320 px.

## Destinations

On the original build the route sweep identified seven links to
missing pages and the missing Calendar fragment. The examples
use absolute URLs on ui.dioxuspress.dev so that opening a link
also works from another application. Each link carries the
current language. Visit the same paths on the local optimized
build, including the two links behind More. All 11 distinct
destinations returned 200 and mounted the expected pages in
both languages in Chrome and WebKit.

Keep `calendar.md#keyboard-behavior` for GitHub. The site renderer
maps the fragment to `#keyboard` on component routes. Click the
link from the English Date Picker reference. Both browsers moved
focus to the Calendar keyboard heading. The sweep also checks
the links in other initial previews and references, including
targets mounted later in the route list.

## Installation cost

For each example, compare the computed layout and colors of the
same markup with the full crate scan, `dxui init --crate --scoped`
and a local copy. Test 206 and 700 px, LTR and RTL and forced
colors on and off, with More expanded. The three scans matched.
Removing the Navbar or Footer module from the scoped scan changed
the result for each example.

| Example | Full crate | Scoped crate | Source copy |
| --- | ---: | ---: | ---: |
| Slots CSS, gzip bytes | 19,271 | 5,326 | 5,250 |
| Search CSS, gzip bytes | 19,245 | 5,390 | 5,248 |
| Surfaces CSS, gzip bytes | 19,271 | 5,336 | 5,260 |
| Columns CSS, gzip bytes | 19,242 | 3,628 | 3,351 |
| Centered CSS, gzip bytes | 19,228 | 3,670 | 3,379 |
| Newsletter CSS, gzip bytes | 19,242 | 5,756 | 5,647 |

The paired Button builds with all 102 features enabled still
added 54 gzip bytes in `npm run verify:delivery`. The optimized
site grew from 1,723,489 to 1,734,677 bytes at gzip level 9 for
CSS, JS and Wasm combined. Its stylesheet grew by 79 bytes.

## Reproduce the install checks

Run `npm run verify:example-installs -- --run navbar_slots navbar_search navbar_surface footer_columns footer_centered footer_newsletter`
and repeat with `--copy`. Both local modes passed with the
English and Chinese clipboard contents. The test runs the
Chinese apps under strict CSP and uses a nine-point hit test
on links and controls in a 206 px host with double text.

For the published check, copy each manifest, entry point,
example and install command from optimized Pages. Use Rust
edition 2024, the 0.11.0 CLI and the 0.11.0 crate or its copied
sources. Select Touch on the three Navbar examples and on the
newsletter before copying. The two other Footer examples have
no density setting. Test 100% and 200% text, the link language,
button state changes, search results and native form validation.
All 24 apps (six examples, two languages and two install modes)
passed in Chromium and WebKit under strict CSP.

The full site check covered 117 routes, 182 examples and all
33 presets on seven representative pages. Local dx 0.7.12
warned about the 0.7.10 Dioxus dependency. Two overlapping
release builds produced mismatched asset references. A single
rebuild passed static asset and mounted site checks. Use one
release build at a time. Touch was emulated. Physical devices,
native WebViews and screen readers remain untested.

## Preview survey

Repeat the [survey](0146-empty-reflow.md#preview-survey) at
320 px and 200% text. Across all 102 component pages in each
language, the same four previews still exceed their width.
Message exceeds it by 7 px, Mockup by 9 px, Radial Progress by
18 px and Typography by 11 px in Chrome and 16 px in WebKit.
The Navbar buttons now fit. Check the remaining multi-line
actions in Dialog, Drawer, File Input, Sonner and Textarea.

At 206 px and double text, temporarily set `flex-wrap: wrap`
on both Message rows, `flex-basis: min(100%, 10rem)` and
`overflow-wrap: anywhere` on the content. The first bubble
height drops from 320 to 176 px and 72 unbroken lowercase x
characters fit. The end avatar moves 142 px to the wrong edge
because `flex-row-reverse` already reverses the row. Using
`justify-content: flex-start` on the reversed row restores
the avatar in both directions. Repeat at 206, 320 and 512 px
with both text sizes. Both browsers kept the wide row intact.
This experiment changed only the live DOM.
