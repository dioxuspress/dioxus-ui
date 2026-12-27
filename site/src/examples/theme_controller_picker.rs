use dioxus::prelude::*;
use dioxus_shadcn::{Theme, ThemeController, ToggleGroup, ToggleGroupItem};

#[component]
pub fn ThemeControllerPickerDemo(#[props(default)] zh: bool) -> Element {
  // The site provides a signal and controller. A standalone app needs its own.
  let shared = try_use_context::<Signal<Theme>>();
  let local = use_signal(|| Theme::System);
  let mut theme = shared.unwrap_or(local);
  let options = [
    ("system", if zh { "跟随系统" } else { "System" }),
    ("light", if zh { "浅色" } else { "Light" }),
    ("dark", if zh { "深色" } else { "Dark" }),
  ];
  let current = theme();
  let name = current.as_str();
  let label = options.iter().find(|(value, _)| *value == name).map_or(name, |(_, label)| label);

  rsx! {
    if shared.is_none() {
      ThemeController { theme: current.clone(), on_theme_change: move |stored| theme.set(stored) }
    }
    ToggleGroup {
      class: "max-w-full flex-wrap",
      "aria-label": if zh { "主题" } else { "Theme" },
      value: name.to_string(),
      on_value_change: move |value: String| {
        if !value.is_empty() {
          theme.set(Theme::parse(&value));
        }
      },
      for (value, text) in options {
        ToggleGroupItem { key: "{value}", value, "{text}" }
      }
    }
    p { role: "status", class: "mt-3 text-sm wrap-anywhere text-muted-foreground",
      if zh { "当前主题为{label}" } else { "Current theme is {label}" }
    }
  }
}
