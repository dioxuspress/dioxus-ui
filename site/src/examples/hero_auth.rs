use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Hero, HeroContent, Input,
  Label,
};

#[component]
pub fn HeroAuthDemo(#[props(default)] zh: bool) -> Element {
  let mut email = use_signal(|| "a@b.test".to_string());
  let mut submitted = use_signal(|| false);

  rsx! {
    Hero {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid-cols-1 border border-border bg-muted/30 wrap-anywhere",
      HeroContent { class: "grid w-full min-w-0 grid-cols-1 p-[min(5%,2rem)] @[36em]:grid-cols-2",
        div { class: "mx-auto w-full max-w-sm space-y-3 text-start",
          h2 { class: "text-xl font-bold tracking-tight text-balance @[24em]:text-3xl",
            if zh { "欢迎回来" } else { "Welcome back" }
          }
          p { class: "text-sm text-muted-foreground",
            if zh { "继续编辑团队工作区里的主题和组件。" }
            else { "Pick up where you left off with your team's themes and components." }
          }
        }
        Card { class: "mx-auto w-full max-w-sm text-start",
          CardHeader { class: "px-[min(5%,1.5rem)] pt-4",
            CardTitle { class: "text-xl leading-snug text-balance", if zh { "登录演示" } else { "Sign-in demo" } }
            CardDescription {
              if zh { "请使用虚构的邮箱和密码。此表单仅在本地校验。" }
              else { "Use a made-up email and password. This form only checks them locally." }
            }
          }
          CardContent { class: "px-[min(5%,1.5rem)] pb-4",
            form {
              class: "grid grid-cols-1 gap-4",
              oninput: move |_| submitted.set(false),
              onsubmit: move |event| {
                event.prevent_default();
                submitted.set(true);
              },
              div { class: "grid grid-cols-1 gap-1.5",
                Label { r#for: "hero-auth-email", class: "leading-snug",
                  if zh { "邮箱" } else { "Email" }
                }
                Input {
                  id: "hero-auth-email",
                  r#type: "email",
                  required: true,
                  autocomplete: "off",
                  class: "min-w-0 scroll-mt-20 px-2",
                  value: email(),
                  on_value_change: move |value| email.set(value),
                }
              }
              div { class: "grid grid-cols-1 gap-1.5",
                Label { r#for: "hero-auth-password", class: "leading-snug",
                  if zh { "密码" } else { "Password" }
                }
                Input {
                  id: "hero-auth-password",
                  r#type: "password",
                  required: true,
                  autocomplete: "new-password",
                  class: "min-w-0 scroll-mt-20 px-2",
                  placeholder: "••••••••",
                }
              }
              Button { r#type: "submit", class: "h-auto w-full scroll-mt-20 px-2 py-2.5",
                if zh { "继续" } else { "Continue" }
              }
            }
            p { class: "text-xs text-muted-foreground not-empty:mt-4", role: "status",
              if submitted() {
                if zh { "演示校验通过，未发送数据。邮箱：{email}" }
                else { "Demo check passed for {email}. No data sent." }
              }
            }
          }
        }
      }
    }
  }
}
