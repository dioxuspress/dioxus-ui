use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, CardActions, CardBody, CardDescription, CardSize, CardSurface,
  CardTitle, CardVariant,
};

#[component]
pub fn CardVariantsDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| CardVariant::Default);
  let action = "h-auto max-w-full px-2.5 py-1.5";
  let surfaces = if zh {
    [
      (CardVariant::Border, "实线", "用细边框分隔相邻内容。"),
      (CardVariant::Dash, "虚线", "给下一张图片留个位置。"),
      (CardVariant::Primary, "主色", "突出本月精选。"),
      (CardVariant::Muted, "柔和", "用紧凑间距展示摘要。"),
    ]
  } else {
    [
      (CardVariant::Border, "Border", "Separate items with a fine line."),
      (CardVariant::Dash, "Dashed", "Leave a spot for another print."),
      (CardVariant::Primary, "Primary", "Highlight the print of the month."),
      (CardVariant::Muted, "Muted", "Fit a summary in less space."),
    ]
  };

  rsx! {
    div { class: "@container mx-auto w-full max-w-2xl wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "grid grid-cols-1 gap-4 @[30em]:grid-cols-2",
        for (variant, title, detail) in surfaces {
          CardSurface {
            key: "{variant:?}", variant,
            size: if variant == CardVariant::Muted { CardSize::Xs } else { CardSize::Sm },
            class: "flex flex-col",
            CardBody { class: "px-[min(6%,1rem)]",
              CardTitle { class: "leading-tight", "{title}" }
              CardDescription {
                class: if variant == CardVariant::Primary { "text-current" } else { "" },
                "{detail}"
              }
              CardActions { class: "mt-auto gap-1 pt-2",
                if selected() == variant {
                  span { class: "text-sm", "aria-hidden": "true", "✓" }
                }
                Button {
                  size: ButtonSize::Sm,
                  class: if variant == CardVariant::Primary || selected() == variant {
                    "{action} hover:bg-secondary hover:underline"
                  } else { "{action}" },
                  variant: if variant == CardVariant::Primary || selected() == variant {
                    ButtonVariant::Secondary
                  } else { ButtonVariant::Outline },
                  "aria-label": if zh { "选择{title}" } else { "Choose {title}" },
                  "aria-pressed": (selected() == variant).to_string(),
                  onclick: move |_| {
                    selected.set(if selected() == variant { CardVariant::Default } else { variant });
                  },
                  if zh { "选择" } else { "Choose" }
                }
              }
            }
          }
        }
      }
      p { role: "status", class: "mt-3 flex flex-wrap items-baseline gap-x-2 text-sm",
        if zh { "所选样式" } else { "Selected style" }
        code { "CardVariant" wbr {} "::{selected():?}" }
      }
    }
  }
}
