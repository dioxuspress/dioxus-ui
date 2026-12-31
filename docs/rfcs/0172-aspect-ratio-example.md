# RFC 0172: Aspect Ratio example

- Baseline `24af37aa`, Dioxus 0.7.10 and published 0.11.0
- Work in [M317](../../TODOs.md#m317-aspect-ratio-example)

## Evidence

At `/components/aspect-ratio`, both slots show only numbers.
Neither guide gives a Rust example of fitting an image. In Chrome
159 and WebKit 26.5, set the preview to 206 px wide on a 1366 px
viewport. The two-column grid leaves 95 by 53.44 px for the wide
slot. At a 320 px viewport with double text the same 206 px
preview gives it 206 by 115.88 px.

Rendering `AspectRatio` on the server produced 16:9 for an omitted
ratio, ±0, −2, NaN and both infinities. Ratios of 1, 4/3 and 3/4
were preserved. `w-32 overflow-visible` replaced both defaults.
Keep the component and CLI template as they are. Recheck the
fallback if `cargo test -p dioxus-shadcn --no-default-features
--features aspect-ratio --lib aspect_ratio` fails.

## Decisions for this version

1. Show a single image, the child's fitting rule and a caption
   outside the slot. Document the width-to-height calculation,
   default, fallback and alternative for uncropped images.
2. Use the same self-contained landscape in a 16:9 frame and a
   centered square. Align the images at equal height where both
   fit and stack them in narrow containers. Localize the alt text
   and captions. Keep the feature list at `aspect-ratio` and the
   component script count at zero.

## Acceptance

Fail the snippet and preview checks on the old guides and example
first. Compile the guides in both languages and install modes.
Check the decoded images, crop, text layout and language switch
in Chromium and WebKit. Check double text, RTL, all presets,
strict CSP and scoped CSS. Run `npm run verify:example-installs
-- --run aspect_ratio_basic` and its `--copy` variant, check
published 0.11.0 installs and compare the optimized Pages build.

## Checks and cost

The guide check failed on the missing Rust block and the preview
check found zero images instead of two. Both guides now compile
with the workspace and published 0.11.0 in both install modes.
The example uses `aspect-ratio` alone, with no component script.

Chrome 159 and WebKit 26.5 each passed 48 layouts across six
viewport widths from 320 to 1366 px, two languages, LTR and RTL,
and normal and double text. At 206 px inside a desktop viewport
both images now use the full width. At 1366 px the two images
share a horizon. In screenshots at that width both browsers
showed the red lighthouse stripes in both crops and the yellow
sun only in the wide one. All 33 themes passed contrast and axe
checks in both languages.

The example's full, scoped and copied CSS measured 19,858, 3,406
and 3,195 bytes at gzip level 9. All 12 elements matched across
scans in both directions at 206 and 700 px, with forced colors on
and off. Omitting `aspect_ratio.rs` from the scoped scan changed
both frames from clipped to visible overflow.

The optimized site's combined JS, Wasm and CSS grew from 1,818,830
to 1,822,328 bytes at gzip level 9. CSS grew by 28 bytes. The
build reported dx 0.7.12 alongside Dioxus 0.7.10. It passed
the static checks on 117 routes and the 404. Workspace tests
(774), Clippy, `npm run verify`, isolated native builds, the
source-copy Wasm check and both strict CSP clipboard installs
passed. Both languages and both installation paths also ran
under strict CSP on published 0.11.0 in Chromium 149 and WebKit
26.5. Changing the fit to `fill`, moving the crop to the left,
forcing a 123 px height or reducing image width to 45% each
failed the browser check. Restoring the styles passed in both
Chrome and WebKit. Native WebViews and screen readers were not
tested.
