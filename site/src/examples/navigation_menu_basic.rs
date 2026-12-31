use dioxus::prelude::*;
use dioxus_shadcn::{
  NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
  NavigationMenuList, NavigationMenuTrigger,
};

#[component]
pub fn NavigationMenuBasicDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let trigger = "h-auto py-2.5 max-w-full gap-2 px-2 after:size-1.5 after:shrink-0 after:rotate-45 after:border-r after:border-b aria-expanded:after:rotate-225";

  rsx! {
    NavigationMenu {
      lang,
      "aria-label": if zh { "产品导航" } else { "Product" },
      class: "max-w-full wrap-anywhere",
      NavigationMenuList { class: "flex-wrap",
        NavigationMenuItem { value: "docs", class: "max-w-full",
          NavigationMenuTrigger { class: trigger, if zh { "文档" } else { "Docs" } }
          NavigationMenuContent {
            NavigationMenuLink { href: "{site}/docs/getting-started?lang={lang}",
              if zh { "安装指南" } else { "Install" }
            }
            NavigationMenuLink { href: "{site}/docs/theming?lang={lang}",
              if zh { "主题" } else { "Themes" }
            }
            NavigationMenuLink { disabled: true, if zh { "草稿" } else { "Draft" } }
          }
        }
        NavigationMenuItem { value: "examples", class: "max-w-full",
          NavigationMenuTrigger { class: trigger, if zh { "示例" } else { "Examples" } }
          NavigationMenuContent {
            NavigationMenuLink { href: "{site}/components/button?lang={lang}",
              if zh { "按钮" } else { "Button" }
            }
            NavigationMenuLink { href: "{site}/components/dialog?lang={lang}",
              if zh { "对话框" } else { "Dialog" }
            }
          }
        }
        NavigationMenuItem {
          NavigationMenuLink { href: "{site}/?lang={lang}#catalog", class: "px-3",
            if zh { "目录" } else { "Catalog" }
          }
        }
      }
    }
  }
}
