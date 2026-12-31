# RFC 0169: Hover Gallery selection

- Baseline `1e65754c`, Dioxus 0.7.10 and published 0.11.0
- Work in [M314](../../TODOs.md#m314-hover-gallery-selection)

## Evidence

At 320 by 560 px with double text, open `/components/hover-gallery`
and switch to Chinese. Focus the middle button, hover over it
and move outside. Chrome 159 and WebKit 26.5 keep focus there
but report the first button as pressed. There is no keyboard
outline. The accessibility tree includes all three images,
even when only one is visible. Labels, artwork and instructions
stay in English. With reduced motion the images still fade for
200 ms. The published component has the same implementation.

## Decisions for this version

1. Store the last focused or activated index separately from the
   pointer preview. Start at zero. If the user selects the second
   frame and hovers over the third, show the third until the
   pointer leaves. Then show the second again. Keep the pressed
   button, indicator and accessible image in sync with the
   displayed frame. Limit indices to the current list. Preserve
   native buttons, Tab order and the single-image case.
2. Use the existing alternative text and frame number to name
   each button. Keep the numbered fallback for blank alternatives.
   Give keyboard focus a visible edge over dark and light images.
   Keep indicators distinct in forced colors. Honor both motion
   settings. Keep source copies and the crate in sync.
3. Show three views of one camera, with localized descriptions
   and instructions for hover, touch and keyboard. Keep the
   artwork inside the example so copied projects need no files
   or remote host. Document how the published version differs.

The existing `hover-gallery` feature needs no new props, script
or dependency. Check both install paths with
`npm run verify:example-installs -- --run hover_gallery_product`
and its `--copy` variant. Revisit the example's compatibility
styles when the published version passes those browser checks
without them.

## Acceptance

Reproduce the original failures first. Check empty and single
lists, hidden indicators, repeated labels and overrides in SSR.
Exercise mixed input, focus, motion and language changes in
browsers. Compare narrow and wide layouts in both directions
and styles from full, scoped and copied sources. Run workspace
tests, CLI parity, generated fixtures, `npm run verify` and
the optimized Pages checks under strict CSP.

## Shared behavior

Run `cargo test -p dioxus-shadcn --no-default-features --features hover-gallery --lib hover_gallery`.
The empty and single-image cases passed on the baseline. Two tests
failed on the missing frame names and hidden states. All three
passed with the fix. The isolated feature also built for Wasm.
Cargo warned that the existing primitives dependency was unused
in this configuration.

The position in the list identifies each frame. The active index
is clamped to the available range. The inactive images use
`aria-hidden="true"` for both the opacity rule and accessibility.
The selected indicator is twice as tall as the others. It changes
immediately, including when motion is on.

In the original example with the updated component, Chrome 159
and WebKit 26.5 returned to the first frame after a hover, the
second after a Tab selection and the third after a click. Each
step exposed one image and one pressed button. The two-tone
focus outline remained visible inside the clipped image. Chrome
kept its outline and distinct indicator heights in forced colors.
Both engines disabled opacity transitions for reduced motion
and for a parent with `data-dxui-motion="off"`.

In a separate app with indicators off, Chromium 149 and WebKit
26.5 also passed removing the selected frame, reversing the
remaining two, shrinking to one, clearing and repopulating
the list. Changing the image order updated both the URL and
description. Restoring the list restored the selected position.

## Product example

The initial browser check failed on the missing localized figure.
The new example uses three SVG views of one camera. The component
call comes first in the copied file. The drawings follow it so
readers can replace them with their own URLs. Centering the
figure and balancing the shorter caption removed the large
empty area on the right and the single word on the last line.

Chrome 159 and WebKit 26.5 each passed 48 layouts and 144 touch
activations across six widths, two directions, two text sizes
and both languages. Each engine also passed 99 mouse previews
across 33 presets. The selected angle survived the language
switch. Enter and Space restored the focused view during another
preview. Both languages passed contrast and axe checks on the
33 presets. These checks used browsers, without native WebViews
or a screen reader.

In the first isolated app run, moving the mouse to (1, 1) selected
the front view. `elementFromPoint` identified the first button
there. The same point lies outside the gallery in the docs.
Moving to the caption tests pointer exit in both layouts.

## Installs and size

The example needs only `hover-gallery` and no component script.
The guide snippets in both languages compiled for Wasm with
the workspace and published 0.11.0, as crate and source installs.
Comparing the computed styles of 14 elements at 206 and 700 px
in both directions, with and without forced colors, gave the
same results for all three CSS scans. Removing `hover_gallery.rs`
from the scoped scan broke the layout at 206 px.

The English and Chinese clipboard recipes produced four apps
with the published CLI and crate. In Chromium 149 and WebKit
26.5 each app showed one accessible image, visible keyboard
focus and no transitions with reduced motion. These checks
also confirmed two limitations in 0.11.0. Its numbered buttons
still have English labels, and the first image returns when
the pointer leaves. The current source fixes both behaviors.

| CSS scan | Bytes at gzip level 9 |
| --- | ---: |
| Full crate | 19,725 |
| Scoped crate | 4,312 |
| Copied source | 4,055 |

The optimized site's JS, Wasm and CSS grew from 1,808,730 to
1,811,602 bytes at gzip level 9. CSS grew from 46,498 to 46,700
bytes. The build succeeded with the existing version warning
for dx 0.7.12 and Dioxus 0.7.10.

## Verification

Both workspace install commands passed the clipboard and strict
CSP checks. `npm run verify:site-pages` checked the 117 static
routes and the 404. The PR checks with `--webkit-search` passed
the bilingual navigation checks and all 117 route widths at
320 and 375 px. The workspace passed 771 tests, Clippy with
warnings denied, `npm run verify` and the generated CSS checks.
