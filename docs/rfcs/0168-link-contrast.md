# RFC 0168: Link contrast and destinations

- Baseline `a4a168e3`, Dioxus 0.7.10 and published 0.11.0
- Work in [M313](../../TODOs.md#m313-link-contrast-and-destinations)

## Evidence

Open `/components/link?lang=en`. On Corporate, Hover underline
uses white text on white. On Pastel, Primary has 1.37 to 1
contrast. With transitions disabled, Chrome 159 and WebKit 26.5
both found failing labels on 29 of 33 presets. Switching the text
to the page foreground cleared every failure. In Chrome forced
colors the focused link has neither an outline nor a shadow.
Switching languages leaves all five names in English. The first
four names describe styles without saying where the links lead.

## Decisions for this version

1. Keep the nine variants and three underline modes. Mix page
   foreground into light accents. Keep a visible color cue even
   without a line. In both engines, mixing 75% foreground into
   Secondary still failed on Retro. With 85% foreground, Accent
   and Success failed on Valentine. A 90% foreground mix passed
   for all five accents. Muted foreground and Destructive already
   passed as solid text. Give keyboard focus its own outline and
   allow long labels to wrap. Keep crate and CLI classes in sync.
2. Use descriptive bilingual destinations, preserve the selected
   language in documentation URLs and identify the new tab before
   activation. Show the underline choices, including a cue for
   the link without a line. Update both guides and exercise the
   example as copied into a separate project.

The shared Link can appear within a sentence. Keep large touch
targets in the example. Keep native navigation, scheme filtering
and the existing `link` feature. No router or script is needed.
Revisit the palette if `npm run verify:site` fails the new Link
preset checks.

## Acceptance

Check regular and hovered text across all presets. Exercise
keyboard focus, forced colors, narrow widths, double text,
RTL, class overrides and external attributes. Run workspace
tests, template parity, generated fixtures and `npm run verify`.
Test the optimized site and both languages. Check both install
modes with `npm run verify:example-installs -- --run link_variants`
and its `--copy` variant. Compare full and scoped styles.
