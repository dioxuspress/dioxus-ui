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
