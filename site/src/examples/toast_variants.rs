use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, ToastDescription, ToastPlacement, ToastRoot, ToastTitle,
  ToastVariant, ToastViewport,
};

#[component]
pub fn ToastVariantsDemo(#[props(default)] zh: bool) -> Element {
  let levels = if zh {
    [
      ("成功", ToastVariant::Success, "构建成功", "压缩后小于 180 KB。"),
      ("提示", ToastVariant::Info, "有新版本", "刷新页面查看最新文档。"),
      ("警告", ToastVariant::Warning, "配额即将用尽", "本小时已使用 85% 的配额。"),
      ("错误", ToastVariant::Error, "同步失败", "请检查网络后重试。"),
    ]
  } else {
    [
      ("Success", ToastVariant::Success, "Build passed", "Under 180 KB gzipped."),
      ("Info", ToastVariant::Info, "Update ready", "Refresh for the latest docs."),
      ("Warning", ToastVariant::Warning, "Quota low", "85% used this hour."),
      ("Error", ToastVariant::Error, "Sync failed", "Check your network and retry."),
    ]
  };
  let placements = [
    (if zh { "右下角" } else { "Bottom right" }, ToastPlacement::BottomRight),
    (if zh { "右上角" } else { "Top right" }, ToastPlacement::TopRight),
    (if zh { "顶部居中" } else { "Top center" }, ToastPlacement::TopCenter),
  ];
  let mut active = use_signal(|| None::<usize>);
  let mut placement = use_signal(|| ToastPlacement::BottomRight);
  let mut triggers = use_signal(move || vec![None::<Rc<MountedData>>; levels.len()]);

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "grid grid-cols-1 gap-3 text-balance wrap-anywhere [&_button:focus-visible]:outline-hidden",
      div { class: "flex flex-wrap gap-2",
        for (index, (label, variant, _, _)) in levels.into_iter().enumerate() {
          Button {
            key: "{variant:?}",
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            class: "h-auto max-w-full scroll-mt-20 px-4 py-1.5",
            attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
              triggers.write()[index] = Some(event.data());
            })],
            onclick: move |_| active.set(Some(index)),
            "{label}"
          }
        }
      }
      div { class: "flex flex-wrap items-center gap-2 text-xs text-muted-foreground",
        span { if zh { "位置" } else { "Placement" } }
        for (label, value) in placements {
          Button {
            key: "{value:?}",
            r#type: "button",
            variant: if placement() == value { ButtonVariant::Soft } else { ButtonVariant::Ghost },
            size: ButtonSize::Xs,
            class: "h-auto max-w-full scroll-mt-20 py-1.5 forced-colors:aria-pressed:underline",
            "aria-pressed": (placement() == value).to_string(),
            onclick: move |_| placement.set(value),
            "{label}"
          }
        }
      }
      ToastViewport {
        placement: placement(),
        // Also anchor Top center in narrow containers on 0.11.0.
        class: "pointer-events-none max-h-dvh overflow-y-auto p-[min(5%,1rem)] max-sm:data-[placement=top-center]:left-0",
        "aria-label": if zh { "系统通知" } else { "System notifications" },
        if let Some((index, (_, variant, title, description))) = active().map(|i| (i, levels[i])) {
          ToastRoot {
            key: "{index}",
            variant,
            class: "shrink-0 pr-14",
            on_dismiss: move |_| active.set(None),
            ToastTitle { class: "leading-tight", "{title}" }
            ToastDescription { variant, "{description}" }
            Button {
              r#type: "button",
              variant: ButtonVariant::Ghost,
              size: ButtonSize::IconSm,
              class: "absolute right-2 top-2 after:absolute after:inset-0",
              "aria-label": if zh { "关闭通知" } else { "Close notification" },
              onclick: move |_| {
                active.set(None);
                if let Some(button) = triggers.read()[index].clone() {
                  spawn(async move {
                    let _ = button.set_focus(true).await;
                  });
                }
              },
              "×"
            }
          }
        }
      }
    }
  }
}
