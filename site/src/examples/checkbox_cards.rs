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
    div { lang: if zh { "zh" } else { "en" }, class: "@container grid max-w-lg gap-3",
      for (index, (id, price, (title, description))) in addons.into_iter().enumerate() {
        div {
          key: "{id}",
          class: "grid grid-cols-[auto_1fr] items-start gap-x-3 gap-y-1 rounded-lg border p-4 wrap-anywhere transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none @max-[14rem]:gap-x-2 @max-[14rem]:p-2",
          class: if selected()[index] { "border-primary bg-muted/40" } else { "border-border bg-card" },
          Checkbox {
            id: "checkbox-cards-{id}",
            class: "mt-0.5",
            "aria-describedby": "checkbox-cards-{id}-price checkbox-cards-{id}-description",
            checked: selected()[index],
            on_checked_change: move |checked| selected.with_mut(|items| items[index] = checked),
          }
          Label {
            r#for: "checkbox-cards-{id}",
            class: "cursor-pointer leading-snug @max-[12rem]:col-span-full",
            "{title}"
          }
          Badge {
            id: "checkbox-cards-{id}-price",
            dir: "ltr",
            class: "col-start-2 justify-self-start @max-[12rem]:row-start-1 @max-[12rem]:justify-self-end @[22rem]:col-start-3 @[22rem]:justify-self-end",
            variant: BadgeVariant::Secondary,
            style: BadgeStyle::Soft,
            size: BadgeSize::Sm,
            if zh { "${price}/月" } else { "${price}/mo" }
          }
          p {
            id: "checkbox-cards-{id}-description",
            class: "col-span-full text-sm text-muted-foreground @[12rem]:col-start-2",
            "{description}"
          }
        }
      }
      p { role: "status", class: "text-sm text-muted-foreground",
        if zh { "已启用 {enabled_count} 项，共 3 项" } else { "{enabled_count} of 3 add-ons enabled" }
      }
    }
  }
}
