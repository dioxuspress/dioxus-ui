# Touch targets in the M228 site build

Measured on 2026-12-26 in Chromium at 390 × 844 CSS px, default light
theme. Run `node scripts/controls-verify.mjs --audit-site` for the JSON
records. The test selects Touch in all 182 previews on 102 component
pages. It scrolls each candidate to the center when possible and calls
`elementFromPoint` at nine points in a centered 44 × 44 square, each
outer point 1 px inside the edge. A descendant or associated label
counts as a hit.

## Results

- ColorPicker passed for all 7 controls and NumberInput for all 5 enabled
  controls on their pages. Before the fix, a 24 px native picker missed
  eight points, and a clipped 44 px step button missed six. The separate
  `npm run verify:controls` fixture checks all five sizes and performs 135
  taps per installation mode. The default sizes remain 32/40 and 28/32/40 px.
- Across the site, 577 of 888 candidates missed at least one point on 28
  pages. Calendar and DateTimePicker account for 471 of those candidates.
  Start with those two and Carousel, where center hits also failed.
  Check the scrollable wheel, grid overflow and overlapping hit areas
  before changing individual buttons. Retest the same examples at 390 px.
- The buckets below are exclusive. A center miss takes precedence over an
  edge miss, then a corner miss. The page identifies the example's owner.
  A nested control can come from a different component.

| Page | Checked | Any miss | Center | Edge | Corner only |
| --- | ---: | ---: | ---: | ---: | ---: |
| badge | 4 | 3 | 0 | 3 | 0 |
| breadcrumb | 6 | 6 | 0 | 6 | 0 |
| calendar | 187 | 184 | 50 | 118 | 16 |
| carousel | 10 | 8 | 5 | 3 | 0 |
| checkbox | 9 | 3 | 0 | 2 | 1 |
| collapsible | 1 | 1 | 0 | 0 | 1 |
| data-table | 12 | 1 | 0 | 1 | 0 |
| date-picker | 3 | 1 | 0 | 0 | 1 |
| date-time-picker | 297 | 287 | 76 | 211 | 0 |
| fab | 1 | 1 | 0 | 0 | 1 |
| filter | 5 | 5 | 0 | 5 | 0 |
| footer | 18 | 16 | 0 | 16 | 0 |
| hover-card | 1 | 1 | 0 | 1 | 0 |
| input-group | 5 | 4 | 0 | 4 | 0 |
| join | 11 | 2 | 0 | 2 | 0 |
| link | 5 | 5 | 0 | 5 | 0 |
| megamenu | 1 | 1 | 0 | 1 | 0 |
| navbar | 8 | 3 | 0 | 3 | 0 |
| pagination | 18 | 12 | 0 | 0 | 12 |
| radio-group | 8 | 3 | 0 | 3 | 0 |
| rating | 15 | 13 | 0 | 13 | 0 |
| sidebar | 5 | 2 | 0 | 0 | 2 |
| steps | 6 | 3 | 0 | 3 | 0 |
| swap | 3 | 2 | 0 | 0 | 2 |
| switch | 6 | 3 | 0 | 3 | 0 |
| toolbar | 5 | 2 | 0 | 0 | 2 |
| tooltip | 9 | 1 | 0 | 1 | 0 |
| tree | 5 | 4 | 0 | 4 | 0 |

## Limits

The survey includes enabled, layout-visible inputs, buttons, links,
focusable elements and common interactive ARIA roles in the initial
preview. It skips tab panels themselves. It does not open closed overlays,
test the whole area pixel by pixel or activate every example. Scroll
clipping, overlays, small example-specific styles and rounded corners can
all cause a miss. A round button can pass a diameter check and still miss
the corners of a square. These counts describe the examples under this
test and need individual investigation before attributing a defect to a
component. No physical device or native WebView was tested.
