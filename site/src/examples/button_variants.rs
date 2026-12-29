use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant};

#[component]
pub fn ButtonVariantsDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| ButtonVariant::Primary);
  let variants = [
    (ButtonVariant::Primary, "Primary", "主要"),
    (ButtonVariant::Secondary, "Secondary", "次要"),
    (ButtonVariant::Soft, "Soft", "柔和"),
    (ButtonVariant::Outline, "Outline", "描边"),
    (ButtonVariant::Dash, "Dash", "虚线"),
    (ButtonVariant::Ghost, "Ghost", "幽灵"),
    (ButtonVariant::Destructive, "Destructive", "危险"),
    (ButtonVariant::Link, "Link", "链接"),
  ];

  rsx! {
    div { class: "flex flex-wrap items-center gap-2",
      for (variant, en, cn) in variants {
        Button {
          key: "{en}",
          variant,
          class: "px-[min(4%,1rem)] wrap-anywhere",
          onclick: move |_| selected.set(variant),
          if zh { "{cn}" } else { "{en}" }
        }
      }
    }
    p { role: "status", class: "mt-3 flex flex-wrap items-baseline gap-2 text-sm text-muted-foreground",
      if zh { "所选样式" } else { "Selected style" }
      code { class: "wrap-anywhere text-foreground", "ButtonVariant::{selected():?}" }
    }
  }
}
