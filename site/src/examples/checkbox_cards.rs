use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeSize, BadgeStyle, BadgeVariant, Checkbox, Label};

#[component]
pub fn CheckboxCardsDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| [true, false, false]);
  let enabled_count = selected().into_iter().filter(|checked| *checked).count();

  let addons = [
    (
      "backups",
      12,
      if zh {
        ("自动备份", "每天生成加密快照，保留 30 天。")
      } else {
        ("Automated backups", "Daily encrypted snapshots with 30-day retention.")
      },
    ),
    (
      "audit",
      19,
      if zh {
        ("审计日志", "记录工作区内的每次操作，日志不可篡改。")
      } else {
        ("Audit logs", "Immutable event trail for every workspace action.")
      },
    ),
    (
      "sso",
      35,
      if zh {
        ("SAML 单点登录", "通过 Okta、Entra ID 或 Google Workspace 登录。")
      } else {
        ("SAML SSO", "Single sign-on with Okta, Entra ID, or Google Workspace.")
      },
    ),
  ];

  rsx! {
    div { class: "grid max-w-lg gap-3",
      for (index, (id, price, (title, description))) in addons.into_iter().enumerate() {
        div {
          key: "{id}",
          class: if selected()[index] {
            "flex items-start gap-3 rounded-lg border border-primary bg-muted/40 p-4 transition-colors"
          } else {
            "flex items-start gap-3 rounded-lg border border-border bg-card p-4 transition-colors"
          },
          Checkbox {
            id: "checkbox-cards-{id}",
            class: "mt-0.5",
            "aria-describedby": "checkbox-cards-{id}-description",
            checked: selected()[index],
            on_checked_change: move |checked| selected.with_mut(|items| items[index] = checked),
          }
          div { class: "grid flex-1 gap-1",
            div { class: "flex flex-wrap items-center justify-between gap-2",
              Label { r#for: "checkbox-cards-{id}", class: "cursor-pointer font-medium", "{title}" }
              Badge {
                variant: BadgeVariant::Secondary,
                style: BadgeStyle::Soft,
                size: BadgeSize::Sm,
                if zh { "${price}/月" } else { "${price}/mo" }
              }
            }
            p { id: "checkbox-cards-{id}-description", class: "text-sm text-muted-foreground",
              "{description}"
            }
          }
        }
      }
      p { role: "status", class: "text-sm text-muted-foreground",
        if zh { "已启用 {enabled_count} 项，共 3 项" } else { "{enabled_count} of 3 add-ons enabled" }
      }
    }
  }
}
