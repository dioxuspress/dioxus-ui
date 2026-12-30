use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeSize, BadgeStyle, BadgeVariant};

#[component]
pub fn BadgeVariantsDemo(#[props(default)] zh: bool) -> Element {
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "grid gap-3",
      div { class: "flex flex-wrap items-center gap-2",
        Badge { if zh { "默认" } else { "Default" } }
        Badge { variant: BadgeVariant::Secondary, if zh { "次要" } else { "Secondary" } }
        Badge { variant: BadgeVariant::Destructive, if zh { "危险" } else { "Destructive" } }
        Badge { variant: BadgeVariant::Outline, if zh { "描边" } else { "Outline" } }
      }
      div { class: "flex flex-wrap items-center gap-2",
        Badge { variant: BadgeVariant::Default, style: BadgeStyle::Soft, if zh { "主色浅底" } else { "Soft primary" } }
        Badge { variant: BadgeVariant::Success, style: BadgeStyle::Soft, pill: true, if zh { "成功浅底" } else { "Soft success" } }
        Badge { variant: BadgeVariant::Warning, style: BadgeStyle::Outline, pill: true, if zh { "警告描边" } else { "Outline warning" } }
        Badge { variant: BadgeVariant::Info, style: BadgeStyle::Dash, if zh { "提示虚线" } else { "Dash info" } }
      }
      div { class: "flex flex-wrap items-center gap-2",
        Badge { size: BadgeSize::Xs, pill: true, "XS" }
        Badge { size: BadgeSize::Sm, pill: true, "SM" }
        Badge { size: BadgeSize::Md, pill: true, "MD" }
        Badge { size: BadgeSize::Lg, pill: true, "LG" }
      }
    }
  }
}
