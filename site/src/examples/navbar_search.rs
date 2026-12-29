use dioxus::prelude::*;
use dioxus_shadcn::{
  Avatar, AvatarFallback, Badge, BadgeVariant, Input, Navbar, NavbarEnd, NavbarStart,
};

#[component]
pub fn NavbarSearchDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let mut query = use_signal(String::new);
  let term = query.read().trim().to_lowercase();
  let pages = [("button", "Button", "按钮"), ("card", "Card", "卡片"), ("input", "Input", "输入框")];
  let matches = pages.iter().filter(|(slug, _, cn)| slug.contains(&term) || cn.contains(&term));

  rsx! {
    div { lang, class: "w-full rounded-lg border border-border",
      Navbar { class: "flex-wrap gap-3 rounded-lg border-0 px-[min(6%,1rem)] py-2 wrap-break-word",
        NavbarStart { class: "max-w-full flex-wrap gap-2",
          span { class: "max-w-full text-sm font-semibold tracking-tight",
            if zh { "组件库" } else { "Library" }
          }
          Badge { variant: BadgeVariant::Secondary, "Pro" }
        }
        NavbarEnd { class: "max-w-full flex-auto flex-wrap gap-2",
          Input {
            r#type: "search",
            class: "min-w-0 max-w-full grow basis-40 px-2",
            placeholder: if zh { "搜索" } else { "Search" },
            "aria-label": if zh { "搜索组件" } else { "Search components" },
            value: query(),
            on_value_change: move |value| query.set(value),
          }
          Avatar { class: "h-8 w-8",
            AvatarFallback { class: "text-xs", "AL" }
          }
        }
      }
      nav { class: "flex flex-wrap gap-x-4 border-t border-border px-[min(6%,1rem)] text-sm wrap-anywhere",
        "aria-label": if zh { "匹配的组件" } else { "Matching components" },
        for &(slug, en, cn) in matches.clone() {
          a {
            key: "{slug}",
            class: "flex min-h-[44px] min-w-[44px] items-center underline-offset-4 hover:underline",
            href: "{site}/components/{slug}?lang={lang}",
            if zh { "{cn}" } else { "{en}" }
          }
        }
        p { role: "status", class: "self-center text-muted-foreground",
          if matches.count() == 0 {
            if zh { "没有匹配项" } else { "No matches" }
          }
        }
      }
    }
  }
}
