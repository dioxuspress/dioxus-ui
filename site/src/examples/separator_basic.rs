use dioxus::prelude::*;
use dioxus_shadcn::{Separator, SeparatorOrientation};

#[component]
pub fn SeparatorBasicDemo(#[props(default)] zh: bool) -> Element {
  // Keep the lines visible with the published 0.11.0 styles as well.
  let contrast = "forced-colors:[background-color:CanvasText]";
  rsx! {
    div { class: "w-full max-w-64 wrap-anywhere", lang: if zh { "zh" } else { "en" },
      p { class: "font-semibold", if zh { "Dioxus 工作坊" } else { "Dioxus workshop" } }
      p { class: "mt-1 text-sm text-balance text-muted-foreground",
        if zh { "用 Rust 做工具栏" } else { "Build a toolbar in Rust." }
      }
      Separator { class: "my-3 {contrast}" }
      div { class: "flex items-center justify-between text-xs font-medium tabular-nums",
        span { if zh { "周五" } else { "Fri" } }
        Separator { decorative: true, orientation: SeparatorOrientation::Vertical, class: "h-[1em] {contrast}" }
        span { "14:00" }
        Separator { decorative: true, orientation: SeparatorOrientation::Vertical, class: "h-[1em] {contrast}" }
        span { "UTC" }
      }
    }
  }
}
