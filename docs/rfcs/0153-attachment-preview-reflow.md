# RFC 0153: Attachment preview reflow and focus

- Baseline: `3969c4df`, Dioxus 0.7.10 and published 0.11.0
- Work: [M298](../../TODOs.md#m298-attachment-preview-reflow-and-focus)

## Evidence

On the optimized site open `/components/attachment?lang=en` at
320 by 560 px. Set the root font size to 200%. Measure the
inner elements before scrolling. Chrome 159 and WebKit 26.5
give the first two gallery titles 52 px for 186 and 185 px of
text. The first description shows 64 of 192 vertical pixels.
Even the image cards lose their filename extensions.

In Upload states, the filename and status columns shrink to
zero. The first Remove button starts at 210 px and is 118 px
wide. Its center misses the button even after focus. Press
Enter on the first, second or last action. Focus falls to
`body` in both engines. Restore disables itself without giving
focus to a restored file.

With a stacked layout, 4% padding, wrapping and no line limit,
the same 206 px column gave each name 188 px. All eight names
and descriptions fit, including the two wrapped image names.

## Decisions for this version

1. Keep the sizes and orientations in the gallery. Give each
   filename and description room to wrap. Choose the number
   of cards from available space and text size. Replace
   duplicated filenames in the media slots with visual previews.
2. Keep the file order independent of language. Remove a file
   and focus the following action, falling back to the previous
   one or Restore for an empty list. Restore the original order
   and focus the first restored file. Keep file-specific button
   names, visible progress and errors in English and Chinese.
   Use mounted buttons within each example instance.

The compact title, two-line description and scrolling strip
are useful defaults for message attachments. The example owns
the list and knows which controls survive removal. Use existing
class overrides and Dioxus events. Revisit the shared component
if either standalone installation fails these checks with the
same example source.

## Acceptance

Run `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run attachment_gallery attachment_states`.
Repeat the latter with `--copy`. Check the rendered apps against
published 0.11.0. Inspect inner text bounds at normal and double
text in narrow and desktop layouts. Check keyboard and touch,
the state after switching languages, and focus after partial
and complete removal and restoration in both browsers.

## Gallery results

On the old Pages build `checkAttachmentGallery` found two copies
of each image filename at normal text. With double text it
reported clipped names and descriptions in both directions.
The updated gallery uses a landscape and theme swatches for
the media slots. A screenshot of the first revision showed
the unit in `42 KB` alone on the next line. Each file size
now wraps as a unit. The check measures its text rectangles.

At 320, 375, 480, 640, 767, 768, 1024 and 1366 px, Chrome 159
and WebKit 26.5 each passed 192 combinations of language, text
size, density setting and writing direction. At normal text the
cards stack at 320 px and share a row at 1366 px. The two small
rows keep the extensions visible at 320 px and double text.

In the Chinese example, the full scan, scoped scan and source
copy yielded the same computed styles in 206 and 700 px columns
in both directions with forced colors on and off. CSS sizes
at gzip level 9 were 19,424, 4,574 and 4,534 bytes respectively.
Dropping `attachment.rs` from the scoped scan changed the layout.
The source install included only Attachment and its support files.

Run `npm run verify:example-installs -- --run attachment_gallery`
and repeat with `--copy`. Both verified the English and Chinese
clipboard recipes. The two local Chinese apps and all four
published 0.11.0 apps passed in Chromium 149 and WebKit 26.5
under strict CSP.

## Upload state results

The layout check failed on the previous build for all four
names, descriptions and actions. The example now keeps file
IDs in order and uses the current language to render the
details. Removing a row clears its mounted button. The effect
waits for the replacement if a restored file has no button yet.
No global selectors, upload transport or new dependencies are
needed.

At the same widths and settings as the gallery, each browser
passed 192 layouts, 2,880 Touch hit probes and 320 taps with
the default theme. Check focus before scrolling to the next
target. Remove photo, archive, report and notes in that order.
The first three moves focus notes and the last focuses Restore.
Restoring all focuses report. Switching to Chinese with only
photo removed and restoring it focuses photo.

At 320 and 768 px, heights from 480 to 900 px, both languages
and both text sizes, all 288 forward and reverse Tab moves in
each browser reached a visible button. Allow half a pixel for
scroll rounding. Four bottom edges in Chrome exceeded the
viewport by less than 0.3 px and their centers were visible.

The two `verify:example-installs -- --run` commands checked
both clipboard languages for both recipes. Four local Chinese
apps and eight published 0.11.0 apps passed in Chromium 149
and WebKit 26.5 under strict CSP. Comparing the three CSS scans
as above, Upload states used 19,415, 4,459 and 4,417 bytes.
Across the site the JS, CSS and Wasm grew from 1,756,000 to
1,761,816 bytes at gzip level 9, including embedded source.

## Shared defaults follow-up

On the first upload build the description failed the site's
4.5 contrast threshold in 18 of 33 themes. Using the foreground
token on the same tinted backgrounds passed all 33. Both
examples now request this color for users on 0.11.0. The site
gate includes the Attachment page in its preset sweep.

The same failure applies to default descriptions and actions in
the crate and CLI template. Run `tintedContrastRatio` from
`scripts/oklch-contrast.mjs` over each preset. Use the success,
info and destructive tints at 10% on background and card. The
muted token fails on 14, 14 and 17 presets respectively, with
a low of 3.56. The foreground token passes all three pairs on
both surfaces with a low of 4.66.

The 44 px square Remove button misses corners of `hitGrid` in
28 themes. Widening to 56 px solves the default theme but misses
in 24 presets with 14 px radii. Even a 48 px square misses in
those presets. A square pseudo-element confined to the existing
button passes all 33 in both engines without widening the row.

For M298.3 use the foreground token for both parts and cover the
existing Touch action box. Keep the caller's class overrides,
the compact layout, and the default truncation and scrolling
policies. Check both the crate and template, including an
unmodified action, and keep the published recipe usable.

## Shared defaults results

`cargo test -p dioxus-shadcn --all-features attachment::tests`
failed two new checks on the old defaults and passed all seven
after the change. Descriptions and actions use `text-foreground`.
Touch actions use a positioned `::after` with zero inset. The
button keeps its measured width and app classes can override the
color, size and pseudo-element. Refresh `attachment.rs` in source
copies and rebuild Tailwind. No new feature or script is required.

For the browser check, remove the example's class overrides on
`AttachmentDescription` and `AttachmentAction`. Render the four
Chinese actions in Touch mode at 820 by 650 px. For both the
scoped crate install and source copy, use each of the 33 preset
backgrounds and card surfaces. Set the surface explicitly.
`lowContrastText` assumes white below transparent ancestors,
which reported 1.27 for light text in Abyss on a transparent
test page. The site paints `bg-background`.

Chrome 159 and WebKit 26.5 each passed 2,376 hit probes per
installation mode across the two surfaces. The short buttons
stayed 44 px wide. With the Acid preset, tap a different corner
of each of the four buttons. All four files were removed and
focus reached Restore. `npm run verify:theme-presets` also checks
the three tints on both surfaces, including the default light
and dark palettes.

The final scan comparison for Chinese examples includes the
updated defaults. CSS bytes use gzip level 9.

| Example | Full scan | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Gallery | 19,451 | 4,601 | 4,544 |
| Upload states | 19,447 | 4,495 | 4,431 |

The updated Pages assets total 1,762,017 bytes at the same level.
The full site run before the shared change covered 117 routes,
182 examples and 33 presets on eight pages. The final build
passed the static Pages gate, the Attachment language checks in
both engines and the 33 preset checks with Touch enabled.
The local crate and source installs passed in both browsers.
Repeat Upload states with published 0.11.0, both languages and
both modes. Set `--radius` to `1rem` and verify the computed
14 px corners at normal text. All four apps passed the hit
checks and double-text interactions in Chromium and WebKit.
Native WebViews and screen readers were not exercised.
