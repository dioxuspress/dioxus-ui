use dioxus::prelude::*;
use dioxus_shadcn::{Alert, AlertDescription, AlertStyle, AlertTitle, AlertVariant};

#[component]
pub fn AlertVariantsDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid max-w-lg gap-4 text-balance wrap-anywhere @max-[14rem]:[&>[role=alert]]:px-2",
      Alert {
        AlertTitle { class: "leading-tight", if zh { "提示" } else { "Heads up!" } }
        AlertDescription {
          if zh { "用命令行工具为应用添加组件。" } else { "Use the CLI to add components to your app." }
        }
      }
      Alert { variant: AlertVariant::Destructive,
        AlertTitle { class: "leading-tight", if zh { "登录已过期" } else { "Session expired" } }
        AlertDescription { variant: AlertVariant::Destructive,
          if zh { "请重新登录后继续。" } else { "Sign in again to continue." }
        }
      }
      Alert { variant: AlertVariant::Info, style: AlertStyle::Dash,
        AlertTitle { class: "leading-tight", if zh { "迁移预览" } else { "Migration preview" } }
        AlertDescription {
          if zh { "迁移数据前，请先核对变更。" } else { "Review the changes before migrating your data." }
        }
      }
      Alert { variant: AlertVariant::Success, style: AlertStyle::Solid,
        AlertTitle { class: "leading-tight", if zh { "版本已发布" } else { "Release published" } }
        AlertDescription {
          if zh { "所有区域均已部署 0.7.0 版。" } else { "Version 0.7.0 is live in all regions." }
        }
      }
    }
  }
}
