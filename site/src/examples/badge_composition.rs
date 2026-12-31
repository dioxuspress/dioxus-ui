use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeSize, BadgeStyle, BadgeVariant, Button, ButtonSize, ButtonVariant};

const TAGS: [&str; 3] = ["Rust", "Dioxus 0.7", "Tailwind v4"];
const RESET: usize = TAGS.len();

#[component]
pub fn BadgeCompositionDemo(#[props(default)] zh: bool) -> Element {
  let mut unread = use_signal(|| true);
  let mut tags = use_signal(|| (0..TAGS.len()).collect::<Vec<_>>());
  let mut buttons = use_signal(|| vec![None::<Rc<MountedData>>; TAGS.len() + 1]);
  let mut pending = use_signal(|| None::<usize>);

  // Restored tags need a fresh mount before they can receive focus.
  use_effect(move || {
    if let Some(i) = pending()
      && let Some(button) = buttons.read()[i].clone()
    {
      pending.set(None);
      spawn(async move {
        let _ = button.set_focus(true).await;
      });
    }
  });

  let inbox = match (zh, unread()) {
    (false, true) => "Inbox, 9 or more unread. Mark all as read",
    (false, false) => "Inbox, all read. Restore unread count",
    (true, true) => "收件箱，至少 9 条未读。全部标为已读",
    (true, false) => "收件箱，全部已读。恢复未读数量",
  };
  let remove = if zh { "移除" } else { "Remove" };
  let visible = tags().into_iter().map(|i| (i, TAGS[i]));

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "grid grid-cols-1 gap-4 wrap-anywhere",
      div { class: "flex flex-wrap items-center gap-2",
        Badge { variant: BadgeVariant::Success, style: BadgeStyle::Soft, pill: true, class: "gap-1.5",
          span { class: "size-1.5 shrink-0 rounded-full bg-success", "aria-hidden": "true" }
          if zh { "运行正常" } else { "Operational" }
        }
        Badge { variant: BadgeVariant::Warning, style: BadgeStyle::Soft, pill: true, class: "gap-1.5",
          span { class: "size-1.5 shrink-0 rounded-full bg-warning", "aria-hidden": "true" }
          if zh { "性能下降" } else { "Degraded" }
        }
        Button {
          r#type: "button",
          variant: ButtonVariant::Outline,
          size: ButtonSize::Sm,
          class: "gap-2",
          "aria-label": inbox,
          title: inbox,
          onclick: move |_| unread.toggle(),
          if zh { "收件箱" } else { "Inbox" }
          if unread() {
            Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Xs, pill: true, "aria-hidden": "true", "9+" }
          }
        }
      }
      div { class: "flex flex-wrap items-center gap-2", role: "group", "aria-label": if zh { "标签" } else { "Tags" },
        for (i, tag) in visible {
          Badge { key: "{tag}", variant: BadgeVariant::Secondary, class: "border-0 p-0",
            Button {
              r#type: "button",
              variant: ButtonVariant::Ghost,
              size: ButtonSize::Xs,
              class: "h-auto scroll-mt-20 gap-1.5 px-2 py-1 font-semibold hover:text-accent-foreground",
              "aria-label": "{remove} {tag}",
              attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
                buttons.write()[i] = Some(event.data());
              })],
              onclick: move |_| {
                buttons.write()[i] = None;
                let mut remaining = tags.write();
                remaining.retain(|&id| id != i);
                let next = remaining.iter().find(|&&id| id > i).or(remaining.last());
                pending.set(Some(next.copied().unwrap_or(RESET)));
              },
              span { "{tag}" }
              span { class: "text-base leading-none", "aria-hidden": "true", "×" }
            }
          }
        }
        if tags.read().len() < TAGS.len() {
          Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            class: "h-auto scroll-mt-20 py-1",
            attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
              buttons.write()[RESET] = Some(event.data());
            })],
            onclick: move |_| {
              buttons.write()[RESET] = None;
              pending.set((0..TAGS.len()).find(|i| !tags.read().contains(i)));
              tags.set((0..TAGS.len()).collect());
            },
            if zh { "重置标签" } else { "Reset tags" }
          }
        }
      }
    }
  }
}
