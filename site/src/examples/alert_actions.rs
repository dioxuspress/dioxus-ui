use dioxus::prelude::*;
use dioxus_shadcn::{
  Alert, AlertDescription, AlertStyle, AlertTitle, AlertVariant, Button, ButtonSize, ButtonVariant,
};

#[component]
pub fn AlertActionsDemo(#[props(default)] zh: bool) -> Element {
  let mut dismissed = use_signal(|| false);
  let mut retried = use_signal(|| 0_u32);
  let mut restore_focus = use_signal(|| false);

  // The toggle mounts in a different place when the notice disappears.
  // Only move focus after a user action, never on the initial render.
  let toggle = rsx! {
    Button {
      r#type: "button",
      variant: ButtonVariant::Outline,
      size: ButtonSize::Sm,
      class: "h-auto w-fit max-w-full scroll-mt-20 px-4 py-1.5",
      attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| async move {
        if *restore_focus.peek() {
          restore_focus.set(false);
          let _ = event.set_focus(true).await;
        }
      })],
      onclick: move |_| {
        restore_focus.set(true);
        dismissed.toggle();
      },
      if dismissed() {
        if zh { "显示更新通知" } else { "Show update notice" }
      } else if zh { "关闭" } else { "Dismiss" }
    }
  };

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid max-w-lg gap-4 text-balance wrap-anywhere @max-[14rem]:[&>[role=alert]]:px-2",
      if dismissed() {
        {toggle}
      } else {
        Alert { variant: AlertVariant::Info, style: AlertStyle::Soft,
          div { class: "flex flex-wrap items-start justify-between gap-3",
            div { class: "flex items-start gap-3 @max-[14rem]:flex-col",
              svg {
                class: "mt-0.5 size-4 shrink-0 text-foreground",
                view_box: "0 0 16 16",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.8",
                "aria-hidden": "true",
                circle { cx: "8", cy: "8", r: "6.5" }
                path { d: "M8 7v4M8 4.8h.01" }
              }
              div {
                AlertTitle { class: "leading-tight", if zh { "CLI 有新版本" } else { "CLI update available" } }
                AlertDescription {
                  if zh { "运行 dxui diff 查看组件模板变更。" }
                  else { "Run dxui diff to review template changes." }
                }
              }
            }
            {toggle}
          }
        }
      }
      Alert { variant: AlertVariant::Warning, style: AlertStyle::Outline,
        div { class: "flex flex-wrap items-center justify-between gap-3",
          div {
            AlertTitle { class: "leading-tight", if zh { "同步已暂停" } else { "Sync paused" } }
            AlertDescription {
              if retried() == 0 {
                if zh { "无法连接远程缓存。" } else { "Could not reach the remote cache." }
              } else if zh {
                "第 {retried} 次重试已排队。"
              } else {
                "Retry attempt #{retried} queued."
              }
            }
          }
          Button {
            r#type: "button",
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Sm,
            class: "h-auto max-w-full scroll-mt-20 px-4 py-1.5",
            onclick: move |_| retried += 1,
            if zh { "重试" } else { "Retry" }
          }
        }
      }
    }
  }
}
