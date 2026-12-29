use dioxus::prelude::*;
use dioxus_shadcn::{Tabs, TabsContent, TabsList, TabsOrientation, TabsTrigger};

#[component]
pub fn TabsVerticalDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    Tabs {
      orientation: TabsOrientation::Vertical,
      default_value: "general",
      class: "max-w-lg flex-col sm:flex-row",
      TabsList { class: "w-full sm:w-40", "aria-label": if zh { "工作区设置" } else { "Workspace sections" },
        TabsTrigger { value: "general", class: "justify-start", if zh { "常规" } else { "General" } }
        TabsTrigger { value: "security", class: "justify-start", if zh { "安全" } else { "Security" } }
        TabsTrigger { value: "tokens", class: "justify-start", if zh { "API 令牌" } else { "API tokens" } }
      }
      TabsContent { value: "general", class: "flex-1 rounded-md border border-border p-4",
        p { class: "text-sm font-medium", if zh { "常规设置" } else { "General settings" } }
        p { class: "mt-1 text-sm text-muted-foreground",
          if zh { "设置工作区名称、默认语言和时区。" } else { "Configure workspace display name, locale defaults, and timezone." }
        }
      }
      TabsContent { value: "security", class: "flex-1 rounded-md border border-border p-4",
        p { class: "text-sm font-medium", if zh { "安全设置" } else { "Security controls" } }
        p { class: "mt-1 text-sm text-muted-foreground",
          if zh { "要求新成员使用硬件通行密钥和单点登录。" } else { "Require hardware passkeys and enforce single sign-on for new members." }
        }
      }
      TabsContent { value: "tokens", class: "flex-1 rounded-md border border-border p-4",
        p { class: "text-sm font-medium", if zh { "API 令牌" } else { "API tokens" } }
        p { class: "mt-1 text-sm text-muted-foreground",
          if zh { "为持续集成发布和自动部署创建限定权限的令牌。" } else { "Create scoped tokens for CI publishing and automated deploys." }
        }
      }
    }
  }
}
