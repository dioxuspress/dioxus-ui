# RFC 0146: Empty reflow

- Baseline: `27238f69`, Dioxus 0.7.10, Web consumers on 0.11.0
- Work: [M291](../../TODOs.md#m291-empty-reflow)

## Reproduction

Repeat the [preview survey](0145-carousel-reflow.md#preview-survey)
on `/components/empty` in Chrome 159 and WebKit 26.5. At 320 × 760
and 100% root text, all three examples fit. At 200%, the preview
is 206 px wide. The two borders and `p-8` leave 76 px for content.
The Chinese query stays on one line and extends the preview by
11 px in Chrome and 9 px in WebKit.

Compare `Range.getClientRects()` for each label with the button
before and after Enter. Restoring the Chinese query puts text up
to 85 and 84 px outside the 64 px button. A standalone copy of
the English restore button in a 206 px flex row still loses 25
and 24 px. Width checks alone pass in this state.

## Component decision

Keep the centered column, dashed border, heading and muted body.
Use the existing type scale and semantic colors across presets.
Scale horizontal padding with the container, capped at the old
2 rem. Allow long identifiers to break inside the box. Test a
long unbroken value, padding and wrapping overrides, isolated
crate and CLI installs. Keep `empty` dependent only on its helpers.

## Action decision

Keep [the app-owned actions](0096-bilingual-data-examples.md#empty-actions-and-additional-findings)
and the fixed heights documented for Button. The existing `h-auto`
override with vertical padding can keep a short label at its usual
size and let a translated label grow. Changing every Button would
also change compact toolbars. Revisit shared sizing if the recipe
fails the rendered action checks in `npm run verify:site -- --artifact <pages-dir> --webkit-search`.

Keep each action mounted. Check the two states of Projects, Search
and Permission in both languages, including a language change in
the second state. Inspect filter badges, status text, focus and
Touch targets. Preserve the same spacing and wrapping when copying
the examples into published 0.11.0 apps, including the query.
Check both installation modes and repeat the preview survey.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features empty --lib -- empty::`.
The previous root failed the horizontal padding test. With
`px-[min(6%,2rem)] py-8`, both tests pass. Explicit horizontal
padding keeps the vertical space, `p-0` clears both and
`wrap-normal` overrides the inherited `wrap-anywhere`.

Clone the Search box into a plain block with the new root class,
replace the title, description, content and actions with 110
unbroken letters each and measure the text ranges. At 206, 320,
720 and 1,200 px in Chrome and WebKit, the ranges fit between
the two gutters at 100% and 200%. At 206 px each gutter takes
12.36 px, leaving 179 px for text. At 1,200 px each takes 2 rem.

Run `npm run verify:example-installs -- --copy empty` for the
isolated native and Wasm copy. The template grew from 3,066 to
3,099 bytes. It still needs only the shared class helpers.

## Example results

The new range check in `scripts/site-verify.mjs` failed on the
English Clear filters button in the previous optimized site. Run
`npm run verify:site -- --artifact <pages-dir> --webkit-search`.
Check the box of each heading, description, filter badge and
button, including the three results after activation. Keep the
status and keyboard focus through activation, switch languages
without losing the state and tap each Touch action twice.

The examples use the same responsive padding on 0.11.0. The query
stays together when there is space and can break at a hyphen.
The previous English heading left just the last two letters of
“components” on a line. The shorter heading moves the context
into the description. At 200% in a 206 px host, the English
restore button grows from 64 to 144 px and the Chinese one from
64 to 104 px. Neither loses any text. With a single line, the
small primary button stays 32 px tall, the outlined cancel action
takes 34 px including its border and both reach 48 px in Touch.

At 320 × 568 with double text, center the Chinese Clear filters
button and activate it. Removing the two badges moved the middle
of the next action to 76 px from the top, behind the sticky header.
Focus stayed on the button. Both badges now show the unrestricted
values, leaving the action center at 224 px. Check it with
`elementFromPoint` before scrolling again. The original layout
failed this test in both browsers.

Chrome 159 and WebKit 26.5 passed the text range checks for all
three densities, both states and both languages. Vary the width
from 206 to 620 px in 9 px steps at 100% and 200% root text. Repeat
with 0.12 em letter spacing, 0.16 em word spacing and 1.5 line
height. Also check the wide layout at 1366 px. The Empty page
passed contrast and axe checks with all 33 presets in Chromium
after activation, in English at 1366 px and Chinese at 320 px.

The Button guide originally linked to the Narrow containers
heading. Markdown produced a valid anchor on GitHub, but the
rendered site only gives IDs to selected headings. The link now
opens the example page in both languages. Click it in each
browser and check the language of the Search heading.

## Installation cost

Run `npm run verify:example-installs -- --run empty_projects empty_search empty_permission`
and repeat with `--copy`. Projects and Permission request `empty`
and `button`. Search adds `badge`. For the same examples compare
the styles in both states at 206 and 700 px, LTR and RTL, with
forced colors on and off. The full crate scan, `dxui init --crate --scoped`
and local copies matched across all 14, 29 and 22 elements
respectively. Removing `empty.rs` from the scoped scan broke
the layout in all three.

| Example | Full crate | Scoped crate | Source copy |
| --- | ---: | ---: | ---: |
| Projects CSS, gzip bytes | 19,170 | 5,365 | 5,270 |
| Search CSS, gzip bytes | 19,188 | 5,799 | 5,684 |
| Permission CSS, gzip bytes | 19,170 | 5,385 | 5,290 |

The paired Button builds in `npm run verify:delivery` still differ
by 54 gzip bytes when all 102 features are enabled. The optimized
site grew from 1,722,125 to 1,723,489 bytes at gzip level 9 for
JS, Wasm and CSS combined. Its stylesheet stayed at 44,711 bytes.

For the published check, copy the entry point, source, manifest
and install commands from optimized Pages with Touch selected.
The three examples, two languages and two install modes produced
12 edition 2024 apps using the 0.11.0 CLI and crate. Chromium
and WebKit passed both states at 206 px and both text sizes under
strict CSP. Check each action with a nine-point hit test, activate
it and use Enter to undo it. The local dx 0.7.12 tool reports a
version mismatch with Dioxus 0.7.10 and completed the builds.
Touch was emulated. Native WebViews, physical devices and screen
readers were outside this check.

## Preview survey

Repeat the [M290 survey](0145-carousel-reflow.md#preview-survey)
on the optimized site at 320 px with 200% root text. All 102
component pages fit in both languages in Chrome and WebKit.
Four previews still exceed their width in both languages.

| Preview | Chrome excess in px | WebKit excess in px |
| --- | ---: | ---: |
| Message thread | 7 | 7 |
| Mockup frames | 9 | 9 |
| Radial Progress | 18 | 18 |
| Typography article | 11 | 16 |

A second check looks for visible buttons with `scrollHeight`
more than 3 px over `clientHeight`. Exclude hidden text and
measure text nodes with a Range against the button box. Eight
English labels in seven examples crossed that boundary. Review
release terms lost up to 17 px in Chrome and 16 px in WebKit.
Also check the Drawer action sheet, File Input dropzone, two
Navbar examples, both Sonner result actions and Textarea submit.

`min-height: min-content` fixed those labels in Chrome but left
them unchanged in WebKit. Changing the height to auto with the
previous height as a minimum contained all eight labels in both
browsers. Adding `overflow-wrap: anywhere` to Sign in shrank the
button from 106 to 67 px wide and made it 242 px tall. Its parent
clips whole controls even at normal text. Check the
[Navbar and Footer layouts](../roadmap.md#next-candidate-for-m292)
before applying a shared rule.

For Message thread at 200%, the avatar and gap leave 118 px of
a 206 px preview. The first bubble needs 125 px. Setting the
content grid to `minmax(0,1fr)` alone leaves the same overflow.
Breaking long words on MessageContent fits, but raises the
bubble height from 320 to 464 px. Stacking the avatar above the
message brings it to 176 px. Repeat with 72 unbroken letters,
both alignments and both directions. Without wrapping, the long
identifier adds 804 px of overflow.
