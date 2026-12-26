//! Local side-by-side review for RFC 0089.
use dioxus::prelude::*;
#[path = "visual/settings.rs"]
mod settings;
use settings::NotificationSettings;

fn main() {
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  let mut palette = use_signal(|| "light".to_string());
  let mut zh = use_signal(|| false);
  let language = if zh() { "zh-CN" } else { "en" };
  rsx! {
    document::Stylesheet { href: dioxus_ui_preview_states::PREVIEW_CSS }
    style { {include_str!("../../../../site/assets/themes.css")} }
    main {
      class: "min-h-screen bg-background text-foreground",
      class: if palette() == "dark" { "dark" },
      "data-theme": palette(),
      div { class: "mx-auto max-w-6xl px-4 py-8 sm:px-10 sm:py-14",
        header { class: "mb-8 flex flex-wrap items-center justify-between gap-4 border-b border-border pb-5",
          h1 { class: "text-2xl font-semibold tracking-tight", "Notification settings" }
          div { class: "flex items-center gap-4 text-sm",
            select {
              id: "palette",
              class: "rounded-md border border-input bg-background px-3 py-2",
              "aria-label": "Palette",
              onchange: move |event| palette.set(event.value()),
              for name in ["light", "dark", "acid", "nord"] {
                option { value: name, "{name}" }
              }
            }
            button { id: "language", onclick: move |_| zh.toggle(), if zh() { "English" } else { "中文" } }
          }
        }
        div { class: "grid gap-8 lg:grid-cols-2",
          for (id, title) in [("plain", "Default"), ("raised", "Raised")] {
            section { class: "min-w-0",
              h2 { class: "mb-3 text-sm font-medium text-muted-foreground", "{title}" }
              div { id, lang: language, "data-dxui-surface": (id == "raised").then_some("raised"),
                NotificationSettings { zh: zh() }
              }
            }
          }
        }
      }
    }
  }
}
