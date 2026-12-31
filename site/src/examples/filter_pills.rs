use dioxus::prelude::*;
use dioxus_shadcn::{Filter, FilterOption};

#[component]
pub fn FilterPillsDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| "rust".to_string());
  let options = vec![
    FilterOption::new("rust", "Rust"),
    FilterOption::new("wasm", "WASM"),
    FilterOption::new("ssr", "SSR"),
    FilterOption::new("tailwind", "Tailwind"),
  ];
  let value = selected();
  let label = options.iter().find(|item| item.value == value).map(|item| item.label.clone());

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "mx-auto flex max-w-full flex-col items-center gap-3 text-center wrap-anywhere",
      Filter {
        label: Some(if zh { "按主题筛选" } else { "Filter by topic" }.to_string()),
        reset_aria_label: if zh { "清空筛选" } else { "Clear filter" },
        class: "justify-center [&_button]:min-h-[max(2rem,44px)] [&_button]:min-w-[max(2rem,44px)] forced-colors:[&_button[aria-checked=true]]:underline forced-colors:[&_button:focus-visible]:[outline:2px_solid_ButtonText]",
        options,
        value: Some(value),
        on_change: move |next| selected.set(next),
      }
      p { role: "status", class: "text-sm text-foreground",
        if let Some(topic) = label {
          if zh { "已选 {topic}" } else { "Selected {topic}" }
        } else {
          if zh { "全部主题" } else { "All topics" }
        }
      }
    }
  }
}
