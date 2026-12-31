use dioxus::prelude::*;
use dioxus_shadcn::{Status, StatusSize, StatusVariant};

#[component]
pub fn StatusSizesDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "grid max-w-sm grid-cols-1 gap-4 text-sm wrap-anywhere",
      div { class: "flex flex-wrap items-center gap-x-6 gap-y-2",
        for (size, en, cn) in [
          (StatusSize::Sm, "Small", "小号"),
          (StatusSize::Md, "Medium", "中号"),
          (StatusSize::Lg, "Large", "大号"),
        ] {
          div { key: "{en}", class: "flex items-center gap-2",
            Status { variant: StatusVariant::Primary, size }
            if zh { "{cn}" } else { "{en}" }
          }
        }
      }
      ul { class: "grid grid-cols-1 gap-2 border-t border-border pt-4",
        for (variant, en, cn, class) in [
          (StatusVariant::Success, "API healthy", "API 正常", "animate-pulse motion-reduce:animate-none in-[[data-dxui-motion=off]]:animate-none"),
          (StatusVariant::Warning, "Queue backlog", "任务积压", ""),
          (StatusVariant::Info, "Syncing replica", "副本同步中", ""),
        ] {
          li { key: "{en}", class: "flex items-center gap-2",
            Status { variant, label: if zh { cn } else { en }, class }
            // The dot already exposes the same name.
            span { aria_hidden: "true", if zh { "{cn}" } else { "{en}" } }
          }
        }
      }
    }
  }
}
