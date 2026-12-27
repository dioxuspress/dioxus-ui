use dioxus::prelude::*;
use dioxus_shadcn::TextRotate;

#[component]
pub fn TextRotateHeadlineDemo() -> Element {
  let mut paused = use_signal(|| false);
  rsx! {
    div { class: "p-4",
      h2 { class: "text-2xl font-bold tracking-tight text-foreground",
        "Build "
        TextRotate {
          interval_ms: if paused() { 0 } else { 2500 },
          class: "text-primary px-1",
          items: vec![
            "faster".to_string(),
            "type-safe".to_string(),
            "accessible".to_string(),
            "full-stack".to_string(),
          ],
        }
        " Dioxus apps"
      }
      button {
        r#type: "button",
        class: "mt-2 min-h-11 px-2 text-sm underline",
        onclick: move |_| paused.toggle(),
        if paused() { "Resume rotation" } else { "Pause rotation" }
      }
    }
  }
}
