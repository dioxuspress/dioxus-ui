use dioxus::prelude::*;
use dioxus_shadcn::{Toggle, ToggleSize, ToggleVariant, UiDensity, use_density};

#[component]
pub fn ToggleSizesDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| [true, false, true]);
  let touch = use_density() == UiDensity::Touch;
  let names = if zh { ["小号", "中号", "大号"] } else { ["Small", "Medium", "Large"] };
  let sizes = [ToggleSize::Sm, ToggleSize::Md, ToggleSize::Lg];
  let active = names
    .into_iter()
    .zip(selected())
    .filter_map(|(name, pressed)| pressed.then_some(name))
    .collect::<Vec<_>>()
    .join(if zh { "、" } else { ", " });

  rsx! {
    div { class: "flex flex-wrap items-center gap-3",
      for (index, size) in sizes.into_iter().enumerate() {
        Toggle {
          key: "{size:?}",
          size,
          class: if touch { "min-w-14" } else { "" },
          variant: if size == ToggleSize::Sm { ToggleVariant::Default } else { ToggleVariant::Outline },
          pressed: selected()[index],
          on_pressed_change: move |next| selected.write()[index] = next,
          "{names[index]}"
        }
      }
    }
    p { role: "status", class: "mt-3 text-sm text-muted-foreground",
      if active.is_empty() {
        if zh { "未选择尺寸" } else { "No sizes selected" }
      } else if zh {
        "已选择{active}"
      } else {
        "Selected {active}"
      }
    }
  }
}
