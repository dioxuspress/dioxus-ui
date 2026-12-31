use dioxus::prelude::*;
use dioxus_shadcn::{
  Accordion, AccordionContent, AccordionItem, AccordionTrigger, Badge, BadgeSize, BadgeStyle,
  BadgeVariant,
};

#[component]
pub fn AccordionBorderedDemo(#[props(default)] zh: bool) -> Element {
  let checks = [
    (
      "tokens",
      BadgeVariant::Success,
      if zh {
        ("主题配色", "33 套预设", "切换主题后，背景、正文和卡片会一起换色。")
      } else {
        (
          "Theme colors",
          "33 presets",
          "Switch themes to update the background, text and cards together.",
        )
      },
    ),
    (
      "csp",
      BadgeVariant::Info,
      if zh {
        ("严格 CSP", "Web", "组件脚本无需 unsafe-eval。WebAssembly 可使用以下策略。")
      } else {
        (
          "Strict CSP",
          "Web",
          "Component scripts work without unsafe-eval. Allow WebAssembly with this policy.",
        )
      },
    ),
    (
      "density",
      BadgeVariant::Secondary,
      if zh {
        (
          "触控模式",
          "44 px",
          "在 DensityProvider 中选择 Touch，为控件留出至少 44 × 44 像素的点击区域。",
        )
      } else {
        (
          "Touch targets",
          "44 px",
          "Choose Touch in DensityProvider to give controls a target of at least 44 × 44 CSS pixels.",
        )
      },
    ),
  ];

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "@container max-w-lg",
      Accordion { class: "grid gap-2 wrap-anywhere", default_value: "tokens",
        for (value, variant, (title, tag, body)) in checks {
          AccordionItem {
            key: "{value}",
            value,
            class: "rounded-lg border border-border bg-card px-4 @max-[14rem]:px-2",
            AccordionTrigger { class: "gap-2 text-start after:me-1 after:size-1.5 after:shrink-0 after:rotate-45 after:border-r-2 after:border-b-2 aria-expanded:after:rotate-225",
              span { class: "flex flex-wrap items-center gap-2",
                span { "{title}" }
                Badge { variant, style: BadgeStyle::Soft, size: BadgeSize::Sm, "{tag}" }
              }
            }
            AccordionContent {
              "{body}"
              if value == "csp" {
                code { dir: "ltr", class: "mt-2 block rounded-md bg-muted p-2 text-xs text-foreground",
                  "script-src 'self' 'wasm-unsafe-eval'"
                }
              }
            }
          }
        }
      }
    }
  }
}
