use dioxus::prelude::*;
use dioxus_shadcn::{ColorPicker, ColorPickerSize, ColorSwatchOption};

#[component]
pub fn ColorPickerSwatchesDemo() -> Element {
  let mut color = use_signal(|| "#2563EB".to_string());
  let mut committed = use_signal(|| "#2563EB".to_string());
  let swatches = vec![
    ColorSwatchOption::new("Blue", "#2563EB"),
    ColorSwatchOption::new("Green", "#059669"),
    ColorSwatchOption::new("Purple", "#7C3AED"),
    ColorSwatchOption::new("Amber", "#D97706"),
    ColorSwatchOption::new("Red", "#DC2626"),
  ];

  rsx! {
    div { class: "grid max-w-sm gap-3 p-4",
      ColorPicker {
        "aria-label": "Accent hex color",
        size: ColorPickerSize::Sm,
        value: color(),
        swatches,
        on_value_change: move |next: String| color.set(next),
        on_value_commit: move |next: String| {
          color.set(next.clone());
          committed.set(next);
        },
      }
      p { class: "text-xs text-muted-foreground", "Committed: {committed()}" }
    }
  }
}
