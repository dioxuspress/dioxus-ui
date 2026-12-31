use dioxus::prelude::*;
use dioxus_shadcn::{Progress, ProgressSize, ProgressVariant};

#[component]
pub fn ProgressTonesDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div { class: "mx-auto grid max-w-md grid-cols-1 gap-4 wrap-anywhere", lang: if zh { "zh" } else { "en" },
      for (en, cn, variant, size, height, value) in [
        ("Default", "默认", ProgressVariant::Default, ProgressSize::Xs, "xs", 35_u8),
        ("Success", "成功", ProgressVariant::Success, ProgressSize::Sm, "sm", 72),
        ("Warning", "警告", ProgressVariant::Warning, ProgressSize::Md, "md", 86),
        ("Destructive", "危险", ProgressVariant::Destructive, ProgressSize::Lg, "lg", 96),
        ("Info", "信息", ProgressVariant::Info, ProgressSize::Sm, "sm", 58),
      ] {
        div { key: "{en}", class: "grid grid-cols-1 gap-1.5",
          div { class: "flex flex-wrap justify-between gap-1 text-sm",
            span {
              if zh { "{cn}" } else { "{en}" }
              span { class: "text-xs text-muted-foreground", " · {height}" }
            }
            span { class: "tabular-nums", "{value}%" }
          }
          Progress { variant, size, value: f32::from(value), "aria-label": if zh { cn } else { en } }
        }
      }
    }
  }
}
