use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{Fab, FabAction};

#[component]
fn Icon(path: &'static str) -> Element {
  rsx! {
    svg {
      "aria-hidden": "true",
      class: "max-h-[26px] max-w-[26px]",
      view_box: "0 0 24 24",
      fill: "none",
      stroke: "currentColor",
      stroke_width: "2",
      stroke_linecap: "round",
      stroke_linejoin: "round",
      path { d: path }
    }
  }
}

#[component]
pub fn FabSpeedDialDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut last = use_signal(|| ("Nothing yet", "尚未创建"));
  let mut trigger = use_signal(|| None::<Rc<MountedData>>);
  let mut choose = move |result| {
    last.set(result);
    // Published 0.11.0 only restores focus on Escape.
    if let Some(button) = trigger() {
      spawn(async move {
        let _ = button.set_focus(true).await;
      });
    }
  };
  let (en, cn) = last();
  let trigger_icon = if open() { "M6 6l12 12M18 6L6 18" } else { "M12 5v14M5 12h14" };
  let action_class = "gap-[8px] [&>span:last-child]:size-[min(2.75rem,52px)]";

  rsx! {
    // A phone-sized frame; in an app the Fab is fixed to the viewport.
    div {
      lang: if zh { "zh" } else { "en" },
      class: "mx-auto flex min-h-[min(20rem,460px)] w-72 max-w-full flex-col justify-between gap-4 rounded-xl border border-border bg-muted/30 p-[12px] wrap-anywhere",
      p { role: "status", class: "text-sm text-foreground", if zh { "{cn}" } else { "{en}" } }
      Fab {
        class: "self-end [&>button]:size-[min(3.5rem,64px)] forced-colors:[&_button:focus-visible]:[outline:2px_solid_ButtonText]",
        fixed: false,
        "aria-label": if zh { "新建" } else { "Create" },
        attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| trigger.set(Some(event.data())))],
        icon: rsx! { Icon { path: trigger_icon } },
        open: open(),
        on_open_change: move |next| open.set(next),
        FabAction {
          label: if zh { "照片" } else { "Photo" },
          class: action_class,
          onclick: move |_| choose(("Photo created", "已创建照片")),
          Icon { path: "M4 8h3l2-3h6l2 3h3v11H4zM12 17a4 4 0 1 0 0-8 4 4 0 0 0 0 8z" }
        }
        FabAction {
          label: if zh { "笔记" } else { "Note" },
          class: action_class,
          onclick: move |_| choose(("Note created", "已创建笔记")),
          Icon { path: "M5 4h10l4 4v12H5zM9 12h6M9 16h6" }
        }
        FabAction {
          label: if zh { "日程" } else { "Event" },
          class: action_class,
          onclick: move |_| choose(("Event created", "已创建日程")),
          Icon { path: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4" }
        }
      }
    }
  }
}
