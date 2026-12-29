use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Navbar, NavbarCenter, NavbarEnd, NavbarStart,
};

#[component]
pub fn NavbarSlotsDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let mut pinned = use_signal(|| false);
  let link = "flex min-h-[44px] min-w-[44px] items-center justify-center underline-offset-4 hover:underline";

  rsx! {
    div { lang, class: "@container w-full",
      Navbar { class: "flex-wrap gap-2 rounded-lg border px-[min(6%,1rem)] py-2 wrap-break-word",
        NavbarStart { class: "max-w-full @max-sm:min-w-full @max-sm:justify-center",
          span { class: "max-w-full text-sm font-semibold tracking-tight", "Dioxus UI" }
        }
        NavbarCenter { class: "max-w-full @max-sm:w-full",
          nav {
            class: "flex max-w-full flex-wrap justify-center gap-x-3 text-sm text-muted-foreground",
            "aria-label": if zh { "项目指南" } else { "Project guides" },
            a { href: "{site}/docs/getting-started?lang={lang}", class: link,
              if zh { "安装" } else { "Install" }
            }
            a { href: "{site}/docs/theming?lang={lang}", class: link,
              if zh { "主题" } else { "Themes" }
            }
            a { href: "{site}/blocks?lang={lang}", class: link,
              if zh { "区块" } else { "Blocks" }
            }
          }
        }
        NavbarEnd { class: "max-w-full @max-sm:min-w-full @max-sm:justify-center",
          Button {
            r#type: "button",
            variant: if pinned() { ButtonVariant::Secondary } else { ButtonVariant::Outline },
            size: ButtonSize::Sm,
            class: "h-auto max-w-full px-2 py-1.5",
            onclick: move |_| pinned.toggle(),
            if pinned() {
              if zh { "取消固定" } else { "Unpin" }
            } else if zh { "固定" } else { "Pin" }
          }
        }
      }
      p { role: "status", class: "text-center text-sm text-muted-foreground",
        if pinned() {
          if zh { "已在示例中固定导航栏。" } else { "Navbar pinned in this example." }
        }
      }
    }
  }
}
