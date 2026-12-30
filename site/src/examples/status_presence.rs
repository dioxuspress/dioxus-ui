use dioxus::prelude::*;
use dioxus_shadcn::{Status, StatusVariant};

#[component]
pub fn StatusPresenceDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    ul {
      lang: if zh { "zh" } else { "en" },
      class: "grid grid-cols-1 gap-3 text-sm wrap-anywhere",
      for (variant, en, cn) in [
        (StatusVariant::Success, "All systems operational", "所有系统运行正常"),
        (StatusVariant::Warning, "Degraded performance", "性能下降"),
        (StatusVariant::Destructive, "Major outage", "严重故障"),
        (StatusVariant::Info, "Scheduled maintenance", "计划维护"),
        (StatusVariant::Neutral, "Not monitored", "未监控"),
      ] {
        li { key: "{en}", class: "flex items-center gap-2",
          Status { variant }
          if zh { "{cn}" } else { "{en}" }
        }
      }
    }
  }
}
