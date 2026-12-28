use dioxus::prelude::*;
use dioxus_shadcn::{Stat, StatDescription, StatFigure, StatGroup, StatTitle, StatValue};

#[component]
pub fn StatRevenueDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    StatGroup { class: "w-full max-w-3xl", "aria-label": if zh { "订阅业务" } else { "Subscription metrics" },
      Stat {
        StatTitle { if zh { "营收" } else { "Revenue" } }
        StatValue { class: "@max-[8em]/stat:text-[1.375rem]", "$45,231" }
        StatDescription { if zh { "环比增长 20.1%" } else { "Up 20.1% this month" } }
        StatFigure { "aria-hidden": "true",
          svg {
            class: "h-6 w-12 text-primary",
            view_box: "0 0 48 24", fill: "none",
            path { d: "M2 20 11 12 18 15 29 6 36 9 46 2", stroke: "currentColor",
              stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2.5" }
          }
        }
      }
      Stat {
        StatTitle { if zh { "订阅数" } else { "Subscriptions" } }
        StatValue { "2,350" }
        StatDescription { if zh { "本周新增 180" } else { "180 new this week" } }
      }
      Stat {
        StatTitle { if zh { "流失率" } else { "Churn" } }
        StatValue { "1.2%" }
        StatDescription { if zh { "环比下降 0.4%" } else { "Down 0.4% this month" } }
      }
    }
  }
}
