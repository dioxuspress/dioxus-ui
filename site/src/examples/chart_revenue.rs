use dioxus::prelude::*;
use dioxus_shadcn::{
  ChartAreaSeries, ChartColorToken, ChartDescription, ChartDomain, ChartFallbackTable, ChartLegend,
  ChartLineSeries, ChartPoint, ChartRoot, ChartScale, ChartSeries, ChartSvg, ChartTitle,
  chart_fallback_rows,
};

#[component]
pub fn ChartRevenueDemo(#[props(default)] zh: bool) -> Element {
  let months =
    if zh { ["1月", "2月", "3月", "4月", "5月"] } else { ["Jan", "Feb", "Mar", "Apr", "May"] };
  let label = if zh { "收入" } else { "Revenue" };
  let values = [12.0, 18.0, 15.0, 24.0, 22.0];
  let revenue = ChartSeries::new(
    "revenue",
    label,
    values.iter().enumerate().map(|(i, v)| ChartPoint::new(i as f64, *v)).collect(),
  );
  // Map data to the 640 by 320 view box, leaving room at the edges.
  let x = ChartScale::new(ChartDomain::new(0.0, 4.0), ChartDomain::new(40.0, 600.0));
  let y = ChartScale::new(ChartDomain::new(0.0, 24.0), ChartDomain::new(280.0, 32.0));
  let mut rows = chart_fallback_rows(std::slice::from_ref(&revenue));
  for (i, row) in rows.iter_mut().enumerate() {
    row.x_label = months[i].into();
    row.y_label =
      if zh { format!("{:.1}万", values[i] / 10.0) } else { format!("{}k", values[i]) };
  }

  rsx! {
    ChartRoot { class: "mx-auto max-w-xl",
      ChartSvg { title_id: "chart-revenue-title", description_id: "chart-revenue-description",
        ChartTitle { id: "chart-revenue-title", if zh { "月收入" } else { "Revenue" } }
        ChartDescription { id: "chart-revenue-description",
          if zh { "1 月至 5 月的收入，单位为美元。" } else { "Monthly revenue in US dollars, January to May." }
        }
        ChartAreaSeries { series: revenue.clone(), x_scale: x, y_scale: y, color: ChartColorToken::Primary, baseline: 0.0 }
        ChartLineSeries { series: revenue, x_scale: x, y_scale: y, color: ChartColorToken::Primary }
      }
      ChartLegend {
        span { class: "inline-flex items-center gap-2",
          span { class: "h-2 w-2 rounded-full bg-primary" }
          "{label}"
        }
      }
      ChartFallbackTable {
        rows,
        class: "text-xs wrap-anywhere [&_td]:whitespace-nowrap",
        caption: if zh { "月收入（美元）" } else { "Monthly revenue (USD)" },
      }
    }
  }
}
