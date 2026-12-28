# RFC 0116: Rating

- Baseline `71cd078d`, Dioxus 0.7.10, published Web installs 0.11.0
- Work tracked in [M261](../../TODOs.md#m261-rating)

## Reproduction

At 320 px, open Rating in Chinese and choose Touch. In Chrome 159
and WebKit 26.5 the preview is 262 px wide. The service row needs
286 px. Nine points per radio in `hitGrid` miss the intended star
12 times on Quality and 27 times on Service. At 200% root text
the document needs 609 px by default and 629 px in Touch.

Allowing the groups to wrap fixes the document width but leaves
39 misses at normal text size and 35 at double size. Center each
radio in a label at least 2.75rem square in Touch. Both counts
drop to zero. The ten stars now fit as two rows of five at normal
size. The [original density decision](0078-touch-density.md#impact)
describes the overlap and the Mobile check for label hit areas.

## Plan

1. Let Rating wrap, including the static image. Keep explicit
   layout overrides, star dimensions and native input semantics.
   Reserve the label's hit area in both axes under Touch. When the
   caller supplies an explicit Chinese `lang`, name each option
   and the default static image in Chinese. Keep caller names and
   English defaults. Test SSR, isolated builds, source parity,
   hit points and keyboard navigation across a line break.
2. Translate the example and make each score legible as it changes.
   Keep both selections through density and language changes.
   Check the independent average, narrow layouts, standalone Web
   installs in both modes, optimized Pages and CSS size.

## Example design

Use the existing sans face, foreground labels, tabular values and
warning stars. Align scores at the inline end. Keep the average
below a separator. Group the ten stars in fives when a complete
row cannot fit. Allow shorter rows at larger text sizes.

    Quality             4 / 5
    ★ ★ ★ ★ ☆
    Service            7 / 10
    ★ ★ ★ ★ ★
    ★ ★ ☆ ☆ ☆
    ─────────────────────────
    Verified average  4.0 / 5
    ★★★★☆

Use the visible captions as group names and drop the extra Label
feature. Keep layout utilities in the example for published 0.11.0,
which always names individual stars in English. Use the existing
global language attribute so the same source builds on both versions.
The component has no access to inherited document language during
SSR. Keep translation local to explicitly marked ratings. Revisit
this choice if the site adds another language, using the
[language check](0095-bilingual-overlay-examples.md) from M240.
