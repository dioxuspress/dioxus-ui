use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeStyle, BadgeVariant, MockupWindow};

#[component]
pub fn MockupWindowDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    MockupWindow {
      lang: if zh { "zh" } else { "en" },
      class: "mx-auto max-w-lg wrap-anywhere",
      content_class: "p-[min(5%,1.5rem)]",
      div { class: "flex flex-wrap items-center justify-between gap-2 border-b border-border pb-4",
        div {
          p { class: "text-sm font-semibold", if zh { "港口漫步" } else { "Harbor walk" } }
          p { class: "text-xs text-muted-foreground", "localhost:8080" }
        }
        Badge { variant: BadgeVariant::Success, style: BadgeStyle::Soft,
          if zh { "已连接" } else { "Connected" }
        }
      }
      p { class: "mt-4 text-sm text-muted-foreground",
        if zh { "保存路线后，浏览器和手机上的预览会自动更新。" }
        else { "Save the route to refresh the browser and phone previews." }
      }
    }
  }
}
