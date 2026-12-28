# RFC 0096: Bilingual Data Examples

- Baseline: `cdd24587`, Dioxus 0.7.10, published consumers on 0.11.0
- Work: [M241](../../TODOs.md#m241-bilingual-data-examples)

## Findings

On the M240 Pages build at 320 × 568, the eight DataTable, Table and
Empty previews keep English controls or headings in Chinese. Selecting
Ada, filtering and switching languages preserves her selection but
shows “1 of 4 row(s) selected” in both languages. A miss leaves a blank
table body. Loading and empty results still offer pagination. The
release and member tables have 342 and 546 pixels of content inside
260 pixels of available width. The page itself fits.

Create project has no handler. Both search actions set the same flag
and the result promises 100 components. The catalog already has 102.

## Design for this version

Use [RFC 0095](0095-bilingual-overlay-examples.md) and one source per
example. The language selects labels. Keep row IDs, versions, names,
dates, money and measurements stable. Preserve the exact query and
store selection by ID. Show the sort direction and count across all
rows even if the selection is filtered out. Give a failed search a
visible message. Preserve page and hidden columns through a change of
language or display mode. Only show pagination for actual data.

The published `DataTableSelectedCount` owns its English sentence.
Try a local status paragraph with the same two typography classes.
Compare the computed styles and run both 0.11.0 installation modes.
Revisit the library surface if the example requires new dependencies
or fails either `npm run verify:example-installs -- --run data_table_users`
or its `--copy` counterpart due to the label. Keep the CLI templates
for DataTable and existing public APIs unchanged if the paragraph works.

Keep table scrolling local. Check the last cells and actions at 320 px.
Give each member action a distinct name and retain the existing motion
check. Show reversible local actions in Empty, avoid a live catalog
dependency and keep these demos self-contained. No external writes.

## Acceptance

1. Exercise the two DataTable demos in both languages. Sort, select,
   filter to zero and recover. Change pages, hide columns and visit
   the loading and empty views. Check both customized installation modes.
2. Check the three Table demos in both languages. Preserve identifiers,
   numeric values, status and motion. Reach the final column at 320 px.
3. Exercise all three Empty demos with the keyboard across language
   changes and reset each flow. Verify all eight isolated examples in
   both modes, the optimized Pages build under strict CSP, light and
   dark themes, and the workspace gates. Record cost and platform limits.

## DataTable measurements

The original English interaction passed through sort, filter and selection
but the Chinese filter lookup failed. With a local paragraph the text
remains 14 px with a 20 px line height and weight 400 in Chromium at
320 px. Both the light and dark computed colors match the original
helper. The selection count includes rows hidden by the current filter.
Changing the view to Loading or Empty hides page and column controls
until the reader returns to Data.

Keeping dates on one line initially hid 94 px of the English release
table at 320 px. Shorter headings and 4 px horizontal padding below
the small breakpoint fit all four columns into 260 px in both languages
on macOS. The scroll container remains available for wider content.

## Table layout

The first translated invoice table passed the page width check but
hid 11 px on the right at 320 px, including part of the last digit.
Let payment methods wrap and reduce cell padding. On the member table
keep the role under the name on small screens and in its own column
from the small breakpoint. At 320 px the amount and action columns
fit in both languages in Chromium and WebKit. The metrics table keeps
its region IDs and units on one line. Its English content measures
350 px in a 260 px scroll area. The browser check reaches the last
value without moving the document horizontally.

Each table has a caption and each Inspect button names its member.
Selecting Grace and switching languages preserves the selection.
The status fade still stops when reduced motion takes effect.

## Empty actions and additional findings

The Create project button on M240 never updates the project list.
Create a local sample, clear or restore filters and request or cancel
access in place. Reuse the same button to keep focus after activation.
Always render a status for assistive technology. Avoid a fixed catalog
count and remove the duplicate Browse all action.

On the first optimized M241 build all three new interaction checks
passed in WebKit. Two further failures need fixes before acceptance.

1. At 320 px in Chinese and 375 px in English, axe reports
   `scrollable-region-focusable` for the regional metrics. The original
   test reached the last cell by assigning `scrollLeft`. Give this demo
   a named, focusable scroll region and test a real arrow key. Keep
   the scroll area local to this example. A mandatory Tab stop on
   every non-scrolling table would burden unrelated consumers.
2. Rapidly reopening and closing Dialog sometimes left the focus on
   the body. Scheduling the close in the frame before initial focus
   reproduced it in five of five trials. The shared modal script exits
   before restoring the opener if the panel was hidden during that
   frame. Apply the same focus restoration rule to this branch and
   the usual close path, including the guard for deliberate focus
   moves outside. Check a normal close, a same-frame close and an
   outside focus target. Keep the crate and generated script identical
   and preserve the existing Escape and scroll lock behavior.

The metrics demo now gives its outer region the table's accessible
name. A grid track keeps the inner table at its intrinsic width so
the focused element owns the scroll. Real left and right arrow keys
reached the last value in Chromium and WebKit at 320 px. The axe
finding cleared at both affected widths.

For Dialog, the test queues Save within the first frame and checks
that focus returns to the trigger. A second case explicitly moves
focus to the language button. The first case failed before the fix.
The modal script and its CLI template now share the same restoration
rule on both exit paths. Thirty rapid reopen and close cycles passed
in Chromium. This change requires an updated crate or a refreshed
`modal_focus.rs` when using a local copy.

## Optimized site measurements

The [English control comparison](../roadmap.md#bilingual-overlay-examples)
went from 134 to 128 previews. The six changes match the six demos
with controls. The invoice and metrics tables had only text and data.
All eight now change their displayed text when switching languages.

At 320 px, 36 header theme choices across both languages and eight
previews produced 576 layout checks in Chromium. Each used Touch
where available or the demo's fixed density. No content escaped the
preview. The metrics region scrolls internally. Five active states
across light and dark at 320 px in Chinese, 375 px in English and
1366 px in Chinese passed 30 axe and text contrast checks after color
transitions settled. The interaction checks also passed in Playwright
WebKit. These were macOS browser checks, without physical mobile devices.

The referenced assets total 1,502,040 bytes at gzip level 9, including
1,438,942 bytes of WASM, 23,456 of JavaScript and 39,642 of CSS. This
is 7,838 bytes above M240 for the whole site. It does not measure the
cost of installing a single component.

## Installation results

The eight demos passed the [isolated clipboard checks](../quality-gates.md#isolated-site-examples)
in both modes. Following the [0.11.0 procedure](0095-bilingual-overlay-examples.md#published-version-check),
all 16 Chinese Web recipes from the optimized site compiled with the
published crate or the tagged CLI. The DataTable users apps passed
sort, selection, an empty filter and recovery at 320 px under strict
CSP. The development versions also passed class overrides, theme
changes and motion opt-out. The two 0.11.0 metrics apps also passed
Tab focus and last-column visibility at 320 px. No demo required
an extra component feature.

Both new Dialog apps built from the development tree passed the
first-frame focus regression under strict CSP. The published 0.11.0
tests above concern the data examples only.
