use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Hero, HeroContent, HeroOverlay, button_class, use_density,
};

#[component]
pub fn HeroShowcaseDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let density = use_density();
  let action = "h-auto max-w-full scroll-mt-20 px-[min(5%,1rem)] py-2.5 text-center";

  rsx! {
    Hero { lang, class: "@container grid-cols-1 wrap-anywhere",
      HeroOverlay {}
      HeroContent { class: "w-full min-w-0 p-[min(5%,2rem)] md:text-center",
        div { class: "mx-auto w-full max-w-lg space-y-4",
          h2 { class: "text-xl font-bold tracking-tight text-balance @[24em]:text-3xl",
            if zh { "用 Rust 构建全栈界面" } else { "Build full-stack Rust UIs" }
          }
          p { class: "text-sm text-pretty text-muted-foreground",
            if zh { "组合 Dioxus 0.7 组件，用 Tailwind v4 统一服务端和浏览器的主题。" }
            else { "Use Dioxus 0.7 components and Tailwind v4 themes on the server and in the browser." }
          }
          div { class: "flex flex-wrap justify-center gap-3",
            a {
              href: "{site}/docs/getting-started?lang={lang}",
              class: button_class(ButtonVariant::Primary, ButtonSize::Md, density, action),
              if zh { "快速开始" } else { "Get started" }
            }
            a {
              href: "{site}/?lang={lang}#catalog",
              class: button_class(ButtonVariant::Outline, ButtonSize::Md, density, action),
              if zh { "浏览组件" } else { "Browse components" }
            }
          }
        }
      }
    }
  }
}
