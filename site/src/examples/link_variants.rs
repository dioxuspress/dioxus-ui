use dioxus::prelude::*;
use dioxus_shadcn::{Link, LinkUnderline, LinkVariant};

#[component]
pub fn LinkVariantsDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let site = "https://ui.dioxuspress.dev/components";
  let guides = [
    ("button", LinkVariant::Default, "Button examples", "按钮示例"),
    ("card", LinkVariant::Primary, "Card layouts", "卡片布局"),
    ("badge", LinkVariant::Secondary, "Badge styles", "徽标样式"),
    ("avatar", LinkVariant::Accent, "Avatars", "用户头像"),
    ("field", LinkVariant::Neutral, "Form fields", "表单字段"),
    ("status", LinkVariant::Success, "Status indicators", "状态指示器"),
    ("toast", LinkVariant::Warning, "Toast messages", "轻提示"),
    ("alert", LinkVariant::Destructive, "Error alerts", "错误警报"),
  ];
  // Only the published 0.11.0 links use these low-contrast text classes.
  let legacy = "[&_a:is(.text-primary,.text-secondary-foreground,[class~='text-foreground/80'])]:text-foreground";
  let target = "min-h-[44px] min-w-[48px] max-w-full wrap-anywhere hover:text-foreground focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foreground";

  rsx! {
    div { class: "@container",
      nav {
        lang,
        "aria-label": if zh { "组件指南" } else { "Component guides" },
        class: "grid grid-cols-1 gap-4 @min-[17rem]:grid-cols-2 @min-[35rem]:grid-cols-3 p-1 text-sm wrap-anywhere [&_code]:text-xs [&_code]:text-muted-foreground {legacy}",
        for (slug, variant, en, cn) in guides {
          div { key: "{slug}", class: "flex flex-col items-start gap-1.5",
            code { "{variant:?}" }
            Link {
              href: "{site}/{slug}?lang={lang}",
              variant,
              class: target,
              underline: match variant {
                LinkVariant::Secondary => LinkUnderline::Hover,
                LinkVariant::Success => LinkUnderline::None,
                _ => LinkUnderline::Always,
              },
              if zh { "{cn}" } else { "{en}" }
              if matches!(variant, LinkVariant::Secondary | LinkVariant::Success) {
                span { "aria-hidden": "true", class: "rtl:-scale-x-100", "→" }
              }
            }
          }
        }
        div { class: "flex flex-col items-start gap-1.5 @min-[17rem]:@max-[35rem]:col-span-2",
          code { "Muted" }
          Link {
            href: "https://dioxuspress.dev",
            external: true,
            variant: LinkVariant::Muted,
            class: target,
            if zh { "DioxusPress（新标签页）" } else { "DioxusPress (new tab)" }
            span { "aria-hidden": "true", "↗" }
          }
        }
      }
    }
  }
}
