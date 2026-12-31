use dioxus::prelude::*;
use dioxus_shadcn::{
  Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList,
  ComboboxStatus, Label,
};

const FRAMEWORKS: [(&str, &str); 5] = [
  ("dioxus", "Dioxus"),
  ("leptos", "Leptos"),
  ("yew", "Yew"),
  ("sycamore", "Sycamore"),
  ("iced", "Iced"),
];

#[component]
pub fn ComboboxSearchDemo(#[props(default)] zh: bool) -> Element {
  let mut query = use_signal(String::new);
  let mut open = use_signal(|| false);
  let filter = query.read().trim().to_ascii_lowercase();
  let matches = FRAMEWORKS
    .into_iter()
    .filter(|(_, name)| name.to_ascii_lowercase().contains(&filter))
    .collect::<Vec<_>>();
  let count = matches.len();

  rsx! {
    Combobox {
      id: "combobox-search-input",
      open: open(),
      on_open_change: move |next| open.set(next),
      on_value_change: move |next: String| {
        if let Some((_, label)) = FRAMEWORKS.iter().find(|(id, _)| *id == next) {
          query.set(label.to_string());
        }
      },
      div { class: "grid w-full max-w-xs grid-cols-1 gap-2 p-1",
        Label { r#for: "combobox-search-input", if zh { "框架" } else { "Framework" } }
        div { class: "relative", onclick: move |_| open.set(true),
          svg { class: "pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground",
            view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
            stroke_linecap: "round", "aria-hidden": "true",
            circle { cx: "10", cy: "10", r: "7" }
            path { d: "m15 15 6 6" }
          }
          ComboboxInput {
            class: "border border-input bg-background ps-8 pe-2 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]",
            value: query(),
            placeholder: if zh { "搜索…" } else { "Search…" },
            oninput: move |event: FormEvent| query.set(event.value()),
          }
        }
      }
      ComboboxStatus {
        if !open() { "" }
        else if count == 0 {
          if zh { "没有匹配的框架" } else { "No results" }
        } else if zh { "{count} 个结果" }
        else if count == 1 { "1 result" }
        else { "{count} results" }
      }
      ComboboxContent {
        if count == 0 {
          ComboboxEmpty { class: "py-2", if zh { "没有匹配项" } else { "No matches" } }
        }
        ComboboxList {
          for (id, label) in matches {
            ComboboxItem { key: "{id}", value: id, class: "cursor-pointer", "{label}" }
          }
        }
      }
    }
  }
}
