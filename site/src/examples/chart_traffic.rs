use dioxus::prelude::*;
use dioxus_shadcn::{
  ChartColorToken, ChartDescription, ChartFallbackRow, ChartFallbackTable, ChartLegend,
  ChartPieSeries, ChartRoot, ChartSlice, ChartSvg, ChartTitle, chart_color_class, chart_view_box,
};

#[component]
pub fn ChartTrafficDemo(#[props(default)] zh: bool) -> Element {
  let slices = vec![
    ChartSlice::new("direct", if zh { "直接" } else { "Direct" }, 4_200.0, ChartColorToken::Chart1),
    ChartSlice::new("search", if zh { "搜索" } else { "Search" }, 3_100.0, ChartColorToken::Chart2),
    ChartSlice::new("social", if zh { "社交" } else { "Social" }, 1_600.0, ChartColorToken::Chart3),
    ChartSlice::new("email", if zh { "邮件" } else { "Email" }, 900.0, ChartColorToken::Chart4),
    ChartSlice::new("other", if zh { "其他" } else { "Other" }, 400.0, ChartColorToken::Chart5),
  ];
  let total = slices.iter().map(|slice| slice.value).sum::<f64>();
  let rows = slices
    .iter()
    .map(|slice| ChartFallbackRow {
      series_id: slice.id.clone(),
      series_label: slice.label.clone(),
      x_label: format!("{}%", (slice.value / total * 100.0).round()),
      y_label: slice.value.to_string(),
      missing: false,
    })
    .collect::<Vec<_>>();

  rsx! {
    ChartRoot { class: "mx-auto max-w-sm",
      div { class: "@container relative mx-auto w-full max-w-48",
        ChartSvg {
          view_box: chart_view_box(200.0, 200.0),
          title_id: "chart-traffic-title",
          description_id: "chart-traffic-description",
          ChartTitle { id: "chart-traffic-title", if zh { "访问来源" } else { "Traffic sources" } }
          ChartDescription { id: "chart-traffic-description",
            if zh { "上月共 {total} 次访问，按来源分类。" } else { "{total} visits last month, by source." }
          }
          ChartPieSeries { slices: slices.clone(), inner_radius: 60.0 }
        }
        // Put the total below the ring when the hole is too small for both lines.
        div {
          class: "pointer-events-none grid place-content-center text-center @[11em]:absolute @[11em]:inset-0",
          "data-chart-total": "",
          span { class: "text-2xl font-bold tabular-nums", "{total}" }
          span { class: "text-xs text-muted-foreground", if zh { "次访问" } else { "visits" } }
        }
      }
      ChartLegend { class: "justify-center",
        for slice in slices {
          span { key: "{slice.id}", class: "inline-flex items-center gap-2",
            span { class: "size-2 rounded-full bg-current {chart_color_class(slice.color)}" }
            "{slice.label}"
          }
        }
      }
      ChartFallbackTable {
        rows,
        class: "text-xs wrap-anywhere [&_td]:whitespace-nowrap",
        caption: if zh { "各来源占比和访问次数" } else { "Share and visits by source" },
      }
    }
  }
}
