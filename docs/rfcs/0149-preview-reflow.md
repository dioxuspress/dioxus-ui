# RFC 0149: Preview reflow

- Baseline: `01696d71`, Dioxus 0.7.10 and published 0.11.0
- Work: [M294](../../TODOs.md#m294-preview-reflow)

## Evidence

Repeat the [preview survey](0148-message-reflow.md#preview-survey)
on optimized Pages in Chrome 159 and WebKit 26.5. At 320 px
and 200% text the preview has 206 px. The page itself fits.

| Example | Excess width in Chrome / WebKit | Inner check |
| --- | ---: | --- |
| Mockup frames | 9 / 9 px | The 48 px address has 48 px of padding. |
| Mockup window | 0 / 0 px | The frame clips a 154 px row to 108 px. |
| Radial Progress | 18 / 18 px | Shrinking the ring still leaves the controls 9 px too wide. |
| Typography | 11 / 16 px | Allowing word breaks still leaves 8 px in WebKit. |

## Component changes

Use the existing theme colors and text sizes. Cap the phone and
its notch, wrap the browser toolbar and give long addresses their
own line. Keep the terminal horizontally scrollable and reachable
by keyboard. Extend the highlight across the entire command.

Use the ring's width and a square aspect ratio. Keep its SVG
geometry, value clamping and accessible name. At normal text size,
the diagonal of the small ring's 100% text fits inside its inner
diameter in both engines. Test all steps and custom labels.

Allow long words in prose and wrap oversized code inside a single
inline box. Check punctuation, a 72-character identifier and a
short expression with room on the same line. Preserve caller
overrides and mirror each change in the CLI templates.

## Examples and acceptance

Show one project across the browser, phone and local preview.
Let the two columns stack based on available space. Use smaller
insets for narrow content. Wrap the controls independently of
the rings. Keep the article's heading hierarchy appropriate for
an example embedded under the page title.

Test four demos in English and Chinese, with the crate and CLI
including 0.11.0. Check ordinary and doubled text, both directions,
terminal endpoints, ring dimensions and line rectangles. Compare
wide and narrow screenshots. Expand `npm run verify:site -- --navigation`
to check every component preview once the three failures are resolved.
Keep intentional scrolling inside code samples. Avoid a shared
overflow rule that could hide the text defects above.

## Motion check

On the baseline, click the decrement button three times with
a pause after each change. Use normal motion, then reduced
motion, then normal motion with `data-dxui-motion="off"` on
an ancestor. In all three cases the first ring's indicator
returned one active animation in Chrome and WebKit. The
transition took 300 ms. Apply the two existing Progress
opt-outs to all variants. Keep the normal transition.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features mockup,radial-progress,typography --lib -- mockup::tests radial_progress::tests typography::tests`.
Six tests failed with the baseline defaults, including two
motion assertions. All ten now pass. The two template parity
tests and the generated fixture passed.

Keep the original demos for the first browser pass. Set the
preview width to 206, 320 and 760 px and repeat in RTL. At
206 px use double text, a single column for the frames and
a zero-minimum grid track for the progress row.

- The address has 156 px and wraps. The notch measures 112 px.
  The highlighted line extends to the end of the scroll area.
  The final command ends 40 px inside the far edge after scrolling.
  In WebKit the default Playwright key press did not scroll either
  a plain focusable div or the terminal. Holding the arrow key for
  100 ms scrolled both in each direction. Chrome also passed.
- The first square sizing trial stretched an unaligned small ring
  to 48 by 112 px next to a large one. With `h-fit` all rings
  remained square in both stretched and centered rows. The large
  ring measured 206 px at double text in the narrow column.
  The actual animation counts changed from 1, 1, 1 to 1, 0, 0.
  The demo's own grid and controls still need the second step.
- The article and the 72-character token both fit. At 760 px the
  code starts within 3 px of the paragraph top in both engines.
  At 206 px it wraps inside a single box. Neither test hides overflow.

`npm run verify:delivery` measured a 54 byte gzip difference
in the JS and Wasm between the Button-only and all-feature
builds of an app rendering one Button.

## Navigation follow-up

A fresh direct visit in Chrome and WebKit passed for all 102
components. The complete Chromium 149 navigation run still
failed after the interaction suite. Replaying that sequence
with two extra animation frames reproduced three more failures.
A fresh navigation context alone did not reproduce them.

The English Transfer workspace trigger measured 215 px.
Secondary and Destructive measured 212 and 224 px. Each used
32 px of padding per side. The file picker and sample names
needed 208 px in both languages. Computed fonts and letter
spacing matched the fresh run. The cause of the difference
in text measurements is unclear.

Adding 0.08 em letter spacing on a fresh visit reproduces
all three failures. Limit padding in those two button examples
and allow long file names to wrap in a zero-minimum track.
Give the dropzone action room to grow with the text. Keep the
shared Button and file input defaults and repeat the full run.

## Button text rectangles

At 320 px with double text, select each button's contents with
a DOM Range. Compare the text top and bottom with the outer
edges of the button. Positive values below are the larger of
the two overhangs in pixels. Skip the screen reader label in
File Input. Its 1 px box is intentional.

| English example | Chrome 159 | WebKit 26.5 |
| --- | ---: | ---: |
| Review release terms | 17 | 16.5 |
| Open action sheet | 5 | 4.5 |
| Disable dropzone before the fix | 2 | 2.1 |
| Mark succeeded | 5 | 4.5 |
| Simulate failure | 5 | 4.5 |
| Submit feedback | 5 | 4.5 |

In Chinese, the Drawer trigger and both Sonner buttons also
extend past the edge. A live trial kept each current height
as a minimum and set automatic height with 0.25 rem vertical
padding. It left at least 10 px on both sides of the text
vertically in both engines. The short Clear action kept its
64 px height. This trial does not cover size overrides, icon
buttons or all densities.

### Density and icon control

Repeat on the five examples above plus Button sizes and variants.
Use all three densities, both languages, 320 and 1366 px, normal
and double text and both plain and raised controls. Include
disabled states. Each browser measured 1,296 button instances
in these views. Compare Range edges with a one-pixel tolerance.

| Trial in each browser | Text overhangs | Desktop size changes at 100% |
| --- | ---: | ---: |
| Current examples | 35 | 0 |
| Auto height and padding on all buttons with text | 0 | 10 |
| Same trial excluding the three icon sizes | 0 | 0 |

The icon demo uses a plus sign, so a visible text check counts
it as a text button. The first trial stretched 32 px squares to
34 px high. The second trial kept the icon sizes unchanged.
Use the size enum to distinguish icons if changing Button.
These live DOM trials snapshotted each computed height before
applying the minimum. Test density changes without a page reload
and existing height overrides before adopting a CSS rule.

The File Input fix leaves 15 px above and below Disable
dropzone in Chrome and 14.9 px in WebKit. The other five
actions across four pages are the next candidates. Do not
count the File Input label as a failed action.

## Example results

Use `npm run verify:site -- --artifact <pages> --webkit-search`.
The navigation pass measures each component preview at 320 px
with double text in both languages, allowing one pixel for
rounding. Separate direct visits to all 102 components in
Chrome 159 and WebKit 26.5 found zero preview overflows in
both languages. The three extra examples in the navigation
follow-up fit with 0.08 em letter spacing on fresh visits in
those two browsers and Chromium 149.

The Mockup, Typography and Radial Progress checks exercise both
directions at desktop and phone widths, with 100% and 200% text.
The two Mockup layouts and the article use a harbor walk as an
example. The picture is an inline SVG shared between the phone
and browser. The terminal keeps LTR shell commands and a localized
accessible name. The progress example uses Touch density in copied
tests. The other three have fixed density. Both browsers checked
the 20-point steps, endpoint buttons and all five SVG transitions.

The three pages passed contrast and axe checks across 33 themes
in Chromium at English desktop and Chinese phone widths. The
optimized site CSS, JS and Wasm grew from 1,739,934 to 1,744,857
gzip bytes in total. CSS grew from 44,800 to 44,971 bytes.
The local dx 0.7.12 CLI reported a version mismatch with Dioxus
0.7.10. The release build completed and mounted.

Compile CSS for the Chinese examples with the local CLI in broad
crate, scoped crate and source-copy mode. Compare the computed
styles, layout and SVG strokes of the same markup at 206 and
700 px, with normal and forced colors, LTR and RTL. All three
modes matched. Removing the corresponding component from each
scoped scan changed the measurements.

| CSS at gzip level 9 | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Browser, code and phone | 19,433 | 4,378 | 4,201 |
| Desktop window | 19,268 | 4,787 | 4,578 |
| Progress rings | 19,276 | 5,421 | 5,343 |
| Article | 19,266 | 3,461 | 3,236 |

## Copied example overrides

The published 0.11.0 terminal needs the explicit `tabindex`
in the example. With the new defaults this emitted two attributes
in SSR, even when the consumer passed `-1`. A parser then keeps
the first value. Use the existing `default_attribute` helper, as
ScrollArea does. Check the isolated Mockup feature, source-copy
dependency, SSR output and normal keyboard scrolling.

A 7% padding cap passed direct visits. Adding the letter-spacing
test after the interaction sequence still failed on Button variants.
Give these buttons more room and allow long words to break.

The 4% cap on Button variants passed the same navigation check.
The transfer trigger retained 7%. The Mockup SSR test went from
two attributes to one. A standalone SSR app confirmed that
`tabindex="-1"` survives next to an accessible name. The CLI
adds the 421-byte helper only where requested. It does not add
CSS in these examples. The single-feature Mockup build still
reports the existing unused `dioxus-shadcn-primitives` dependency
described in [RFC 0117](0117-tree.md#tree-build-cost).

## Installation checks

Run `npm run verify:example-installs -- --run mockup_frames mockup_window radial_progress_usage typography_article`
and repeat with `--copy` for the local apps. Copy both languages
from optimized Pages, including the entry point, manifest and
source. Use Rust edition 2024 and the published 0.11.0 crate
or CLI. All sixteen published apps built for Wasm and passed
under strict CSP in Chromium and WebKit. Check a 700 px host
and a 206 px host with normal and double text on the latter.
These tests check display and interaction. The 0.11.0 library
does not include the new ring motion opt-outs or the new
terminal default. The examples keep explicit layout and focus
utilities where the older release needs them.

Touch events and media settings were simulated. Native WebViews,
hardware keyboards and screen readers remain untested.
