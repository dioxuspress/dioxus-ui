use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeSize, BadgeStyle, BadgeVariant, Label, RadioGroup, RadioGroupItem,
};

#[component]
pub fn RadioGroupCardsDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| "pro".to_string());

  let tiers = [
    (
      "starter",
      "$0",
      if zh {
        ("入门版", "最多创建 3 个项目，享受社区支持。")
      } else {
        ("Starter", "Up to 3 projects and community support.")
      },
    ),
    (
      "pro",
      if zh { "$24/月" } else { "$24/mo" },
      if zh {
        ("专业版", "项目数量不限，提供预览构建和优先邮件支持。")
      } else {
        ("Pro", "Unlimited projects, preview builds, and priority email.")
      },
    ),
    (
      "scale",
      if zh { "$99/月" } else { "$99/mo" },
      if zh {
        ("企业版", "提供专属集群、自定义服务协议和 SAML 单点登录。")
      } else {
        ("Scale", "Dedicated clusters, custom SLAs, and SAML SSO.")
      },
    ),
  ];
  let current = tiers
    .iter()
    .find(|(id, ..)| *id == selected.read().as_str())
    .map_or("", |(_, _, (name, _))| *name);

  rsx! {
    div { class: "grid max-w-lg gap-3",
      RadioGroup {
        class: "grid gap-3",
        "aria-label": if zh { "订阅方案" } else { "Subscription tier" },
        value: Some(selected()),
        on_value_change: move |value| selected.set(value),
        for (value, price, (title, description)) in tiers {
          div {
            key: "{value}",
            class: if selected.read().as_str() == value {
              "flex items-start gap-3 rounded-lg border border-primary bg-muted/40 p-4 transition-colors"
            } else {
              "flex items-start gap-3 rounded-lg border border-border bg-card p-4 transition-colors"
            },
            RadioGroupItem {
              id: "radio-cards-{value}",
              class: "mt-0.5",
              "aria-describedby": "radio-cards-{value}-description",
              value,
            }
            div { class: "grid flex-1 gap-1",
              div { class: "flex flex-wrap items-center justify-between gap-2",
                Label { r#for: "radio-cards-{value}", class: "cursor-pointer font-medium", "{title}" }
                Badge {
                  variant: BadgeVariant::Secondary,
                  style: BadgeStyle::Soft,
                  size: BadgeSize::Sm,
                  "{price}"
                }
              }
              p { id: "radio-cards-{value}-description", class: "text-sm text-muted-foreground",
                "{description}"
              }
            }
          }
        }
      }
      p { role: "status", class: "text-sm text-muted-foreground",
        if zh { "已选方案：{current}" } else { "Selected tier: {current}" }
      }
    }
  }
}
