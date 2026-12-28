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
  let slot = "@max-[15em]:w-[25cqi] @max-[15em]:min-w-0 @max-[15em]:px-0";

  rsx! {
    div { class: "@container mx-auto grid w-full max-w-sm grid-cols-1 gap-3 p-1 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      form {
        onsubmit: move |event| {
          event.prevent_default();
          query.set(draft.read().trim().to_ascii_lowercase());
          page.set(1);
        },
        Join { class: "w-full @max-[15em]:flex-col {joined}",
          Input {
            class: "h-auto min-w-0 px-[min(5cqi,0.75rem)] @max-[15em]:rounded-t-md! @max-[15em]:rounded-b-none! @[15em]:rtl:rounded-s-md! @[15em]:rtl:rounded-e-none!",
            "aria-label": if zh { "搜索 Rust 包" } else { "Search crates" },
            placeholder: if zh { "包名" } else { "Crate name" },
            value: draft(),
            on_value_change: move |value| draft.set(value),
          }
          Button {
            r#type: "submit",
            class: "shrink-0 @max-[15em]:rounded-t-none! @max-[15em]:rounded-b-md! @[15em]:rtl:rounded-e-md! @[15em]:rtl:rounded-s-none!",
            if zh { "搜索" } else { "Search" }
          }
        }
      }
      div { role: "status", class: "grid gap-2 text-sm",
        if matches.is_empty() {
          p { class: "text-muted-foreground", if zh { "没有匹配的包。" } else { "No matching crates." } }
        } else {
          ul { class: "divide-y divide-border rounded-md border border-border",
            for name in matches.iter().skip((current - 1) * 2).take(2) {
              li { key: "{name}", class: "px-[min(5cqi,0.75rem)] py-2 font-mono", "{name}" }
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
            variant: ButtonVariant::Outline, class: "px-2 {slot} rtl:rounded-s-md! rtl:rounded-e-none!", disabled: current == 1,
            "aria-label": if zh { "上一页" } else { "Previous page" },
            onclick: move |_| page.set(current - 1),
            span { class: "@max-[15em]:hidden", if zh { "上一页" } else { "Prev" } }
            span { class: "@[15em]:hidden rtl:-scale-x-100", "aria-hidden": "true", "←" }
          }
          for number in 1..=pages {
            Button {
              key: "{number}", class: "w-12 px-0 {slot}",
              variant: if current == number { ButtonVariant::Primary } else { ButtonVariant::Outline },
              "aria-current": (current == number).then_some("page"),
              onclick: move |_| page.set(number),
              "{number}"
            }
          }
          Button {
            variant: ButtonVariant::Outline, class: "px-2 {slot} rtl:rounded-e-md! rtl:rounded-s-none!", disabled: current == pages,
            "aria-label": if zh { "下一页" } else { "Next page" },
            onclick: move |_| page.set(current + 1),
            span { class: "@max-[15em]:hidden", if zh { "下一页" } else { "Next" } }
            span { class: "@[15em]:hidden rtl:-scale-x-100", "aria-hidden": "true", "→" }
          }
        }
      }
    }
  }
}
