use dioxus::prelude::*;
use dioxus_shadcn::{
  NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
  NavigationMenuList, NavigationMenuOrientation, NavigationMenuTrigger,
};

#[component]
pub fn NavigationMenuMegaDemo(#[props(default)] zh: bool) -> Element {
  let mut area = use_signal(|| "work".to_string());
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev/blocks";
  let areas = [
    (
      "work",
      "Work",
      "办公",
      [
        ("inbox", "Inbox", "收件箱", "Triage messages", "整理消息"),
        ("files", "Files", "文件", "Browse shared files", "浏览共享文件"),
        ("schedule", "Schedule", "日程", "Plan the week", "安排一周行程"),
      ],
    ),
    (
      "sales",
      "Sales",
      "销售",
      [
        ("landing", "Landing page", "落地页", "Introduce a product", "介绍产品"),
        ("pricing", "Pricing", "定价", "Compare plans", "比较套餐"),
        ("checkout", "Checkout", "结账", "Review an order", "核对订单"),
      ],
    ),
    (
      "account",
      "Account",
      "账户",
      [
        ("login", "Sign in", "登录", "Access your account", "进入账户"),
        ("signup", "Sign up", "注册", "Create an account", "创建账户"),
        ("settings", "Settings", "设置", "Edit preferences", "修改偏好"),
      ],
    ),
  ];

  rsx! {
    div { lang, class: "@container wrap-anywhere",
      div { class: "@md:has-[li>div[data-state=open]]:min-h-72",
        NavigationMenu {
          class: "max-w-full",
          "aria-label": if zh { "页面区块" } else { "Page blocks" },
          default_value: "blocks",
          on_value_change: move |value: String| {
            if !value.is_empty() {
              area.set("work".to_string());
            }
          },
          // The list also needs to shrink in published 0.11.0.
          NavigationMenuList { class: "min-w-0 flex-wrap",
            NavigationMenuItem { value: "blocks", class: "max-w-full",
              NavigationMenuTrigger {
                class: "h-auto py-2.5 gap-2 px-2 after:size-1.5 after:rotate-45 after:border-r after:border-b aria-expanded:after:rotate-225",
                if zh { "区块" } else { "Blocks" }
              }
              NavigationMenuContent { class: "max-w-full p-[min(4cqi,1rem)]",
                NavigationMenu {
                  orientation: NavigationMenuOrientation::Vertical,
                  class: "max-w-full flex-wrap",
                  "aria-label": if zh { "区块分类" } else { "Block categories" },
                  value: area(),
                  // Keep one category visible until another is selected.
                  on_value_change: move |value: String| {
                    if !value.is_empty() {
                      area.set(value);
                    }
                  },
                  NavigationMenuList { class: "w-28 max-w-full",
                    for (value, en, cn, _) in areas {
                      NavigationMenuItem { key: "{value}", value,
                        NavigationMenuTrigger { class: "h-auto py-2.5 px-2", if zh { "{cn}" } else { "{en}" } }
                      }
                    }
                  }
                  for (value, _, _, links) in areas {
                    NavigationMenuContent { key: "{value}", value, class: "min-w-0 max-w-full",
                      div { class: "grid w-64 max-w-full grid-cols-1 gap-1",
                        for (slug, en, cn, hint, detail) in links {
                          NavigationMenuLink { key: "{slug}", href: "{site}/{slug}?lang={lang}", class: "p-2 leading-snug",
                            p { class: "font-medium", if zh { "{cn}" } else { "{en}" } }
                            p { class: "text-xs text-muted-foreground", if zh { "{detail}" } else { "{hint}" } }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
            NavigationMenuItem {
              NavigationMenuLink { href: "{site}?lang={lang}", if zh { "全部区块" } else { "All blocks" } }
            }
          }
        }
      }
    }
  }
}
