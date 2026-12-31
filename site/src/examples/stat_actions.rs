use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Stat, StatDescription, StatFigure,
  StatGroup, StatTitle, StatValue,
};

#[component]
pub fn StatActionsDemo(#[props(default)] zh: bool) -> Element {
  let mut credits = use_signal(|| 1240_u32);
  let mut show_usage = use_signal(|| false);
  let mut paid = use_signal(|| false);

  rsx! {
    StatGroup {
      tabindex: "0",
      class: "@container flex w-full max-w-2xl focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-[color:var(--dxui-focus,var(--card-foreground))]",
      "aria-label": if zh { "模拟账户" } else { "Demo account" },
      Stat { class: "flex-1 @max-[36em]:flex-[0_0_100%]",
        StatTitle { if zh { "算力余额" } else { "Compute credits" } }
        StatValue { class: "@max-[8em]/stat:text-2xl", "aria-live": "polite", "${credits}" }
        StatDescription {
          div { class: "mt-2 flex flex-wrap gap-2",
            Button { class: "px-2.5 focus-visible:outline-hidden", size: ButtonSize::Sm, onclick: move |_| credits += 100,
              if zh { "增加 $100" } else { "Add $100" }
            }
            Button {
              class: "px-2.5 focus-visible:outline-hidden",
              variant: ButtonVariant::Outline,
              size: ButtonSize::Sm,
              "aria-expanded": show_usage().to_string(),
              onclick: move |_| show_usage.toggle(),
              if zh { "用量" } else { "Usage" }
            }
          }
          if show_usage() {
            p { class: "mt-2", if zh { "本月已用 $60" } else { "$60 used this month" } }
          }
        }
        StatFigure {
          Badge { variant: BadgeVariant::Outline, if zh { "示例" } else { "Demo" } }
        }
      }
      Stat { class: "flex-1 @max-[36em]:flex-[0_0_100%]",
        StatTitle { if zh { "模拟提现" } else { "Demo payout" } }
        StatValue { class: "@max-[8em]/stat:text-2xl", "aria-live": "polite", if paid() { "$0" } else { "$860" } }
        StatDescription {
          Button {
            class: "mt-2 px-2.5 focus-visible:outline-hidden",
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Sm,
            onclick: move |_| paid.toggle(),
            if paid() {
              if zh { "撤销" } else { "Undo" }
            } else if zh { "提现" } else { "Withdraw" }
          }
        }
        StatFigure {
          if paid() {
            Badge { variant: BadgeVariant::Success, if zh { "已提现" } else { "Paid" } }
          } else {
            Badge { variant: BadgeVariant::Secondary, if zh { "可提现" } else { "Ready" } }
          }
        }
      }
    }
  }
}
