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
