use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, Footer, FooterLayout, FooterNav, FooterTitle, Input, Label,
};

#[component]
pub fn FooterNewsletterDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev";
  let mut email = use_signal(String::new);
  let mut submitted = use_signal(|| false);
  let link = "flex min-h-[44px] min-w-[44px] items-center underline-offset-4 hover:underline";

  rsx! {
    Footer {
      lang,
      layout: FooterLayout::Columns,
      class: "grid-cols-[repeat(auto-fit,minmax(min(100%,11rem),1fr))] gap-5 rounded-lg border px-[min(6%,2rem)] py-6 wrap-anywhere md:grid-flow-row",
      FooterNav { class: "gap-0",
        FooterTitle { if zh { "产品" } else { "Product" } }
        a { href: "{site}/components/card?lang={lang}", class: link,
          if zh { "卡片" } else { "Cards" }
        }
        a { href: "{site}/blocks?lang={lang}", class: link,
          if zh { "页面区块" } else { "Blocks" }
        }
        a { href: "{site}/docs/theming?lang={lang}", class: link,
          if zh { "主题" } else { "Themes" }
        }
      }
      FooterNav { class: "gap-0",
        FooterTitle { if zh { "资源" } else { "Resources" } }
        a { href: "{site}/docs/getting-started?lang={lang}", class: link,
          if zh { "安装" } else { "Install" }
        }
        a { href: "{site}/components/button?lang={lang}", class: link,
          if zh { "按钮 API" } else { "Button API" }
        }
      }
      form {
        class: "grid w-full min-w-0 grid-cols-1 gap-2",
        onsubmit: move |event| {
          event.prevent_default();
          submitted.set(true);
        },
        FooterTitle { if zh { "订阅演示" } else { "Newsletter demo" } }
        Label { r#for: "footer-newsletter-email", class: "leading-snug",
          if zh { "邮箱地址" } else { "Email address" }
        }
        Input {
          id: "footer-newsletter-email",
          r#type: "email",
          required: true,
          class: "min-w-0 px-2",
          value: email(),
          on_value_change: move |value| {
            email.set(value);
            submitted.set(false);
          },
        }
        Button { r#type: "submit", size: ButtonSize::Sm, class: "h-auto px-2 py-1.5",
          if zh { "试订阅" } else { "Try it" }
        }
        p { role: "status", class: "text-xs text-muted-foreground",
          if submitted() {
            if zh { "格式正确，未发送邮件。" } else { "Valid address. No email sent." }
          }
        }
      }
    }
  }
}
