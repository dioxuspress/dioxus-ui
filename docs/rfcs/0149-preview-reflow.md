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
