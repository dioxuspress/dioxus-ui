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

  rsx! {
    div { class: "flex flex-wrap gap-2",
      for (index, (label, variant, _)) in variants.into_iter().enumerate() {
        Button {
          key: "{variant:?}",
          variant: ButtonVariant::Outline,
          onclick: move |_| shown.set(Some(index)),
          "{label}"
        }
      }
    }
    SonnerViewport {
      class: "max-h-dvh overflow-y-auto p-[min(5%,1rem)]",
      "aria-label": if zh { "站点通知" } else { "Site notifications" },
      if let Some((_, variant, title)) = shown().and_then(|index| variants.get(index)).copied() {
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
            on_dismiss: move |_| shown.set(None),
            if zh { "关闭通知" } else { "Dismiss" }
          }
        }
      }
    }
  }
}
