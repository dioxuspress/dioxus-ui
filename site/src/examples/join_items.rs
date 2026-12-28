use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant, Input, Join, JoinOrientation};

#[component]
pub fn JoinItemsDemo(#[props(default)] zh: bool) -> Element {
  let mut draft = use_signal(String::new);
  let mut query = use_signal(String::new);
  let mut page = use_signal(|| 1_usize);
  let filter = query.read();
  let matches = ["dioxus", "dioxus-shadcn", "serde", "serde_json"]
    .into_iter()
    .filter(|name| name.contains(filter.as_str()))
    .collect::<Vec<_>>();
  let pages = matches.len().div_ceil(2);
  let current = page();
  // Also remove the negative margins in published 0.11.0.
  let joined = "[&>*:not(:first-child)]:ml-0 [&>*:not(:first-child)]:border-s-0";

  rsx! {
    div { class: "mx-auto grid w-full max-w-sm gap-3 p-1",
      form {
        onsubmit: move |event| {
          event.prevent_default();
          query.set(draft.read().trim().to_ascii_lowercase());
          page.set(1);
        },
        Join { class: "w-full {joined}",
          Input {
            class: "h-auto min-w-0",
            "aria-label": if zh { "搜索 Rust 包" } else { "Search crates" },
            placeholder: if zh { "搜索 Rust 包" } else { "Search crates" },
            value: draft(),
            on_value_change: move |value| draft.set(value),
          }
          Button { r#type: "submit", class: "shrink-0", if zh { "搜索" } else { "Search" } }
        }
      }
      div { role: "status", class: "grid gap-2 text-sm",
        if matches.is_empty() {
          p { class: "text-muted-foreground", if zh { "没有匹配的包。" } else { "No matching crates." } }
        } else {
          ul { class: "divide-y divide-border rounded-md border border-border",
            for name in matches.iter().skip((current - 1) * 2).take(2) {
              li { key: "{name}", class: "px-3 py-2 font-mono", "{name}" }
            }
          }
        }
      }
      if pages > 1 {
        Join {
          orientation: JoinOrientation::Horizontal,
          class: "justify-self-center {joined}",
          role: "group",
          "aria-label": if zh { "搜索结果分页" } else { "Search result pages" },
          Button {
            variant: ButtonVariant::Outline, class: "px-2", disabled: current == 1,
            onclick: move |_| page.set(current - 1),
            if zh { "上一页" } else { "Prev" }
          }
          for number in 1..=pages {
            Button {
              key: "{number}", class: "w-12 px-0",
              variant: if current == number { ButtonVariant::Primary } else { ButtonVariant::Outline },
              "aria-current": (current == number).then_some("page"),
              onclick: move |_| page.set(number),
              "{number}"
            }
          }
          Button {
            variant: ButtonVariant::Outline, class: "px-2", disabled: current == pages,
            onclick: move |_| page.set(current + 1),
            if zh { "下一页" } else { "Next" }
          }
        }
      }
    }
  }
}
