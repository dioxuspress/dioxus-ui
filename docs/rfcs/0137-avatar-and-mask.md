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

## Cost of photo recovery

Repeat the same release measurements with an Avatar and initials
MC. Use a native `img` with the same classes, active marker, path
and alternative text as the control. Compare a page with no other
events to one with a native button that toggles a signal. Each
column uses the same Avatar and fallback.

| Image inside Avatar | No other events | With a button |
| --- | ---: | ---: |
| Native image without listeners | 184,815 | 211,465 |
| Native image with load and error listeners | 211,523 | 212,306 |
| AvatarImage including hydration recovery | 212,846 | 213,768 |

Relative to the static image the increase is 28,031 bytes in the
first app and 2,303 in the interactive app. A native pair of
listeners already adds 26,708 bytes to the first app. The
interactive control shares the button signal with the native
handlers. The numbers measure the entire app.

For initials alone omit `AvatarImage`. That build is 184,645 bytes.
With the picture, the source copy is 211,994 bytes. An unused
`avatar` feature keeps the plain span and image at 152,249 bytes
with identical Wasm. Both links of each case gave the same size.

## Browser checks

In the optimized Pages build, test 23 viewport widths from 320 to
1,440 px at 100%, 125%, 150%, 175% and 200% root text. Both pages
in both languages and directions passed all 920 layouts per engine.
The five previews fit 206 px at the smallest width and largest text,
including with extra word and letter spacing and 1.5 line height.
Only Avatar and Mask changed document width in the 102-page survey.
Both went from 377 to 320 px in both languages. Chromium passed
axe and text contrast in 33 presets, plus light and dark at 200%.

The two avatar rows share five size labels. Smaller avatars keep
the group together at double text. Each presence label includes a
name for assistive technology. Toggle the picture off and on using
Enter and Space. An empty source and an invalid image also reveal
the initials. In the profile example the name stays visible once.

In each language all 15 Mask shapes have captions outside the clip.
In Chrome 159 and WebKit 26.5, remove the crop on each of the three
stars in both directions. Every screenshot changes. Restoring the
crop reproduces the original pixels.

Transparent paint still receives pointer hits. The browser test
also rejects a transparent fill or one with the same color as its
track. Forcing transparent paint failed on the first star.

At gzip level 9 the optimized CSS, JavaScript and Wasm total
1,698,226 bytes, up 5,830 bytes from M281. The site includes both
languages, the demos and their source. The standalone Mask
measurements above exclude the documentation site.

## Stylesheet scope

Take the five Chinese clipboard recipes and use local `dxui` with
one feature per app. Measure the CSS in bytes at gzip level 9.

| Example | Broad crate scan | Scoped crate scan | Source copy |
| --- | ---: | ---: | ---: |
| Photo and initials | 18,886 | 4,074 | 3,809 |
| Sizes | 18,891 | 3,988 | 3,703 |
| Group and presence | 18,887 | 4,171 | 3,895 |
| Shapes | 18,932 | 3,631 | 3,401 |
| Gallery | 19,030 | 3,436 | 3,078 |

Chromium matched sampled styles and geometry in both directions at
700 px with regular text and 206 px with double text, with forced
colors on and off. Removing the relevant component file from the
scoped scan changed all five layouts. After restoring it, `dxui doctor`
passed for all ten scoped and copied projects.

## Installation checks

Run `npm run verify:example-installs -- --run avatar_basic avatar_sizes avatar_group mask_shapes mask_shapes_gallery`
and repeat with `--copy`. The ten local projects passed clipboard
comparison in English and Chinese and ran the Chinese examples
under strict CSP. The site suite passed 117 routes, 182 examples
and 33 presets on six routes. Repeat the width survey by loading
each language directly and by using the header toggle. Both methods
produced the same 204 widths in each browser.

Copy the code, entry point and dependencies from optimized Pages.
The 20 standalone projects using the published CLI and crate 0.11.0
passed Web compilation and ran in Chromium and WebKit under strict
CSP. WebKit also checked each app at 206 px with both directions
and two text sizes. The photo toggle works by mounting or removing
the picture. On 0.11.0 an unexpected image failure still needs
application handling, and First and Second still mean left and right.
Use the current source and rebuild Tailwind for automatic recovery
and direction-aware cropping.

These checks used browser automation. They did not cover physical
devices, native WebViews, Firefox or screen readers.
