use dioxus::prelude::*;
use dioxus_shadcn::{Select, SelectContent, SelectItem, SelectTrigger};

const LANGUAGES: [(&str, &str); 5] =
  [("rust", "Rust"), ("go", "Go"), ("ts", "TypeScript"), ("python", "Python"), ("zig", "Zig")];

#[component]
pub fn SelectMultipleDemo(#[props(default)] zh: bool) -> Element {
  let mut values = use_signal(|| vec!["rust".to_string()]);
  let selected = LANGUAGES
    .into_iter()
    .filter_map(|(id, name)| values.read().iter().any(|item| item == id).then_some(name))
    .collect::<Vec<_>>();
  let count = selected.len();
  let summary = selected.join(if zh { "、" } else { ", " });

  rsx! {
    div { class: "grid w-full max-w-xs grid-cols-1 gap-2 px-1",
      label { r#for: "select-languages", class: "text-sm font-medium",
        if zh { "编程语言" } else { "Languages" }
      }
      Select {
        id: "select-languages",
        multiple: true,
        values: values(),
        on_values_change: move |next| values.set(next),
        SelectTrigger { "aria-describedby": "selected-languages",
          class: "focus-visible:outline-hidden focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]",
          span { class: "truncate",
            if count == 0 {
              if zh { "请选择" } else { "Choose" }
            } else if zh { "已选 {count} 项" } else { "{count} selected" }
          }
          span {
            "aria-hidden": "true",
            class: "ms-1 size-2 shrink-0 -translate-y-0.5 rotate-45 border-r-2 border-b-2 border-muted-foreground",
          }
        }
        SelectContent {
          for (value, label) in LANGUAGES {
            SelectItem { key: "{value}", value, "{label}" }
          }
        }
      }
      p { id: "selected-languages", role: "status", class: "text-sm wrap-anywhere text-muted-foreground",
        if count == 0 {
          if zh { "可选择多种语言" } else { "Choose one or more languages." }
        } else {
          "{summary}"
        }
      }
    }
  }
}
