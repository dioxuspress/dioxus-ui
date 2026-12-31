use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, SonnerAction, SonnerContent, SonnerDescription,
  SonnerIcon, SonnerTitle, SonnerToast, SonnerVariant, SonnerViewport,
};

#[derive(Clone, Copy, Eq, PartialEq)]
enum DeployPhase {
  Idle,
  Running,
  Succeeded,
  Failed,
}

#[component]
pub fn SonnerAsyncDemo(#[props(default)] zh: bool) -> Element {
  let mut phase = use_signal(|| DeployPhase::Idle);
  let mut start = use_signal(|| None::<Rc<MountedData>>);
  let mut success = use_signal(|| None::<Rc<MountedData>>);
  let mut pending = use_signal(|| None::<Rc<MountedData>>);
  let mut advance = move |next| {
    phase.set(next);
    pending.set(if next == DeployPhase::Running { success() } else { start() });
  };
  // The next button is disabled until the new phase renders.
  use_effect(move || {
    if let Some(button) = pending() {
      pending.set(None);
      spawn(async move {
        let _ = button.set_focus(true).await;
      });
    }
  });
  let action_class = "min-w-16 scroll-my-2 focus-visible:ring-[color:var(--dxui-focus,var(--popover-foreground))]";
  let running = phase() == DeployPhase::Running;
  let message = match phase() {
    DeployPhase::Idle => None,
    DeployPhase::Running => Some((
      SonnerVariant::Loading,
      if zh { "正在部署" } else { "Deploying release" },
      if zh { "正在上传站点文件。" } else { "Uploading site files." },
    )),
    DeployPhase::Succeeded => Some((
      SonnerVariant::Success,
      if zh { "部署成功" } else { "Release live" },
      if zh { "站点已更新，用时 14 秒。" } else { "Site updated in 14 seconds." },
    )),
    DeployPhase::Failed => Some((
      SonnerVariant::Error,
      if zh { "部署失败" } else { "Deploy failed" },
      if zh { "服务器在 30 秒内未响应。" } else { "No response after 30 seconds." },
    )),
  };

  rsx! {
    div { class: "grid grid-cols-1 gap-3 wrap-anywhere [&_button:focus-visible]:outline-hidden",
      p { class: "text-sm text-muted-foreground",
        if zh { "开始模拟部署，然后选择结果。失败后可以重试。" } else { "Start a test deployment, then choose the outcome. You can retry a failed deploy." }
      }
      div { class: "flex flex-wrap items-center gap-2",
        Button {
          r#type: "button",
          size: ButtonSize::Sm,
          class: "h-auto scroll-mt-20 scroll-mb-2 py-1.5",
          disabled: running,
          attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| start.set(Some(event.data())))],
          onclick: move |_| advance(DeployPhase::Running),
          if zh { "开始部署" } else { "Start deploy" }
        }
        Button {
          r#type: "button",
          variant: ButtonVariant::Outline,
          size: ButtonSize::Sm,
          class: "h-auto scroll-mt-20 scroll-mb-2 py-[calc(0.375rem-1px)]",
          disabled: !running,
          attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| success.set(Some(event.data())))],
          onclick: move |_| advance(DeployPhase::Succeeded),
          if zh { "标记成功" } else { "Mark succeeded" }
        }
        Button {
          r#type: "button",
          variant: ButtonVariant::Outline,
          size: ButtonSize::Sm,
          class: "h-auto scroll-mt-20 scroll-mb-2 py-[calc(0.375rem-1px)]",
          disabled: !running,
          onclick: move |_| advance(DeployPhase::Failed),
          if zh { "模拟失败" } else { "Simulate failure" }
        }
      }
      // Keep the controls usable while the persistent message is open.
      SonnerViewport {
        class: "pointer-events-auto static z-auto max-h-[70dvh] overflow-y-auto p-0 sm:max-w-none",
        "aria-label": if zh { "部署通知" } else { "Deployment notifications" },
        if let Some((variant, title, description)) = message {
          SonnerToast {
            key: "{variant:?}",
            variant,
            class: "flex shrink-0 flex-wrap gap-2 p-[min(5%,1rem)]",
            duration_ms: if variant == SonnerVariant::Success { 5000 } else { 0 },
            on_dismiss: move |_| phase.set(DeployPhase::Idle),
            SonnerIcon { variant }
            SonnerContent { class: "min-w-0 grow basis-[min(9rem,70%)] wrap-anywhere",
              SonnerTitle { class: "leading-tight", "{title}" }
              SonnerDescription { variant, "{description}" }
            }
            div { class: "flex flex-wrap gap-2",
              if variant == SonnerVariant::Error {
                SonnerAction {
                  class: action_class,
                  onclick: move |_| advance(DeployPhase::Running),
                  if zh { "重试" } else { "Retry" }
                }
              }
              SonnerAction {
                class: action_class,
                on_dismiss: move |_| advance(DeployPhase::Idle),
                if zh { "关闭通知" } else { "Dismiss" }
              }
            }
          }
        }
      }
    }
  }
}
