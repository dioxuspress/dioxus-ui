# RFC 0209: File and tag input focus

- Baseline `73656b33`, Dioxus 0.7.10
- Work in [M354](../../TODOs.md#m354-file-and-tag-input-focus)

## Evidence

Focus the document picker or topic editor at 375 × 660. In Chromium
149 each example falls below 3:1 in 11 of 33 themes per language.
Pastel measures 1.37:1. Using the foreground for the outer ring
brings the minimum across themes to 5.45:1. WebKit 26.5 reproduced
the readings on Pastel, Black and Valentine.

## Decision for this version

Use `--dxui-focus` with a `--foreground` fallback for the existing
2 px rings in both the crate and source copies. FileInput draws its
own keyboard ring. TagsInput draws one around the group while a
descendant has focus. Keep destructive rings, caller overrides and
the separate focus indicator on each remove button. The transparent
dropzone input already has a visible label. Keep its label outline.

The published 0.11.0 components use `--ring` and suppress native
outlines. Supply the missing styles in the copyable examples and
leave room for the ring at narrow widths. Remove these overrides
once both published install paths pass the browser checks unaided.
Leave shared tokens, features and dependencies unchanged.

## Acceptance

At mid-height compare both pixels just outside the left edge of
the picker or tag group with the background 6 px away. Require
at least 3:1 for each pixel in all 33 themes and both languages.
Check bare components with scoped CSS, custom and invalid colors,
forced colors, 200% text, RTL and touch targets. Compare the
optimized site and individual feature stylesheet sizes.

Exercise file selection, clearing, dropzone focus, composition,
tag insertion and keyboard removal. Run both installation modes
under strict CSP and check the bilingual 0.11.0 examples separately.

## Browser results

The two new class tests and four bilingual preview checks failed on
the baseline. With the new styles, Chromium 149 and WebKit 26.5
returned identical readings at 375 × 660 for both fields in both
languages. All 264 samples reached 3:1. Pastel reached 18.10:1 and
Valentine had the lowest reading at 5.45:1. Contrast improved in
28 themes. It decreased in Abyss, Caramellatte, Dim, Luxury and
Silk, with a minimum of 7.88:1 among those five.

Render each feature on its own with `dxui init --crate --scoped`
and no example classes. Chromium reproduced the 11 failures per
field before the change. All 66 new samples passed. The 66 invalid
samples matched the baseline, with a minimum of 4.98:1 in Abyss.

Chrome 159 passed 240 layouts including light and dark forced colors.
WebKit 26.5 passed 80. The runs covered widths of 320, 375, 530,
768 and 1366 px, LTR and RTL, both languages and 100% and 200% text.
All 640 nine-point Touch checks passed. Keyboard and tap activation
opened the native file chooser through browser automation. Multiple
file selection and clearing worked. The dropzone kept its transparent
picker and one visible label outline.

Composition, Enter, Backspace and the remove button all produced the
expected tags. Removing a focused button still drops focus to the
document body. See the [follow-up](../roadmap.md#next-candidate-for-m355)
for the keyboard sequence. Updating the ring color leaves focus
ownership unchanged.

## Installation and size

Run `npm run verify:example-installs -- --run file_input_upload file_input_dropzone tags_input_topics`
and repeat with `--copy`. Both development modes passed the isolated
Web and native builds, clipboard comparisons and strict CSP checks.
For independent feature checks, run
`cargo test -p dioxus-shadcn --no-default-features --features file-input --lib`
and repeat with `tags-input`. Both features also passed `cargo check`
for `wasm32-unknown-unknown`.

At gzip level 9, FileInput CSS moved from 3,778 to 3,804 bytes and
TagsInput from 3,810 to 3,833 bytes. Both scoped scans still used
three sources. The combined fixture used 4,732 bytes with scoped
scanning and 19,748 with broad scanning. Optimized Pages CSS grew
from 49,329 to 49,364 bytes. JS, Wasm and CSS together grew from
1,847,931 to 1,848,007 bytes. No features or dependencies changed.

## Published 0.11.0

Copy the source, Web entry, manifest and source install commands
from the optimized previews. Use Touch for Chinese and Comfortable
for English. All eight independent apps passed focus, file selection
or ordinary tag editing under strict CSP in Chromium 149 and WebKit
26.5 at 320 px with normal and double text. The normal field rings
had at least 4 px of space on each side. Forced colors in Chromium
showed system outlines on the file input, editor and remove buttons.

The compatibility classes cover appearance. For the published
version's composing Enter limitation, see
[RFC 0132](0132-tags-input.md#delivery).

## Verification

Formatting, Clippy, 811 workspace tests, registry, setup and template
parity passed. So did `npm run verify:scoped-css`, `npm run verify`
and `./scripts/generated-fixture-smoke.sh`. The last two ran serially
after two parallel processes stalled at macOS loader startup.
The optimized site passed 117 routes in both languages at 320 and
375 px, static 404 and WebKit search. Hydration, motion and the 62
runtime fixtures with and without strict CSP passed.

dx 0.7.12 reported a version mismatch with Dioxus 0.7.10. Cargo
reported the existing future compatibility warning for `block` 0.1.6.
Stable rustfmt skipped the nightly-only `format_strings` setting.
Touch, forced colors and composition were simulated. Physical devices,
native WebViews, system input methods and screen readers were untested.
