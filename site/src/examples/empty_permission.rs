use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Empty, EmptyActions, EmptyDescription, EmptyHeader, EmptyTitle,
};

#[component]
pub fn EmptyPermissionDemo(#[props(default)] zh: bool) -> Element {
  let mut requested = use_signal(|| false);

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
            rect { x: "5", y: "11", width: "14", height: "10", rx: "2" }
            path { d: "M8 11V7a4 4 0 0 1 8 0v4" }
          }
        }
        EmptyTitle { if zh { "工作区访问受限" } else { "Restricted workspace" } }
        EmptyDescription {
          span { role: "status",
            if requested() {
              if zh { "已申请访问权限。此示例不会发送真实请求。" }
              else { "Access requested. This demo sends no real request." }
            } else if zh {
              "只有维护者才能查看账单和生产环境的 API 密钥。"
            } else {
              "Only maintainers can view billing and production API keys."
            }
          }
        }
      }
      EmptyActions {
        Button {
          r#type: "button",
          size: ButtonSize::Sm,
          class: "h-auto py-1.5",
          variant: if requested() { ButtonVariant::Outline } else { ButtonVariant::Primary },
          onclick: move |_| requested.toggle(),
          if requested() {
            if zh { "取消申请" } else { "Cancel request" }
          } else if zh { "申请访问" } else { "Request access" }
        }
      }
    }
  }
}
