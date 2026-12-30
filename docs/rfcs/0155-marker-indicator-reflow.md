# RFC 0155: Marker and Indicator reflow

- Baseline: `76922349`, Dioxus 0.7.10 and published 0.11.0
- Work: [M300](../../TODOs.md#m300-marker-and-indicator-reflow)

## Evidence

On optimized Pages open `/components/marker?lang=en` and
`/components/indicator?lang=en`. At 1366 px and normal text
both examples pass `previewTextOverflow`. At 320 by 560 px
the New label already crosses the preview edge. Double the
root font size. Chrome 159 and WebKit 26.5 both give the
Marker sentences 110 and 108 px for 334 and 198 px of text.
The Today separator fits. The New label extends 9 px beyond
the 206 px preview and the badge extends about 26 px. The
count reaches above the preview. The same failures occur in RTL.

At normal text, test the point 4 px inside the Inbox button's
top end corner. The count receives the hit. The button has
no handler. Neither example changes its content in Chinese.

## Decisions for this version

1. Let the two Marker sentences wrap. When space is tight, put
   the decorative icon above the text. Keep the separator rules
   and short date centered. Use the site's existing language
   option for the rendered and copied example.
2. Leave room for all three Indicator items using logical margins
   and center the items on their corners. Let hits through the
   decorative count. Make Inbox mark the three messages read and
   restore the count on the next activation. Keep the button
   mounted and preserve the local state across language changes.

In a browser experiment both layouts fit after these spacing
changes. MarkerContent deliberately truncates by default and
IndicatorItem can host interactive content. Keep those contracts
and the current feature lists. Revisit shared styling if the
same checks fail with these overrides in a standalone install.

## Acceptance

Extend `npm run verify:site -- --navigation` and
`npm run verify:example-installs -- --run marker_variants indicator_counts`.
Repeat with `--copy`. Check both languages, normal and double
text, narrow and wide columns and both directions. Measure
each badge against the preview and its anchor. Check Enter,
Space, the overlapping touch area and the accessible count.
Compare the recipes against published 0.11.0.
