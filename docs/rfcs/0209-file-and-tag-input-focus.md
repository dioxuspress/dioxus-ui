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
