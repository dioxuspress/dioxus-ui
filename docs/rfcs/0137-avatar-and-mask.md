# RFC 0137: Avatar fallback and Mask halves

- Baseline `7e135fc3`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M282](../../TODOs.md#m282-avatar-and-mask)

## Image failure and recovery

In the [baseline](../roadmap.md#m282-baseline) an image error leaves
the initials outside the frame. With a good image, both the image
and the initials are still exposed. Keep the native image mounted
so a new source can load. Give either the picture or its fallback
the whole frame and one accessible identity. Check a failed load
before hydration, a replacement after hydration, another error and
a frame with no image. Keep the public props and both install paths.

## Half masks

`MaskHalf` crops the contents. Keep the outer background available
as a track. Place the fill inside the clip and the caption outside.
First follows the inline start edge and Second follows the end edge.
Preserve `clip_path()` for physical LTR values. Test both directions
with the same marks and check all 15 shape names, including numbered
variants. Measure the cost of deriving these ASCII names from debug
output with Unicode lowercasing, using the [Aura experiment](0136-aura.md#delivery-experiment).

## Site and delivery

At a 320 px viewport and 200% root text the previews have 206 px.
Allow the examples to wrap while keeping the avatar group together.
Show the number of additional people and write out presence states.
Use the site language in all five previews and clipboard entry points.
Keep the recipes useful with the published 0.11.0 APIs and describe
the limits of that release. Check contrast, strict CSP, source copies,
scoped CSS and the optimized Pages build. Repeat the [width survey](../roadmap.md#recheck-at-double-text-size).

## Avatar results

The SSR test initially lacked both markers. With only load and
error handlers the hydration fixture still reported an active
image after an invalid inline PNG. Dioxus 0.7.10 leaves the
`data-node-hydration` marker on server nodes. On Web mount, select
the same source again on those nodes to get a fresh result. This
can retry an uncached request. Client-created images skip that step.
No script dependency or new Cargo feature is needed.

`npm run verify:fullstack-hydration` and the same fixture in WebKit
passed the first failure, replacement and second failure. In the
Web site, Chrome 159 and WebKit 26.5 each loaded, failed, recovered,
failed and recovered again in both directions. The visible part
always occupied the same 40 px square. The accessibility snapshot
contained only the image name or only the initials. Removing the
fallback before another error kept the native image name available.

## Mask results

Sample the rendered star at 35% and 65% of its width, 48% down.
On the baseline, both directions hit the left side for First.
A raw `:dir(rtl)` rule passed, but the Dioxus CSS build rewrote
the selector to a language list. English and Chinese pages still
hit the left side after switching to RTL.

Instead, clip a half-width window and keep the content twice as
wide as the window. Logical margins position the window and its
contents. Full masks keep their existing DOM. With the built CSS,
both engines passed LTR, RTL and a return to LTR under an ancestor
with the opposite direction. All three samples kept the original
width. The SSR tests check all 15 stable attribute values and both
legacy `MaskHalf::clip_path()` values.

## Delivery experiment

Use the [M279 toolchain](0134-separator.md#first-use-and-incremental-cost)
and a full Star around the text Studio. The plain span has the same
classes, polygon and shape attribute. The Card pair replaces the
text with the same Card in both apps. Each number is the sum of
separately compressed JavaScript and Wasm at gzip level 9, in bytes.
Two links of each case gave the same size.

| App | Baseline | Current |
| --- | ---: | ---: |
| Plain or unused Mask feature | 152,181 | 152,181 |
| Mask | 188,587 | 184,436 |
| Mask with all 102 features | 188,687 | 184,567 |
| Mask source copy | 188,016 | 183,823 |
| Plain with Card | 182,917 | 182,917 |
| Mask with Card | 189,257 | 185,115 |

The original Mask linked `core/src/unicode/unicode_data.rs`. After
switching to literal attribute values none of the seven Wasm files
contain the path. Enabling the unused feature produced byte-identical
Wasm to the plain build. The measured increment with Card went from
6,340 to 2,198 bytes. Apps that already use Unicode conversion can
see a different saving.
