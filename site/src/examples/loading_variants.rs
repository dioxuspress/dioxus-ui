use dioxus::prelude::*;
use dioxus_shadcn::{Loading, LoadingSize, LoadingVariant};

#[component]
pub fn LoadingVariantsDemo(#[props(default)] zh: bool) -> Element {
  // The published 0.11.0 indicators need both motion rules on their container.
  rsx! {
    ul {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid max-w-sm grid-cols-3 gap-2 text-sm wrap-anywhere motion-reduce:**:animate-none in-[[data-dxui-motion=off]]:**:animate-none",
      for (variant, size, en, cn) in [
        (LoadingVariant::Spinner, LoadingSize::Md, "Spinner", "旋转"),
        (LoadingVariant::Dots, LoadingSize::Lg, "Dots", "圆点"),
        (LoadingVariant::Ring, LoadingSize::Md, "Ring", "圆环"),
        (LoadingVariant::Ball, LoadingSize::Md, "Ball", "弹球"),
        (LoadingVariant::Bars, LoadingSize::Lg, "Bars", "竖条"),
        (LoadingVariant::Infinity, LoadingSize::Xl, "Infinity", "无限"),
      ] {
        li { key: "{en}", class: "col-span-3 flex items-center gap-2 @min-[16rem]:col-span-1 @min-[16rem]:flex-col",
          span { class: "grid size-10 shrink-0 place-items-center text-primary",
            Loading { variant, size, label: if zh { "正在加载，{cn}" } else { "Loading, {en}" } }
          }
          span { aria_hidden: "true", if zh { "{cn}" } else { "{en}" } }
        }
      }
    }
  }
}
