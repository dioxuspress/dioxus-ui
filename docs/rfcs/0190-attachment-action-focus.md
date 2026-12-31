# RFC 0190: Attachment action focus

- Baseline `f877061c`, Dioxus 0.7.10
- Work in [M335](../../TODOs.md#m335-attachment-action-focus)

## Evidence

At 320 × 568 in Touch, press Enter on Remove report.pdf and Tab
through the next three files to Restore files. Chromium 149
shows neither an outline nor a shadow in forced colors. With
reduced motion the buttons still transition between colors.
Both problems reproduce at ordinary and double text size.

The wide Restore button passes a nine-point hit test. Substitute
a single plus sign in a standalone Touch trigger and at least one
corner misses in 28 of 33 presets in Chromium 149 and WebKit 26.5
at ordinary text size. In the same fixture the existing borderless
Remove button passes with a single character in both directions.

## Decision for this version

Share the keyboard ring, forced-color outline and motion settings
between the two native buttons. Respect both motion preferences on
the row. Reuse the centered Touch target on the bordered trigger.
Preserve the action's existing target, class overrides and public
helpers. Keep deletion, focus order and restoration in the example.
Include styles in the copyable example for users on 0.11.0.

## Acceptance

Exercise a middle, last, first and only removal, then restore.
Inspect the newly focused button before scrolling. Measure ring
contrast on each tinted row and the trigger in all presets.
Check Tab and Shift+Tab, forced colors, reduced motion, both
directions, both languages, narrow screens and double text.
Test the attachment feature alone with scoped CSS and no demo
styles, both installation modes, hydration, CSP and optimized Pages.

## Implementation

The Rust test failed on the missing outline. The scoped fixture
rendered a white ring against white instead of taking the supplied
navy foreground. The browser check failed on Remove notes.txt in
forced colors. Both buttons now use `--dxui-focus` if present and
`--foreground` otherwise. In forced colors the browser paints a
2 px outline. The row and both buttons turn off color transitions
for reduced motion and inside `data-dxui-motion="off"`.

The CLI template uses the same classes. A centered square keeps
the rounded corners of a small, bordered trigger clickable. The
action keeps its existing target for consumers such as Chat. The
example supplies the ring color, outline and motion settings for
the published 0.11.0 buttons.

## Short windows

After removing the last file in WebKit 26.5, the top of Restore
was at y = 79 under an 81 px header at 320 × 375 with double text.
The center and the nine Touch points were visible. The upper edge
was hidden. Increasing the top margin to 1 rem moved that edge
below the header at 320 px but still left it covered at 480 px.

When removing the first of two remaining files in the English
example, the next action could also start at y = 378 in a 375 px
window. The existing focus effect now asks for the nearest scroll
position after focusing the target. It runs only after removal or
restoration. The site check also exercises WebKit and tests the
upper edge of Restore before any manual scroll.

## Cost

`dxui add attachment` still writes six Rust files. Only
`attachment.rs` changed, from 11,129 to 11,405 bytes. The total
went from 129,564 to 129,840 bytes. No new feature, dependency or
runtime script is required.

For the isolated Touch fixture with two single-character controls,
scoped CSS grew from 4,417 to 4,542 bytes at gzip level 9. A broad
scan of the same fixture stayed at 19,291 bytes.

The optimized site CSS went from 47,922 to 47,940 bytes. CSS,
JS and Wasm together grew by 599 bytes, from 1,833,696 to
1,834,295 bytes at gzip level 9 in this pair of builds.

## Browser results

In Chromium 149, sample the top center of the 2 px ring and
the background 3 px farther out. Use a screenshot to include
the blended row color. Each pair of numbers below represents
the minimum across 33 presets. The English and Chinese pages
gave the same results.

| Focused control | Minimum before | Minimum after | Below 3:1 before | Below 3:1 after |
| --- | ---: | ---: | ---: | ---: |
| Remove report.pdf, done | 1.26:1 | 5.22:1 | 12 | 0 |
| Remove photo.png, uploading | 1.26:1 | 5.24:1 | 12 | 0 |
| Remove notes.txt, processing | 1.25:1 | 4.94:1 | 12 | 0 |
| Remove archive.zip, error | 1.19:1 | 4.62:1 | 13 | 0 |
| Restore files | 1.37:1 | 5.45:1 | 11 | 0 |

The new minimum was on Valentine. Text contrast and axe checks
passed in both languages with Restore focused.

Keyboard checks used 320 × 375 and 1366 × 568, both languages
and directions, three densities, ordinary and double text.
Press Enter on the first action, Tab to Restore, Shift+Tab back,
remove the remaining files from the end and restore with Space.
Check focus at all nine stops before moving on.

| Browser | Ordinary colors | Forced light and dark | Touch stops checked at nine points |
| --- | ---: | ---: | ---: |
| Chromium 149 | 48 | 96 | 432 |
| Chrome 159 | 48 | 96 | 432 |
| WebKit 26.5 | 48 | — | 144 |

At double text in WebKit the focused buttons cleared the header
at 320, 375, 414, 480, 640, 768 and 1366 px wide in a 375 px
window. In the original 320 px case Restore now starts at y = 160.

In the standalone fixture, Chromium and WebKit each passed 264
focus and hit tests. Chrome and WebKit each passed 264 simulated
corner taps on the 44 × 44 plus button across 33 presets in both
directions, and 264 more on the Chinese Remove and Restore buttons.
In Chat, removing a long filename, the last file and the remaining
file returned focus to the message input. Both browsers passed at
320 px with double text. Chrome also passed in forced light and dark.

## Verification

All 795 workspace tests and seven Attachment tests with only
`attachment` enabled passed. Formatting, Clippy, `npm run verify`,
registry, template parity, generated fixtures, scoped CSS, class
merging and fullstack hydration passed. All 62 runtime fixtures
passed with and without strict CSP. Motion checks passed in
Chromium and WebKit.

Run `npm run verify:example-installs -- --run attachment_states attachment_gallery`
and repeat with `--copy`. Both local install modes passed the native,
Wasm, clipboard and strict CSP checks.

Using the published crate and CLI at 0.11.0, the clipboard
content produced eight apps across the two examples, languages
and install modes. Each app passed in Chromium and WebKit under
strict CSP at 320 × 568 with double text. The states example used
Touch and reduced motion. Chromium also checked forced colors.

The optimized Pages build passed the static, mounted and PR
checks with `--webkit-search`. All 117 routes fit at 320 and
375 px in English and Chinese.

The build reported dx 0.7.12 with Dioxus 0.7.10 and a future
compatibility warning for `block` 0.1.6. No physical touchscreen,
system high contrast setting, native WebView or screen reader
was tested for this change.
