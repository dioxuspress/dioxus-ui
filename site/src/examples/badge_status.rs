use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeVariant};

#[component]
pub fn BadgeStatusDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "flex flex-wrap items-center gap-2",
      Badge { variant: BadgeVariant::Success, if zh { "已付款" } else { "Paid" } }
      Badge { variant: BadgeVariant::Warning, if zh { "待处理" } else { "Pending" } }
      Badge { variant: BadgeVariant::Info, if zh { "新增" } else { "New" } }
    }
  }
}
