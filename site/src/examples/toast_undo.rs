use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, ToastAction, ToastDescription, ToastDismissReason, ToastRoot,
  ToastTitle, ToastViewport,
};

#[component]
pub fn ToastUndoDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut reason = use_signal(|| None::<ToastDismissReason>);
  let mut trigger = use_signal(|| None::<Rc<MountedData>>);
  let dismiss = use_callback(move |next| {
    reason.set(Some(next));
    open.set(false);
    if matches!(next, ToastDismissReason::Action | ToastDismissReason::Close)
      && let Some(button) = trigger()
    {
      spawn(async move {
        let _ = button.set_focus(true).await;
      });
    }
  });
  let (english, chinese) = match reason() {
    None => ("None yet", "暂无"),
    Some(ToastDismissReason::Action) => ("Archive undone", "已撤销归档"),
    Some(ToastDismissReason::Close) => ("Closed manually", "手动关闭"),
    Some(ToastDismissReason::Timeout) => ("Timed out", "自动关闭"),
    Some(ToastDismissReason::Programmatic) => ("Closed by app", "应用关闭"),
  };

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "grid grid-cols-1 gap-3 text-balance wrap-anywhere [&_button:focus-visible]:outline-hidden",
      Button {
        r#type: "button",
        variant: ButtonVariant::Outline,
        class: "h-auto w-fit max-w-full scroll-mt-20 py-2",
        attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| trigger.set(Some(event.data())))],
        onclick: move |_| open.set(true),
        if zh { "归档消息" } else { "Archive message" }
      }
      p { class: "text-sm text-muted-foreground", if zh { "上次操作：{chinese}" } else { "Last dismissal: {english}" } }
      ToastViewport {
        class: "pointer-events-none max-h-dvh overflow-y-auto p-[min(5%,1rem)]",
        "aria-label": if zh { "归档通知" } else { "Archive notifications" },
        ToastRoot { open: open(), on_dismiss: dismiss, class: "shrink-0 pr-14",
          ToastTitle { class: "leading-tight", if zh { "消息已归档" } else { "Message archived" } }
          ToastDescription { if zh { "可在归档文件夹中找到。" } else { "Find it in the archive." } }
          ToastAction {
            class: "mt-2 focus-visible:ring-[color:var(--dxui-focus,var(--popover-foreground))]",
            on_dismiss: dismiss,
            if zh { "撤销" } else { "Undo" }
          }
          Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: "absolute right-2 top-2 after:absolute after:inset-0",
            "aria-label": if zh { "关闭通知" } else { "Close notification" },
            onclick: move |_| dismiss.call(ToastDismissReason::Close),
            "×"
          }
        }
      }
    }
  }
}
