use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeSize, BadgeStyle, BadgeVariant, Button, ButtonSize, Empty, EmptyActions,
  EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle,
};

#[component]
pub fn EmptySearchDemo(#[props(default)] zh: bool) -> Element {
  let mut cleared = use_signal(|| false);

  rsx! {
    Empty { class: "px-[min(6%,2rem)] wrap-anywhere",
      EmptyHeader {
        div { class: "flex h-12 w-12 items-center justify-center rounded-full bg-muted text-foreground",
          svg {
            class: "h-5 w-5",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            "aria-hidden": "true",
            circle { cx: "11", cy: "11", r: "7" }
            path { d: "m20 20-3.5-3.5" }
          }
        }
        EmptyTitle { class: "text-balance",
          if cleared() {
            if zh { "筛选已清除" } else { "Filters cleared" }
          } else if zh { "没有匹配的组件" } else { "No matches" }
        }
        EmptyDescription {
          span { role: "status",
            if cleared() {
              if zh { "可以重新浏览全部组件了。" } else { "You can browse all components again." }
            } else if zh {
              "当前筛选条件下找不到"
              span { class: "inline-block max-w-full align-top", "“date-range-v3”。" }
            } else {
              "No components found for "
              span { class: "inline-block max-w-full align-top", "“date-range-v3”." }
            }
          }
        }
      }
      EmptyContent { class: "flex flex-wrap items-center justify-center gap-2",
        Badge { variant: BadgeVariant::Secondary, style: BadgeStyle::Soft, size: BadgeSize::Sm,
          if cleared() {
            if zh { "标签：全部" } else { "All tags" }
          } else if zh { "标签：表单" } else { "Tag: forms" }
        }
        Badge { variant: BadgeVariant::Secondary, style: BadgeStyle::Soft, size: BadgeSize::Sm,
          if cleared() {
            if zh { "状态：全部" } else { "All statuses" }
          } else if zh { "状态：测试版" } else { "Status: beta" }
        }
      }
      EmptyActions {
        Button {
          r#type: "button",
          size: ButtonSize::Sm,
          class: "h-auto py-1.5",
          onclick: move |_| cleared.toggle(),
          if cleared() {
            if zh { "恢复示例查询" } else { "Restore sample query" }
          } else if zh { "清除筛选" } else { "Clear filters" }
        }
      }
    }
  }
}
