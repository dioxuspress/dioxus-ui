use dioxus::prelude::*;
use dioxus_shadcn::{
  Megamenu, MegamenuColumn, MegamenuContent, MegamenuHeading, MegamenuLink, MegamenuTrigger,
};

#[component]
pub fn MegamenuColumnsDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev/components";
  let groups = [
    (
      "Navigation",
      "导航",
      &[
        ("navbar", "Navbar", "导航栏"),
        ("megamenu", "Megamenu", "超级菜单"),
        ("link", "Link", "链接"),
      ][..],
    ),
    (
      "Layout",
      "布局",
      &[("hero", "Hero", "巨幕横幅"), ("footer", "Footer", "页脚"), ("join", "Join", "组合拼接")],
    ),
    ("Forms", "表单", &[("filter", "Filter", "筛选栏"), ("validator", "Validator", "表单校验")]),
  ];

  rsx! {
    nav { lang, class: "mx-auto w-full max-w-[36rem] wrap-anywhere",
      "aria-label": if zh { "组件分类" } else { "Component categories" },
      Megamenu { class: "w-full",
        MegamenuTrigger {
          class: "h-auto min-h-11 max-w-full gap-[8px] px-[8px] py-2 text-start aria-expanded:bg-muted after:size-1.5 after:shrink-0 after:rotate-45 after:border-r after:border-b aria-expanded:after:rotate-225",
          if zh { "浏览组件" } else { "Explore components" }
        }
        // Keep the links in flow and override the fixed columns in 0.11.0.
        MegamenuContent {
          class: "relative top-auto max-h-[60dvh] w-full max-w-full gap-4 overflow-y-auto p-[12px] md:grid-cols-[repeat(auto-fit,minmax(min(100%,9rem),1fr))]",
          for (heading, title, links) in groups {
            MegamenuColumn { key: "{heading}", class: "min-w-0",
              MegamenuHeading { class: "px-2", if zh { "{title}" } else { "{heading}" } }
              for &(slug, en, cn) in links {
                MegamenuLink {
                  key: "{slug}",
                  href: "{site}/{slug}?lang={lang}",
                  class: "flex min-h-11 items-center hover:underline hover:underline-offset-4",
                  if zh { "{cn}" } else { "{en}" }
                }
              }
            }
          }
        }
      }
    }
  }
}
