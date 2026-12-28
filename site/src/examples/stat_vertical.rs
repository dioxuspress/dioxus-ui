use dioxus::prelude::*;
use dioxus_shadcn::{Stat, StatDescription, StatGroup, StatGroupOrientation, StatTitle, StatValue};

#[component]
pub fn StatVerticalDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    StatGroup { orientation: StatGroupOrientation::Vertical, class: "w-full max-w-xs",
      Stat {
        StatTitle { if zh { "活跃节点" } else { "Active nodes" } }
        StatValue { "48" }
        StatDescription { if zh { "分布在 4 个区域" } else { "Across 4 edge regions" } }
      }
      Stat {
        StatTitle { if zh { "构建耗时" } else { "Median build time" } }
        StatValue { "14.2s" }
        StatDescription { if zh { "中位数缩短 3.8 秒" } else { "3.8s faster with caching" } }
      }
      Stat {
        StatTitle { if zh { "剩余错误预算" } else { "Error budget left" } }
        StatValue { "99.4%" }
        StatDescription { if zh { "近 30 天" } else { "Last 30 days" } }
      }
    }
  }
}
