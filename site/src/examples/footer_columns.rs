use dioxus::prelude::*;
use dioxus_shadcn::{Footer, FooterLayout, FooterNav, FooterTitle};

#[component]
pub fn FooterColumnsDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let groups = [
    ("Layout", "布局", &[
      ("components/navbar", "Navbar", "导航栏"),
      ("components/hero", "Hero", "首屏"),
      ("components/card", "Card", "卡片"),
    ][..]),
    ("Design", "设计", &[("docs/theming", "Themes", "主题"), ("blocks", "Blocks", "区块")]),
    ("Guides", "指南", &[("docs/getting-started", "Install", "安装"), ("components/link", "Link", "链接")]),
  ];

  rsx! {
    Footer {
      lang,
      layout: FooterLayout::Columns,
      class: "grid-cols-[repeat(auto-fit,minmax(min(100%,11rem),1fr))] gap-5 rounded-lg border px-[min(6%,2rem)] py-6 wrap-anywhere md:grid-flow-row",
      for (heading, title, links) in groups {
        FooterNav { key: "{heading}", class: "gap-0",
          FooterTitle { if zh { "{title}" } else { "{heading}" } }
          for &(path, en, cn) in links {
            a {
              key: "{path}",
              href: "{site}/{path}?lang={lang}",
              class: "flex min-h-[44px] min-w-[44px] items-center underline-offset-4 hover:underline",
              if zh { "{cn}" } else { "{en}" }
            }
          }
        }
      }
    }
  }
}
