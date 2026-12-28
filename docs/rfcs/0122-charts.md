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

## Table results

With the original ten bar rows, including the long decimal, both
browsers now measure all three tables at 262 px and 206 px at the
two sizes. In a separate trial, replace a series label with
`UnbrokenOfficeIdentifier`, the value with `missing` and the caption
with `AnnualRevenueInUSDByQuarterAndOffice`. At 200% text no cell or
caption overflows in either direction. The row headers align at
the start and values at the end in LTR and RTL.

`cargo test -p dioxus-shadcn --no-default-features --features chart --lib chart::tests`
first failed on the missing wrap rule, with nine other tests passing.
All ten now pass, including the missing row and class override checks.
At this point the donut still needed its own size limit.

## Example results

The earlier layout failed the pressed-state check on January.
The Dashboard table read 0 through 5 instead of January to June.
Each month now has a button with `aria-pressed`. Enter and Space
update the selected pair and the live reading. The selection
survives changing language. Clearing it removes the reading and
marker while leaving the ten rows available. The dashboard uses
English months and amounts from $18k through $36k.

Render title and description inside the SVG. Use the same sample
values in both locales. The examples show 32,000 sessions as
`32k` in English and `3.2万` in Chinese. The revenue example uses
USD, consistent with the dashboard. The donut computes the total
from the slices. The center label fits inside the ring at 11em
and moves below it when the chart is narrower.

Page width alone missed several issues. At 200% text the first
Chinese source label left just 54 px for 4200 and its final digit
wrapped. The shorter label `直接` fits alongside both values.
With a wider font the English names still competed with the
values. Adding 0.12em of letter spacing reproduced split numbers
with the default font. Restoring normal word wrapping in data
cells fixed English but still allowed Chinese line breaks before
`月` and `万`. Use `wrap-anywhere` for long labels and
`[&_td]:whitespace-nowrap` for the short months and amounts in
these three examples. Keep the general table able to wrap raw
numbers and other unbounded strings.

The extended check also caught a caption overflow in Chromium 149.
With 200% text and 0.12em spacing the original Chinese revenue
caption needed 215 px. Changing it to `月收入（美元）` kept the
month and currency and brought the table back to 206 px.

## Verification

Use `npm run verify:site -- --navigation --webkit-search` for
layout, touch and keyboard checks. Follow the [Chart checks](../quality-gates.md)
for clipboard installs. The full site run also checks the dashboard.

At 320 px, repeat all five selections in English and Chinese with
Compact, Default and Touch at 16, 20, 24, 28 and 32 px root size.
Chrome 159 and WebKit 26.5 each passed 150 selections, including
50 simulated taps. Both bars stayed inside the selection marker.
The reading stayed below the plot and the total stayed inside
the hole or below the donut. All 20 table rows remained visible.
Changing to Verdana at double size wrapped some English series
names and kept all values on one line.

Both pages passed eight axe and text contrast checks across
English and Chinese, light and dark. The 102-page width survey
changed only Chart, from 500 px to 320 px in both languages and
both engines. See the [remaining pages](../roadmap.md#recheck-at-double-text-size).
The optimized site's CSS, JS and WASM total 1,649,593 bytes
at gzip level 9, up 4,685 bytes including the examples and docs.
This measurement is for the docs site. The line and donut
examples still require only `chart`. The bar example also uses
`button`. No physical device, native WebView, Firefox or screen
reader was tested.

The three examples ran in isolated Web apps with strict CSP in
both local installation modes. The same three Chinese examples,
copied from optimized Pages, passed with the published 0.11.0
crate and CLI. The published packages retain their earlier table
defaults. The updated Dashboard source also passed its standalone
local copy test, including all six month names and amounts. Refresh
the dashboard block separately if you copied that example.
