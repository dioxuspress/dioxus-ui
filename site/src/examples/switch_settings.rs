use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeSize, BadgeStyle, BadgeVariant, Label, Switch};

#[component]
pub fn SwitchSettingsDemo(#[props(default)] zh: bool) -> Element {
  let mut enabled = use_signal(|| [true, true, false]);
  let active = enabled().into_iter().filter(|state| *state).count();

  let preferences = [
    (
      "releases",
      if zh {
        ("版本更新", "新版本发布时收到更新摘要。")
      } else {
        ("Release notes", "Receive a summary when a new crate version ships.")
      },
    ),
    (
      "mentions",
      if zh {
        ("提及和回复", "队友提及你或回复你时立即通知。")
      } else {
        ("Mentions and replies", "Notify immediately when teammates mention or reply to you.")
      },
    ),
    (
      "digest",
      if zh {
        ("每周摘要", "每周一早上收到工作区动态汇总。")
      } else {
        ("Weekly digest", "Monday morning roll-up of workspace activity.")
      },
    ),
  ];

  rsx! {
    div { class: "grid max-w-lg divide-y divide-border rounded-lg border border-border bg-card",
      for (index, (id, (title, description))) in preferences.into_iter().enumerate() {
        div { key: "{id}", class: "flex items-center justify-between gap-4 p-4",
          div { class: "grid gap-1",
            Label { r#for: "switch-settings-{id}", class: "font-medium", "{title}" }
            p { id: "switch-settings-{id}-description", class: "text-sm text-muted-foreground",
              "{description}"
            }
          }
          Switch {
            id: "switch-settings-{id}",
            "aria-describedby": "switch-settings-{id}-description",
            checked: enabled()[index],
            on_checked_change: move |checked| enabled.with_mut(|items| items[index] = checked),
          }
        }
      }
      div { class: "flex items-center justify-between gap-4 p-4",
        div { class: "grid gap-1",
          div { class: "flex flex-wrap items-center gap-2",
            Label { r#for: "switch-settings-security", class: "font-medium",
              if zh { "安全提醒" } else { "Security alerts" }
            }
            Badge {
              id: "switch-settings-required",
              variant: BadgeVariant::Secondary,
              style: BadgeStyle::Outline,
              size: BadgeSize::Xs,
              if zh { "必选" } else { "Required" }
            }
          }
          p { id: "switch-settings-security-description", class: "text-sm text-muted-foreground",
            if zh { "登录异常或令牌轮换时始终发送通知。" }
            else { "Always enabled for sign-in anomalies and token rotations." }
          }
        }
        Switch {
          id: "switch-settings-security",
          "aria-describedby": "switch-settings-required switch-settings-security-description",
          checked: true,
          disabled: true,
        }
      }
    }
    p { role: "status", class: "mt-3 text-sm text-muted-foreground",
      if zh {
        "已开启 {active} 项可选通知"
      } else if active == 1 {
        "1 optional channel active"
      } else {
        "{active} optional channels active"
      }
    }
  }
}
