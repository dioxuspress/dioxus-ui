# Chart

Chart combines SVG series, legends and data tables for line, area,
bar, pie and donut charts.

## Source Copy

```bash
dxui add chart
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["chart"] }
```

## API Surface

- `ChartRoot`
- `ChartSvg`
- `ChartTitle`
- `ChartDescription`
- `ChartLegend`
- `ChartFallbackTable`
- `ChartTooltipSlot`
- `ChartLineSeries`
- `ChartBarSeries`
- `ChartAreaSeries`
- `ChartPoint`
- `ChartSeries`
- `ChartDomain`
- `ChartScale`
- `ChartColorToken`
- `ChartFallbackRow` (`ChartFallbackTable`'s `rows`)
- `chart_fallback_rows`
- `chart_summary`
- `chart_domain`, `chart_scale_value`, `chart_view_box`
- `ChartPieSeries`, `ChartSlice`
- `CHART_COLOR_CLASSES`

### Pie and donut charts

`ChartPieSeries` draws `slices`, each a `ChartSlice` with an id, a label, a
value, and a color, as shares of their total, from the top and clockwise:

```rust
ChartSvg { view_box: chart_view_box(200.0, 200.0), title_id: "traffic-title", description_id: "traffic-description",
  ChartTitle { id: "traffic-title", "Traffic sources" }
  ChartDescription { id: "traffic-description", "Visits from direct links and search." }
  ChartPieSeries {
    inner_radius: 60.0,
    slices: vec![
      ChartSlice::new("direct", "Direct", 4200.0, ChartColorToken::Chart1),
      ChartSlice::new("search", "Search", 3100.0, ChartColorToken::Chart2),
    ],
  }
}
```

`center` (default `(100.0, 100.0)`) and `radius` (default 96) are in view box
units; `inner_radius` above zero makes a donut, and `gap` (default 2) outlines
slices with the background color. Values that are negative, zero, or not
finite draw nothing. `ChartColorToken::Chart1` to `Chart5` read the
`--chart-1` to `--chart-5` tokens, which every theme preset sets (see
[RFC 0065](../rfcs/0065-pie-and-donut-charts.md)).

`chart_color_class` lives in the primitives crate, which Tailwind's `@source`
does not scan in crate mode; `CHART_COLOR_CLASSES` spells its classes out in
this crate so they are generated.

### Months and units

`chart_fallback_rows` uses each point's numeric coordinates. For
categories, set `x_label` to the month and `y_label` to a formatted
value from your data. Keep bar offsets in the plot. For example,
April's desktop and mobile bars sit at 2.86 and 3.14, but both rows
say `Apr`. Choosing April shows `32k` and `24k` sessions. Clear hides
the reading and leaves the table available.

The line and donut examples only need `chart`. The month buttons
also use `button`. Select a language before copying the example
to include the matching entry point.

### Narrow tables

The next release lets `ChartFallbackTable` wrap long labels and
aligns values at the inline end. It keeps a native table with one
row header per point. Refresh `chart.rs` and rebuild Tailwind for
source copies. With 0.11.0, add `class: "wrap-anywhere"` to the
table to allow long labels to break.

## Accessibility Notes

Use `ChartSvg` with a stable title ID and description ID. Provide
`ChartFallbackTable` or an adjacent table for non-trivial data. Series must be
identified by text, not color alone: give pie slices a legend with their
labels, and their values in `ChartFallbackTable`. Tooltip content is supplemental; pointer
tracking, keyboard cursor exploration, formatting, localization, and external
chart backends remain app-owned.
