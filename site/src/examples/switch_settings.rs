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
        ("版本更新", "新版发布后发送摘要。")
      } else {
        ("Release notes", "Get a summary of each new version.")
      },
    ),
    (
      "mentions",
      if zh {
        ("提及和回复", "有提及或回复时立即通知。")
      } else {
        ("Mentions and replies", "Get an alert for each mention or reply.")
      },
    ),
    (
      "digest",
      if zh {
        ("每周摘要", "每周一汇总上周动态。")
      } else {
        ("Weekly digest", "See workspace news every Monday.")
      },
    ),
  ];

  let row = "grid grid-cols-1 items-center justify-items-start gap-2 p-1.5 @[14em]:grid-cols-[1fr_auto] @[14em]:gap-y-1 @[14em]:p-3 @[22em]:gap-x-4 @[22em]:p-4";
  // Keep the keyboard outline and thumb visible with 0.11.0 too.
  let control = "@[14em]:row-span-2 focus-visible:outline-hidden forced-colors:[&>span]:[background-color:ButtonText]";

  rsx! {
    div { class: "@container mx-auto w-full max-w-lg wrap-anywhere", lang: if zh { "zh" } else { "en" },
      div { class: "divide-y divide-border rounded-lg border border-border bg-card",
        for (index, (id, (title, description))) in preferences.into_iter().enumerate() {
          div { key: "{id}", class: row,
            Label { r#for: "switch-settings-{id}", class: "leading-snug", "{title}" }
            Switch {
              id: "switch-settings-{id}",
              class: control,
              "aria-describedby": "switch-settings-{id}-description",
              checked: enabled()[index],
              on_checked_change: move |checked| enabled.with_mut(|items| items[index] = checked),
            }
            p { id: "switch-settings-{id}-description", class: "text-sm text-balance text-muted-foreground",
              "{description}"
            }
          }
        }
        div { class: row,
          div { class: "flex flex-wrap items-center gap-2",
            Label { r#for: "switch-settings-security", class: "leading-snug",
              if zh { "安全提醒" } else { "Security alerts" }
            }
            Badge {
              id: "switch-settings-required",
              variant: BadgeVariant::Secondary,
              style: BadgeStyle::Outline,
              size: BadgeSize::Sm,
              if zh { "必选" } else { "Required" }
            }
          }
          Switch {
            id: "switch-settings-security",
            class: control,
            "aria-describedby": "switch-settings-required switch-settings-security-description",
            checked: true,
            disabled: true,
          }
          p { id: "switch-settings-security-description", class: "text-sm text-balance text-muted-foreground",
            if zh { "登录异常或令牌轮换时通知。" }
            else { "Flag unusual sign-ins and token changes." }
          }
        }
      }
      p { role: "status", class: "mt-3 text-sm text-balance text-muted-foreground",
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
}
