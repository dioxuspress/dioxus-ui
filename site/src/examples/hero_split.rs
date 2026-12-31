use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeVariant, ButtonSize, ButtonVariant, Hero, HeroContent, button_class, use_density,
};

#[component]
pub fn HeroSplitDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let density = use_density();
  let action = "h-auto max-w-full scroll-mt-20 px-[min(5%,1rem)] py-2.5 text-center";

  rsx! {
    Hero { lang, class: "@container grid-cols-1 border border-border bg-card wrap-anywhere",
      HeroContent { class: "grid w-full min-w-0 grid-cols-1 p-[min(5%,2rem)] @[36em]:grid-cols-2",
        div { class: "mx-auto w-full max-w-md space-y-4 text-start",
          Badge { variant: BadgeVariant::Secondary, "Dioxus 0.7" }
          h2 { class: "text-xl font-bold tracking-tight text-balance @[24em]:text-3xl",
            if zh { "按需添加 Rust 组件" } else { "Add just the UI you need" }
          }
          p { class: "text-sm text-pretty text-muted-foreground",
            if zh { "用 Cargo 启用所需组件，或将源码复制到项目中，自定义每个细节。" }
            else { "Enable a Cargo feature or copy the source into your app to make it your own." }
          }
          div { class: "flex flex-wrap gap-3",
            a {
              href: "{site}/docs/getting-started?lang={lang}",
              class: button_class(ButtonVariant::Primary, ButtonSize::Md, density, action),
              if zh { "开始构建" } else { "Start building" }
            }
            a {
              href: "{site}/docs/theming?lang={lang}",
              class: button_class(ButtonVariant::Outline, ButtonSize::Md, density, action),
              if zh { "主题指南" } else { "Theme guide" }
            }
          }
        }
        div {
          class: "@container mx-auto w-full max-w-xs rounded-lg border border-border bg-background p-[min(5%,1rem)] text-start shadow-sm",
          "aria-hidden": "true",
          div { class: "flex flex-wrap items-center gap-1.5 border-b border-border pb-3",
            span { class: "size-2.5 rounded-full bg-destructive" }
            span { class: "size-2.5 rounded-full bg-warning" }
            span { class: "size-2.5 rounded-full bg-success" }
            code { class: "text-xs text-muted-foreground", "dxui add hero" }
          }
          div { class: "mt-3 space-y-2",
            div { class: "h-3 w-3/4 rounded bg-muted" }
            div { class: "h-3 w-full rounded bg-muted" }
            div { class: "h-3 w-5/6 rounded bg-muted" }
          }
          div { class: "mt-4 grid grid-cols-1 gap-2 @[14em]:grid-cols-2",
            div { class: "rounded-md border border-border bg-muted/50 p-2",
              p { class: "text-xs text-muted-foreground", if zh { "浏览量" } else { "Views" } }
              p { class: "text-lg font-bold tabular-nums", "780" }
            }
            div { class: "rounded-md border border-border bg-muted/50 p-2",
              p { class: "text-xs text-muted-foreground", if zh { "收藏" } else { "Saves" } }
              p { class: "text-lg font-bold tabular-nums", "64" }
            }
          }
        }
      }
    }
  }
}
