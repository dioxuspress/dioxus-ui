use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonVariant, MessageScroller, MessageScrollerBottomAnchor, MessageScrollerContent,
  MessageScrollerIntent, MessageScrollerJumpButton, MessageScrollerMetrics,
  MessageScrollerUnreadMarker, MessageScrollerViewport, message_scroller_is_at_bottom,
};

#[component]
pub fn MessageScrollerChatDemo(#[props(default)] zh: bool) -> Element {
  let mut viewport = use_signal(|| None::<Rc<MountedData>>);
  let mut count = use_signal(|| 8_usize);
  let mut unread = use_signal(|| 0_usize);
  let mut intent = use_signal(|| MessageScrollerIntent::Hold);
  let show = unread() > 0;

  let on_scroll = move |event: ScrollEvent| {
    let metrics = MessageScrollerMetrics::new(
      event.scroll_top(),
      event.client_height().into(),
      event.scroll_height().into(),
    );
    // Clear only after the viewport reaches the end, including manual scrolls.
    if message_scroller_is_at_bottom(metrics, 1.0) {
      if intent() != MessageScrollerIntent::Follow {
        intent.set(MessageScrollerIntent::Follow);
        unread.set(0);
      }
    } else if intent() != MessageScrollerIntent::Hold {
      intent.set(MessageScrollerIntent::Hold);
    }
  };

  // Scroll just the transcript. Only an explicit jump takes keyboard focus.
  let latest = move |focus: bool| async move {
    if let Some(panel) = viewport()
      && let Ok(size) = panel.get_scroll_size().await
    {
      let _ = panel.scroll((0.0, size.height).into(), ScrollBehavior::Instant).await;
      if focus {
        let _ = panel.set_focus(true).await;
      }
    }
  };
  let follow = move |_: ResizeEvent| async move {
    if intent() == MessageScrollerIntent::Follow {
      latest(false).await;
    }
  };

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "mx-auto grid max-w-sm grid-cols-1 gap-3 wrap-anywhere [&_:focus-visible]:[outline:2px_solid_var(--foreground)] [&_:focus-visible]:-outline-offset-4",
      Button {
        r#type: "button",
        variant: ButtonVariant::Outline,
        class: "h-auto scroll-mt-20 px-2 py-2",
        onclick: move |_| {
          count += 1;
          if intent() == MessageScrollerIntent::Hold {
            unread += 1;
          }
        },
        if zh { "接收消息" } else { "Receive a message" }
      }
      MessageScroller {
        class: "rounded-xl border border-border bg-background",
        intent: intent(),
        has_unread: show,
        MessageScrollerViewport {
          class: "h-56 max-h-[60dvh] flex-none scroll-mt-15",
          role: "region",
          "aria-label": if zh { "聊天记录" } else { "Chat history" },
          attributes: vec![
            dioxus::html::onmounted(move |event: MountedEvent| viewport.set(Some(event.data()))),
            dioxus::html::onscroll(on_scroll),
            dioxus::html::onresize(follow),
          ],
          MessageScrollerContent { class: "gap-0 p-2",
            ol {
              class: "flex flex-col gap-2 text-sm",
              onresize: follow,
              for n in 1..=count() {
                li {
                  key: "{n}",
                  class: "max-w-full rounded-xl px-[min(4%,0.625rem)] py-2",
                  class: if n % 2 == 0 {
                    "self-end rounded-ee-sm bg-primary text-primary-foreground"
                  } else {
                    "self-start rounded-es-sm bg-muted text-foreground"
                  },
                  if zh { "消息 {n}" } else { "Message {n}" }
                }
              }
            }
            MessageScrollerBottomAnchor {}
          }
        }
        div { class: "flex flex-wrap items-center justify-center gap-2",
          class: if show { "border-t border-border p-2" },
          div { role: "status",
            MessageScrollerUnreadMarker { visible: show, class: "static text-sm font-medium",
              if zh { "{unread} 条未读" } else { "{unread} unread" }
            }
          }
          MessageScrollerJumpButton {
            visible: show,
            class: "h-auto max-w-full grow px-2 py-1.5",
            onclick: move |_| latest(true),
            if zh { "跳到最新消息" } else { "Jump to latest" }
          }
        }
      }
    }
  }
}
