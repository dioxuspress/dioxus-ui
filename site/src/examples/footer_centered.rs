use dioxus::prelude::*;
use dioxus_shadcn::{Footer, FooterLayout};

#[component]
pub fn FooterCenteredDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let links = [
    ("docs/getting-started", "Install", "安装"),
    ("components/button", "Button", "按钮"),
    ("blocks", "Blocks", "区块"),
    ("docs/theming", "Themes", "主题"),
  ];

  rsx! {
    Footer {
      lang,
      layout: FooterLayout::Centered,
      class: "gap-3 rounded-lg border px-[min(6%,2rem)] py-6 wrap-anywhere",
      nav {
        class: "flex flex-wrap justify-center gap-x-4 font-medium",
        "aria-label": if zh { "开发资源" } else { "Developer resources" },
        for (path, en, cn) in links {
          a {
            key: "{path}",
            href: "{site}/{path}?lang={lang}",
            class: "flex min-h-[44px] min-w-[44px] items-center justify-center underline-offset-4 hover:underline",
            if zh { "{cn}" } else { "{en}" }
          }
        }
      }
      p { class: "text-xs text-muted-foreground",
        if zh { "使用 Dioxus 0.7 和 Tailwind CSS v4 构建。" } else { "Built with Dioxus 0.7 and Tailwind CSS v4." }
      }
    }
  }
}
