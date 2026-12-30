use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonVariant, SonnerAction, SonnerContent, SonnerDescription, SonnerIcon, SonnerTitle,
  SonnerToast, SonnerVariant, SonnerViewport,
};

#[component]
pub fn SonnerVariantsDemo(#[props(default)] zh: bool) -> Element {
  let mut shown = use_signal(|| None::<usize>);
  let variants = if zh {
    [
      ("成功", SonnerVariant::Success, "日程已创建"),
      ("提示", SonnerVariant::Info, "有新版本可用"),
      ("警告", SonnerVariant::Warning, "存储空间即将用尽"),
      ("错误", SonnerVariant::Error, "上传失败"),
    ]
  } else {
    [
      ("Success", SonnerVariant::Success, "Event created"),
      ("Info", SonnerVariant::Info, "New version available"),
      ("Warning", SonnerVariant::Warning, "Storage almost full"),
      ("Error", SonnerVariant::Error, "Upload failed"),
    ]
  };

  let mut triggers = use_signal(move || vec![None::<Rc<MountedData>>; variants.len()]);

  rsx! {
    div { class: "@container flex flex-wrap gap-2 [&_button:focus-visible]:outline-hidden",
      for (index, (label, variant, _)) in variants.into_iter().enumerate() {
        Button {
          key: "{variant:?}",
          r#type: "button",
          variant: ButtonVariant::Outline,
          class: "scroll-mt-20 scroll-mb-2",
          attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
            triggers.write()[index] = Some(event.data());
          })],
          onclick: move |_| shown.set(Some(index)),
          "{label}"
        }
      }
      // Keep every trigger reachable when the message would cover it.
      SonnerViewport {
        class: "pointer-events-none max-h-dvh overflow-y-auto p-[min(5%,1rem)] @max-[40em]:static @max-[40em]:z-auto @max-[40em]:p-0 @max-[40em]:max-w-none",
        "aria-label": if zh { "站点通知" } else { "Site notifications" },
        if let Some((index, (_, variant, title))) = shown().map(|i| (i, variants[i])) {
          SonnerToast {
            key: "{variant:?}",
            variant,
            class: "flex shrink-0 flex-wrap gap-2 p-[min(5%,1rem)]",
            on_dismiss: move |_| shown.set(None),
            SonnerIcon { variant }
            SonnerContent { class: "min-w-0 grow basis-[min(9rem,70%)] wrap-anywhere",
              SonnerTitle { class: "leading-tight", "{title}" }
              SonnerDescription {
                variant,
                if zh { "通知将在 5 秒后关闭。" } else { "Dismisses after five seconds." }
              }
            }
            SonnerAction {
              class: "scroll-mt-20 scroll-mb-2 focus-visible:ring-[color:var(--dxui-focus,var(--popover-foreground))]",
              on_dismiss: move |_| {
                shown.set(None);
                if let Some(button) = triggers.read()[index].clone() {
                  spawn(async move {
                    let _ = button.set_focus(true).await;
                  });
                }
              },
              if zh { "关闭通知" } else { "Dismiss" }
            }
          }
        }
      }
    }
  }
}
