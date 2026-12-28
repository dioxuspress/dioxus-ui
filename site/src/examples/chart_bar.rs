use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, ChartBarSeries, ChartColorToken, ChartDescription,
  ChartDomain, ChartFallbackRow, ChartFallbackTable, ChartLegend, ChartPoint, ChartRoot,
  ChartScale, ChartSeries, ChartSvg, ChartTitle, ChartTooltipSlot,
};

// Sessions in thousands, January through May.
const DESKTOP: [f64; 5] = [18.0, 26.0, 21.0, 32.0, 29.0];
const MOBILE: [f64; 5] = [11.0, 15.0, 19.0, 24.0, 22.0];

#[component]
pub fn ChartBarDemo(#[props(default)] zh: bool) -> Element {
  let mut active = use_signal(|| Some(3_usize));
  let (months, desktop, mobile) = if zh {
    (["1月", "2月", "3月", "4月", "5月"], "桌面端", "移动端")
  } else {
    (["Jan", "Feb", "Mar", "Apr", "May"], "Desktop", "Mobile")
  };
  let amount = |v: f64| if zh { format!("{:.1}万", v / 10.0) } else { format!("{v}k") };
  // Offset only the drawing coordinates. Both bars still belong to the same month.
  let bars = |values: [f64; 5], offset: f64| {
    values.into_iter().enumerate().map(|(i, v)| ChartPoint::new(i as f64 + offset, v)).collect()
  };
  let x = ChartScale::new(ChartDomain::new(-0.6, 4.6), ChartDomain::new(40.0, 600.0));
  let y = ChartScale::new(ChartDomain::new(0.0, 36.0), ChartDomain::new(280.0, 32.0));
  let mut rows = Vec::new();
  for (i, month) in months.into_iter().enumerate() {
    for (id, label, value) in [("desktop", desktop, DESKTOP[i]), ("mobile", mobile, MOBILE[i])] {
      rows.push(ChartFallbackRow {
        series_id: id.into(),
        series_label: label.into(),
        x_label: month.into(),
        y_label: amount(value),
        missing: false,
      });
    }
  }

  rsx! {
    div { class: "@container mx-auto grid max-w-xl grid-cols-1 gap-4",
      div {
        role: "group",
        "aria-label": if zh { "选择月份" } else { "Select a month" },
        class: "grid grid-cols-2 gap-2 @[13em]:grid-cols-3 @[26em]:grid-cols-6",
        for (i, month) in months.into_iter().enumerate() {
          Button {
            key: "{i}",
            r#type: "button",
            size: ButtonSize::Xs,
            variant: if active() == Some(i) { ButtonVariant::Primary } else { ButtonVariant::Outline },
            "aria-pressed": (active() == Some(i)).to_string(),
            onclick: move |_| active.set(Some(i)),
            "{month}"
          }
        }
        Button {
          r#type: "button",
          size: ButtonSize::Xs,
          variant: ButtonVariant::Ghost,
          onclick: move |_| active.set(None),
          if zh { "清除" } else { "Clear" }
        }
      }
      ChartRoot {
        ChartSvg { title_id: "chart-bar-title", description_id: "chart-bar-description",
          ChartTitle { id: "chart-bar-title", if zh { "每月会话数" } else { "Monthly sessions" } }
          ChartDescription { id: "chart-bar-description",
            if zh { "1 月至 5 月桌面端和移动端的会话次数。" } else { "Desktop and mobile sessions from January to May." }
          }
          if let Some(i) = active() {
            rect { class: "fill-muted", x: x.scale(i as f64) - 42.0, y: 12, width: 84, height: 288, rx: 12 }
          }
          ChartBarSeries {
            series: ChartSeries::new("desktop", desktop, bars(DESKTOP, -0.14)),
            x_scale: x, y_scale: y, color: ChartColorToken::Chart1, bar_width: 24.0,
          }
          ChartBarSeries {
            series: ChartSeries::new("mobile", mobile, bars(MOBILE, 0.14)),
            x_scale: x, y_scale: y, color: ChartColorToken::Chart2, bar_width: 24.0,
          }
        }
        div { role: "status",
          ChartTooltipSlot { class: "static mt-2 px-2 shadow-none", visible: active().is_some(),
            if let Some(i) = active() {
              div { class: "flex flex-wrap items-center gap-x-4 gap-y-1 text-xs tabular-nums",
                strong { "{months[i]}" }
                span { "{desktop} {amount(DESKTOP[i])}" }
                span { "{mobile} {amount(MOBILE[i])}" }
              }
            }
          }
        }
        ChartLegend {
          span { class: "inline-flex items-center gap-2",
            span { class: "size-2.5 rounded-sm bg-chart-1" }
            "{desktop}"
          }
          span { class: "inline-flex items-center gap-2",
            span { class: "size-2.5 rounded-sm bg-chart-2" }
            "{mobile}"
          }
        }
        ChartFallbackTable {
          rows,
          class: "text-xs wrap-anywhere [&_td]:whitespace-nowrap",
          caption: if zh { "各月会话次数（按平台）" } else { "Monthly sessions by platform" },
        }
      }
    }
  }
}
