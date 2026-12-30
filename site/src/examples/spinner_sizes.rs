use dioxus::prelude::*;
use dioxus_shadcn::{Spinner, SpinnerSize};

#[component]
pub fn SpinnerSizesDemo(#[props(default)] zh: bool) -> Element {
  // The published 0.11.0 indicators need both motion rules on their container.
  rsx! {
    ul {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid max-w-sm grid-cols-3 gap-2 text-sm wrap-anywhere motion-reduce:**:animate-none in-[[data-dxui-motion=off]]:**:animate-none",
      for (size, en, cn) in [
        (SpinnerSize::Sm, "Loading", "加载中"),
        (SpinnerSize::Md, "Saving", "保存中"),
        (SpinnerSize::Lg, "Uploading", "上传中"),
      ] {
        li { key: "{en}", class: "col-span-3 grid justify-items-center gap-1 @min-[16rem]:col-span-1",
          span { class: "grid size-10 place-items-center",
            Spinner { size, label: if zh { cn } else { en } }
          }
          span { aria_hidden: "true", if zh { "{cn}" } else { "{en}" } }
          code { class: "text-xs text-muted-foreground", "{size:?}" }
        }
      }
    }
  }
}
