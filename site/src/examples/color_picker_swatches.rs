use dioxus::prelude::*;
use dioxus_shadcn::{ColorPicker, ColorPickerSize, ColorSwatchOption};

#[component]
pub fn ColorPickerSwatchesDemo(#[props(default)] zh: bool) -> Element {
  let mut color = use_signal(|| "#2563EB".to_string());
  let mut committed = use_signal(|| "#2563EB".to_string());
  let swatches = vec![
    ColorSwatchOption::new(if zh { "蓝色" } else { "Blue" }, "#2563EB"),
    ColorSwatchOption::new(if zh { "绿色" } else { "Green" }, "#059669"),
    ColorSwatchOption::new(if zh { "紫色" } else { "Purple" }, "#7C3AED"),
    ColorSwatchOption::new(if zh { "琥珀色" } else { "Amber" }, "#D97706"),
    ColorSwatchOption::new(if zh { "红色" } else { "Red" }, "#DC2626"),
  ];
  let preview = if zh { "预览" } else { "Preview" };
  let applied = if zh { "已应用" } else { "Applied" };

  rsx! {
    div { class: "@container mx-auto grid w-full max-w-sm grid-cols-1 gap-3 [&_button]:grow",
      ColorPicker {
        lang: if zh { "zh" } else { "en" },
        "aria-label": if zh { "强调色十六进制值" } else { "Accent hex color" },
        picker_label: if zh { "选择强调色" } else { "Pick accent color" },
        size: ColorPickerSize::Sm,
        value: color(),
        swatches,
        on_value_change: move |next: String| color.set(next),
        on_value_commit: move |next: String| committed.set(next),
      }
      div { role: "status", class: "grid grid-cols-1 gap-3 @[15em]:grid-cols-2",
        for (label, value) in [(preview, color()), (applied, committed())] {
          div { class: "grid gap-1 text-xs",
            span {
              class: "mb-1 h-8 rounded-md border border-border forced-color-adjust-none forced-colors:border-[CanvasText]",
              style: "background-color: {value}",
              "aria-hidden": "true",
            }
            span { class: "text-muted-foreground", "{label}" }
            code { class: "font-medium", "{value}" }
          }
        }
      }
    }
  }
}
