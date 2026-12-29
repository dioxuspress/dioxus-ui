use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Navbar, NavbarCenter, NavbarEnd, NavbarStart,
};

#[component]
pub fn NavbarSurfaceDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let mut open = use_signal(|| false);
  let mut following = use_signal(|| false);
  let bar = "flex-wrap gap-2 rounded-lg border px-[min(6%,1rem)] py-2 wrap-break-word";
  let link = "flex min-h-[44px] min-w-[44px] items-center justify-center text-sm underline-offset-4 hover:underline";
  let action = "h-auto max-w-full px-2 py-1.5";

  rsx! {
    div { lang, class: "@container grid w-full grid-cols-1 gap-4",
      div {
        Navbar { class: "{bar} border-transparent bg-primary text-primary-foreground",
          NavbarStart { class: "max-w-full @max-sm:min-w-full @max-sm:justify-center",
            span { class: "max-w-full text-sm font-semibold", if zh { "设计" } else { "Design" } }
          }
          NavbarCenter { class: "max-w-full flex-wrap @max-sm:w-full",
            a { href: "{site}/components/button?lang={lang}", class: link,
              if zh { "按钮" } else { "Button" }
            }
            a { href: "{site}/components/card?lang={lang}", class: link,
              if zh { "卡片" } else { "Card" }
            }
          }
          NavbarEnd { class: "max-w-full @max-sm:min-w-full @max-sm:justify-center",
            Button {
              r#type: "button",
              variant: ButtonVariant::Secondary,
              size: ButtonSize::Sm,
              class: action,
              "aria-expanded": open().to_string(),
              onclick: move |_| open.toggle(),
              if open() {
                if zh { "收起" } else { "Less" }
              } else if zh { "更多" } else { "More" }
            }
          }
        }
        if open() {
          nav { class: "flex flex-wrap justify-center gap-x-4 wrap-anywhere",
            "aria-label": if zh { "更多组件" } else { "More components" },
            a { href: "{site}/components/dialog?lang={lang}", class: link,
              if zh { "对话框" } else { "Dialog" }
            }
            a { href: "{site}/components/tabs?lang={lang}", class: link,
              if zh { "标签页" } else { "Tabs" }
            }
          }
        }
      }
      Navbar { class: "{bar} bg-muted/50",
        NavbarStart { class: "max-w-full @max-sm:min-w-full @max-sm:justify-center",
          span { class: "max-w-full text-sm font-semibold", role: "status",
            if following() {
              if zh { "已关注更新" } else { "Following updates" }
            } else if zh { "更新" } else { "Updates" }
          }
        }
        NavbarEnd { class: "max-w-full flex-wrap @max-sm:min-w-full @max-sm:justify-center",
          a { href: "{site}/docs/getting-started?lang={lang}", class: link,
            if zh { "指南" } else { "Guide" }
          }
          Button {
            r#type: "button", size: ButtonSize::Sm, class: action,
            onclick: move |_| following.toggle(),
            if following() {
              if zh { "取消关注" } else { "Unfollow" }
            } else if zh { "关注" } else { "Follow" }
          }
        }
      }
    }
  }
}
