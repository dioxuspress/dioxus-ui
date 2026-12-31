use dioxus::prelude::*;
use dioxus_shadcn::{ToggleGroup, ToggleGroupItem, ToggleGroupType};

#[component]
pub fn ToggleGroupFormattingDemo(#[props(default)] zh: bool) -> Element {
  let initial = || vec!["bold".to_string(), "italic".to_string()];
  let mut formats = use_signal(initial);
  let choices = [
    ("bold", if zh { "加粗" } else { "Bold" }),
    ("italic", if zh { "斜体" } else { "Italic" }),
    ("underline", if zh { "下划线" } else { "Underline" }),
    ("code", if zh { "代码" } else { "Code" }),
  ];
  let active = |value: &str| formats.read().iter().any(|item| item == value);
  let summary = choices
    .into_iter()
    .filter_map(|(value, label)| active(value).then_some(label))
    .collect::<Vec<_>>()
    .join(if zh { "、" } else { ", " });

  rsx! {
    ToggleGroup {
      class: "max-w-full flex-wrap",
      selection_type: ToggleGroupType::Multiple,
      "aria-label": if zh { "文本格式" } else { "Text formatting" },
      default_values: initial(),
      on_values_change: move |next| formats.set(next),
      for (value, label) in choices {
        ToggleGroupItem { key: "{value}", value, class: "px-2.5", "{label}" }
      }
    }
    p {
      role: "status",
      class: "mt-3 border-t border-border pt-3 text-sm wrap-anywhere",
      class: if active("bold") { "font-bold" },
      class: if active("italic") { "italic" },
      class: if active("underline") { "underline" },
      class: if active("code") { "font-mono" },
      if summary.is_empty() {
        if zh { "无格式" } else { "Plain text" }
      } else {
        "{summary}"
      }
    }
  }
}
