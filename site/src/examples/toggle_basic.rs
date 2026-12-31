use dioxus::prelude::*;
use dioxus_shadcn::{Toggle, ToggleVariant};

#[component]
pub fn ToggleBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut bold = use_signal(|| false);
  let mut italic = use_signal(|| true);

  rsx! {
    div { class: "flex flex-wrap items-center gap-2",
      Toggle {
        pressed: bold(),
        on_pressed_change: move |pressed| bold.set(pressed),
        if zh { "加粗" } else { "Bold" }
      }
      Toggle {
        variant: ToggleVariant::Outline,
        pressed: italic(),
        on_pressed_change: move |pressed| italic.set(pressed),
        if zh { "斜体" } else { "Italic" }
      }
      Toggle { disabled: true, if zh { "下划线" } else { "Underline" } }
    }
    p {
      class: "mt-3 text-lg",
      class: if bold() { "font-bold" },
      class: if italic() { "italic" },
      if zh { "随手笔记" } else { "Field notes" }
    }
  }
}
