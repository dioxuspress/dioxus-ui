# RFC 0122: Chart labels and reflow

- Baseline `bb3a13e2`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M267](../../TODOs.md#m267-chart-labels-and-reflow)

## Reproduction

Open Chart in English and Chinese at 320 px. At 100% the three
previews fit in 262 px. At 200% the page needs 500 px in Chrome
159 and WebKit 26.5. The donut takes 384 px of 206 px available.
After limiting its width and the bar grid, the tables still need
218 and 443 px. Temporarily hiding both brings the page back to
320 px but removes the values readers need.

The bar chart shows April as 32k and 24k. The table lists desktop
at 2.86 and mobile at 3.14 with no units. March even includes
`1.8599999999999999`. These are horizontal drawing positions.
The line chart and the dashboard block use zero-based month
indices. All three Chart examples stay in English on the Chinese
page. At desktop width the floating tooltip covers the April bar.

## Decisions for this version

1. Keep the native table, caption, row headers and missing values.
   Allow long labels to wrap in the crate and CLI copy, align
   numbers and separate rows. Keep class overrides. Exercise the
   old long coordinates before changing the examples.
2. Use the existing `ChartFallbackRow` labels for month and unit
   formatting. Keep raw numeric coordinates in `chart_fallback_rows`
   for continuous data. Translate all three examples including the
   SVG names. Use the dashboard's existing English month range
   for its six rows. Keep plots, tables and the selected month
   tied to the same sample values. Keep the status in flow so it
   cannot cover the bars. Preserve selection across language changes.

Use the theme's surface, foreground, muted text, border and chart
colors. Keep the existing sans face with tabular digits. Align row
labels at the start and values at the end. Center the donut total
in the hole when it fits and place it below at narrow widths.
Keep the visible legend and every table row. No additional feature,
dependency, JavaScript measurement or locale API is needed.

## Acceptance

Check 320 px at 100% and 200% text in both languages and engines.
Check that each figure, table, value and total fits. Compare all
months and units with the selection, exercise keyboard and touch,
and check SVG labels and the dashboard table. Run the site navigation
gate with `--webkit-search`, install both copies of each example
and compare with published 0.11.0. Check template parity, strict
CSP, hydration and the optimized Pages build. Repeat the 102-page
width survey to find the next group.
