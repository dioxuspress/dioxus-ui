use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant, Input, Join, JoinOrientation};

#[component]
pub fn JoinVerticalDemo(#[props(default)] zh: bool) -> Element {
  let sections = [
    (if zh { "表单" } else { "Forms" }, ["Input", "Checkbox", "Switch"]),
    (if zh { "浮层" } else { "Overlays" }, ["Dialog", "Drawer", "Tooltip"]),
    (if zh { "布局" } else { "Layout" }, ["Card", "Join", "Separator"]),
  ];
  let mut active = use_signal(|| 0_usize);
  let mut query = use_signal(String::new);
  let mut field = use_signal(|| None::<Rc<MountedData>>);
  let filter = query.read().trim().to_ascii_lowercase();
  let matches = sections[active()]
    .1
    .into_iter()
    .filter(|name| name.to_ascii_lowercase().contains(&filter))
    .collect::<Vec<_>>();

  rsx! {
    div { class: "mx-auto flex max-w-xl flex-wrap items-start gap-4 p-1 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      Join {
        orientation: JoinOrientation::Vertical,
        class: "grow basis-36 [&>*:not(:first-child)]:mt-0 [&>*:not(:first-child)]:border-t-0",
        role: "group",
        "aria-label": if zh { "组件分类" } else { "Component categories" },
        for (index, (label, _)) in sections.into_iter().enumerate() {
          Button {
            key: "{index}", class: "justify-start",
            variant: if active() == index { ButtonVariant::Primary } else { ButtonVariant::Outline },
            "aria-pressed": (active() == index).to_string(),
            onclick: move |_| active.set(index),
            "{label}"
          }
        }
      }
      div { class: "@container grid min-w-0 flex-1 basis-56 grid-cols-1 gap-2",
        Join { class: "@max-[15em]:flex-col [&>*:not(:first-child)]:ml-0",
          Input {
            class: "h-auto min-w-0 px-[min(5cqi,0.75rem)] @max-[15em]:rounded-t-md! @max-[15em]:rounded-b-none! @[15em]:rtl:rounded-s-md! @[15em]:rtl:rounded-e-none!",
            attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| field.set(Some(event.data())))],
            "aria-label": if zh { "筛选组件" } else { "Filter components" },
            placeholder: if zh { "筛选组件" } else { "Filter" },
            value: query(),
            on_value_change: move |next| query.set(next),
          }
          Button {
            variant: ButtonVariant::Secondary,
            class: "shrink-0 @max-[15em]:rounded-t-none! @max-[15em]:rounded-b-md! @[15em]:rtl:rounded-e-md! @[15em]:rtl:rounded-s-none!",
            disabled: query.read().is_empty(),
            onclick: move |_| {
              query.set(String::new());
              if let Some(input) = field() {
                spawn(async move {
                  let _ = input.set_focus(true).await;
                });
              }
            },
            if zh { "清空" } else { "Clear" }
          }
        }
        div { role: "status", class: "text-sm",
          if matches.is_empty() {
            p { class: "text-muted-foreground", if zh { "没有匹配的组件。" } else { "No matching components." } }
          } else {
            ul { class: "divide-y divide-border",
              for name in matches {
                li { key: "{name}", class: "px-[min(5cqi,0.75rem)] py-1.5 font-mono", "{name}" }
              }
            }
          }
        }
      }
    }
  }
}
