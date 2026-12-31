use dioxus::prelude::*;
use dioxus_shadcn::{ToggleGroup, ToggleGroupItem};

#[component]
pub fn ToggleGroupSingleDemo(#[props(default)] zh: bool) -> Element {
  let mut alignment = use_signal(|| "left".to_string());
  let (position, label) = match alignment.read().as_str() {
    "left" => ("text-left", if zh { "左对齐" } else { "Left aligned" }),
    "center" => ("text-center", if zh { "居中对齐" } else { "Centered" }),
    "right" => ("text-right", if zh { "右对齐" } else { "Right aligned" }),
    _ => ("text-start", if zh { "未设置对齐方式" } else { "No alignment" }),
  };

  rsx! {
    // The group owns the pressed item; the app only shows it.
    ToggleGroup {
      class: "max-w-full flex-wrap",
      "aria-label": if zh { "文本对齐" } else { "Text alignment" },
      default_value: "left",
      on_value_change: move |value| alignment.set(value),
      ToggleGroupItem { value: "left", if zh { "左对齐" } else { "Left" } }
      ToggleGroupItem { value: "center", if zh { "居中" } else { "Center" } }
      ToggleGroupItem { value: "right", if zh { "右对齐" } else { "Right" } }
      ToggleGroupItem { value: "justify", disabled: true, if zh { "两端对齐" } else { "Justify" } }
    }
    p { role: "status", class: "mt-3 border-t border-border pt-3 text-sm {position}", "{label}" }
  }
}
