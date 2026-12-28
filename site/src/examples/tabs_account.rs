use dioxus::prelude::*;
use dioxus_shadcn::{Input, Label, Tabs, TabsContent, TabsList, TabsTrigger};

#[component]
pub fn TabsAccountDemo(#[props(default)] zh: bool) -> Element {
  let mut name = use_signal(|| "Ada Lovelace".to_string());
  let mut password = use_signal(String::new);

  rsx! {
    Tabs { class: "max-w-sm", default_value: "account",
      TabsList { class: "max-w-full h-auto flex-wrap", "aria-label": if zh { "设置" } else { "Settings" },
        TabsTrigger { value: "account", if zh { "账户" } else { "Account" } }
        TabsTrigger { value: "password", if zh { "密码" } else { "Password" } }
        TabsTrigger { value: "billing", disabled: true, if zh { "账单" } else { "Billing" } }
      }
      TabsContent { value: "account",
        div { class: "grid gap-2",
          Label { r#for: "tabs-account-name", if zh { "姓名" } else { "Name" } }
          Input {
            id: "tabs-account-name",
            value: name(),
            on_value_change: move |value| name.set(value),
          }
        }
      }
      TabsContent { value: "password",
        div { class: "grid gap-2",
          Label { r#for: "tabs-account-password", if zh { "新密码" } else { "New password" } }
          Input {
            id: "tabs-account-password",
            r#type: "password",
            autocomplete: "new-password",
            value: password(),
            on_value_change: move |value| password.set(value),
          }
        }
      }
      TabsContent { value: "billing",
        if zh { "此账户暂未开通账单功能。" } else { "Billing is unavailable for this account." }
      }
    }
  }
}
