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

## Component results

The first layout experiment above only checked `elementFromPoint`.
With 44 px labels the bottom end of star five still activated
star ten in Chrome. The pointer and click both went to the
second row. WebKit selected five. A gap of 8 px still missed
three of nine points on star five. A 12 px gap passed that test
but five stars would need 268 px.

Give the native radio the full Touch dimensions. Set its mask
size to 1, 1.5 or 2rem so the star keeps its original size.
The label still carries the keyboard ring. This removes the
extra hit area and the duplicate medium mask definition. The
default gap stays at 0.25rem.

`checkRatingTargets` failed on the first target before the fix,
then on the fifth star tap with just the label change. It now
passes in Chrome 159 and WebKit 26.5. At 320 px with the original
demo markup, `tapTargets` delivered all 135 taps to the correct
inputs in each direction and engine. Moving from Touch to Compact
restored the 32 and 24 px boxes. ArrowDown from five moved focus
and selection to six. At 200% text all targets fit the preview.

The isolated `rating` test run passed three tests and failed the
two new cases before the fix. All five now pass. Coverage includes
the disabled and static variants, explicit language tags, image
name overrides, native grouping and a `flex-nowrap` override.
Registry and template parity checks passed.

## Review example

`checkRatingLanguage` originally found “Quality (interactive Lg)”
instead of the product caption. Switch to Chinese after changing
quality to 2 and service to 8. Both selected stars, the fills and
the visible scores must agree. The average remains a static image
at four stars. There are no fixed IDs or Label imports. Both installs
now request only `rating`.

The original 0.11.0 label still overlays the expanded radio and
intercepts a click on its corner. The demo hides that pseudo-element
in Touch. The [guide](../components/rating.md#accessibility-notes)
includes the classes for existing installs. An explicit `lang` is
forwarded in 0.11.0, but only the development component translates
individual star names.

For the keyboard comparison, place ten ordinary, same-name radio
inputs beside the service group. Press all four arrows from 1, 5,
6 and 10 in each direction. Both groups behaved identically within
each browser. Chrome wraps from 10 to 1 on ArrowDown and reverses
horizontal movement in RTL. WebKit stops at 10 and keeps horizontal
movement in DOM order. Keep native keyboard handling.

The optimized Rating page fits at 320, 375, 768 and 1366 px in both
languages, directions, normal and double text and all three densities.
Each browser passed 96 layouts and 4,320 Touch hit points. At 320 px
the Chinese Touch preview now uses 262 px at normal size and 206 px
at double size. The page width stays at 320 px. Repeating the
[M260 survey](0115-breadcrumb.md#heading-results) across 102 components
reduced document overflow from 33 to 32 in English and from 28 to 27
in Chinese. No headings overflow. Of 182 previews, 73 retain a Latin
control string and 94 have unchanged Latin body text. Both counts
include sample data.

## Focus follow-up

In WebKit 26.5, press Space on five, then ArrowDown. Six has focus
and is checked. Its label matches `:focus-within`, but the radio
loses `:focus-visible` and the label has no ring. The mask hides
the input outline. Use the existing field pattern `focus-within`
on the label, accepting a ring on pointer focus too. Check the
rendered shadow after a keyboard move and its removal on blur.
Keep the labels outside the mask and leave the native keys alone.
