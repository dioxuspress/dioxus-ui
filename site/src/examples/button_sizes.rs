use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonSizesDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| ButtonSize::Md);
  let mut items = use_signal(|| 0_u32);
  let sizes = [
    (ButtonSize::Xs, "Extra small", "特小号"),
    (ButtonSize::Sm, "Small", "小号"),
    (ButtonSize::Md, "Medium", "中号"),
    (ButtonSize::Lg, "Large", "大号"),
  ];
  let icons = [
    (ButtonSize::IconSm, "Compact add", "添加项目（小号）"),
    (ButtonSize::Icon, "Add item", "添加项目"),
    (ButtonSize::IconLg, "Large add", "添加项目（大号）"),
  ];

  rsx! {
    div { class: "flex flex-wrap items-center gap-2",
      for (size, en, cn) in sizes {
        Button {
          key: "{en}",
          size,
          onclick: move |_| selected.set(size),
          if zh { "{cn}" } else { "{en}" }
        }
      }
      for (size, en, cn) in icons {
        Button {
          key: "{en}",
          size,
          variant: if size == ButtonSize::IconLg { ButtonVariant::Soft } else { ButtonVariant::Outline },
          "aria-label": if zh { cn } else { en },
          onclick: move |_| {
            selected.set(size);
            items += 1;
          },
          "+"
        }
      }
      Button { disabled: true, if zh { "已禁用" } else { "Disabled" } }
    }
    p { role: "status", class: "mt-3 flex flex-wrap items-baseline gap-2 text-sm text-muted-foreground",
      if zh { "已添加 {items} 项" } else if items() == 1 { "1 item added" } else { "{items} items added" }
      code { class: "wrap-anywhere text-foreground", "ButtonSize::{selected():?}" }
    }
  }
}
