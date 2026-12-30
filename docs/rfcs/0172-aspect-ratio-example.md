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
