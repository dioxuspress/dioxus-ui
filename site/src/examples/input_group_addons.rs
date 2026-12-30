use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  InputGroup, InputGroupAction, InputGroupAddon, InputGroupAddonPosition, InputGroupControl,
};

#[component]
pub fn InputGroupAddonsDemo(#[props(default)] zh: bool) -> Element {
  let mut website = use_signal(String::new);
  let mut amount = use_signal(|| "120".to_string());
  let mut query = use_signal(|| "dialog".to_string());
  let mut search = use_signal(|| None::<Rc<MountedData>>);
  let mut handle = use_signal(|| "taken".to_string());
  let reserved = handle.read().trim().eq_ignore_ascii_case("taken");

  let padding = "px-[min(4cqi,0.75rem)]";

  rsx! {
    div { class: "@container grid max-w-sm gap-4",
      InputGroup {
        InputGroupAddon { class: padding, bdi { dir: "ltr", "https://" } }
        InputGroupControl {
          input {
            class: "h-11 w-full {padding} outline-none",
            "aria-label": if zh { "网站" } else { "Website" },
            placeholder: "example.com",
            value: website(),
            oninput: move |event| website.set(event.value()),
          }
        }
      }
      InputGroup {
        InputGroupControl {
          input {
            class: "h-11 w-full {padding} outline-none",
            "aria-label": if zh { "金额（美元）" } else { "Amount (USD)" },
            inputmode: "decimal",
            value: amount(),
            oninput: move |event| amount.set(event.value()),
          }
        }
        InputGroupAddon { class: padding, position: InputGroupAddonPosition::End, "USD" }
      }
      InputGroup {
        InputGroupControl {
          input {
            class: "h-11 w-full {padding} outline-none",
            "aria-label": if zh { "搜索组件" } else { "Search components" },
            placeholder: if zh { "搜索组件" } else { "Search components" },
            value: query(),
            onmounted: move |event| search.set(Some(event.data())),
            oninput: move |event| query.set(event.value()),
          }
        }
        InputGroupAction {
          class: padding,
          disabled: query().is_empty(),
          onclick: move |_| {
            query.set(String::new());
            if let Some(input) = search() {
              spawn(async move {
                let _ = input.set_focus(true).await;
              });
            }
          },
          if zh { "清空" } else { "Clear" }
        }
      }
      div { class: "grid gap-1.5",
        InputGroup { invalid: reserved,
          InputGroupAddon { class: padding, "@" }
          InputGroupControl {
            input {
              class: "h-11 w-full {padding} outline-none",
              "aria-label": if zh { "用户名" } else { "Handle" },
              "aria-invalid": reserved.to_string(),
              "aria-describedby": reserved.then_some("input-group-error"),
              value: handle(),
              oninput: move |event| handle.set(event.value()),
            }
          }
        }
        if reserved {
          p { id: "input-group-error", role: "alert", class: "text-xs text-destructive",
            if zh { "此用户名已保留，请换一个。" } else { "This handle is reserved. Try another." }
          }
        }
      }
    }
  }
}
