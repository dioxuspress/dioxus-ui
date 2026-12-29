use dioxus::prelude::*;
use dioxus_shadcn::{Swap, SwapEffect, UiDensity, use_density};

const HEART: &str = "M12 21 3.8 13A5.6 5.6 0 0 1 12 5.4 5.6 5.6 0 0 1 20.2 13Z";

#[component]
fn Icon(path: &'static str, #[props(default)] filled: bool) -> Element {
  rsx! {
    svg {
      class: "size-5 shrink-0",
      "aria-hidden": "true",
      view_box: "0 0 24 24",
      fill: if filled { "currentColor" } else { "none" },
      stroke: "currentColor",
      stroke_width: "2",
      stroke_linecap: "round",
      stroke_linejoin: "round",
      path { d: path }
    }
  }
}

#[component]
pub fn SwapIconsDemo(#[props(default)] zh: bool) -> Element {
  let mut menu = use_signal(|| false);
  let mut liked = use_signal(|| false);
  let mut sound = use_signal(|| true);
  let label = if zh { "声音" } else { "Sound" };
  let (icon_size, height) = if use_density() == UiDensity::Touch {
    ("size-12", "min-h-12")
  } else {
    ("size-10", "min-h-10")
  };
  let surface =
    "border border-border hover:bg-accent aria-pressed:bg-accent focus-visible:outline-hidden";

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "flex flex-wrap items-center justify-center gap-1.5",
      Swap {
        class: "{surface} {icon_size}",
        "aria-label": if zh { "菜单" } else { "Menu" },
        effect: SwapEffect::Rotate,
        active: menu(),
        on_active_change: move |active| menu.set(active),
        on: rsx! { Icon { path: "M6 6l12 12M18 6L6 18" } },
        off: rsx! { Icon { path: "M4 7h16M4 12h16M4 17h16" } },
      }
      Swap {
        class: "{surface} {icon_size}",
        "aria-label": if zh { "喜欢" } else { "Like" },
        active: liked(),
        on_active_change: move |active| liked.set(active),
        on: rsx! { Icon { path: HEART, filled: true } },
        off: rsx! { Icon { path: HEART } },
      }
      Swap {
        class: "{surface} {height} max-w-full px-2 text-sm font-medium wrap-anywhere",
        "aria-label": label,
        effect: SwapEffect::Flip,
        active: sound(),
        on_active_change: move |active| sound.set(active),
        on: rsx! {
          span { class: "flex items-center gap-1.5",
            Icon { path: "M11 4 6 9H2v6h4l5 5ZM15 9q3 3 0 6m3-10q7 7 0 14" }
            "{label}"
          }
        },
        off: rsx! {
          span { class: "flex items-center gap-1.5",
            Icon { path: "M11 4 6 9H2v6h4l5 5ZM16 9l6 6m0-6-6 6" }
            "{label}"
          }
        },
      }
    }
  }
}
