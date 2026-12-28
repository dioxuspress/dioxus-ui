use dioxus::prelude::*;
use dioxus_shadcn::{Label, RadioGroup, RadioGroupItem, UiDensity, use_density};

const PLANS: [(&str, &str, &str, bool); 3] = [
  ("free", "Free", "免费版", false),
  ("pro", "Pro", "专业版", false),
  ("team", "Team (sold out)", "团队版（已售罄）", true),
];

#[component]
pub fn RadioGroupBasicDemo(#[props(default)] zh: bool) -> Element {
  let (group, row) = if use_density() == UiDensity::Touch {
    ("grid gap-3 py-1.5 ps-4", "flex min-h-8 items-center gap-2")
  } else {
    ("grid gap-3", "flex items-center gap-2")
  };

  rsx! {
    RadioGroup {
      class: group,
      "aria-label": if zh { "套餐" } else { "Plan" },
      default_value: "pro",
      for (value, label, chinese, disabled) in PLANS {
        div { key: "{value}", class: row,
          RadioGroupItem {
            id: "radio-group-basic-{value}",
            value,
            disabled,
          }
          Label { r#for: "radio-group-basic-{value}", if zh { "{chinese}" } else { "{label}" } }
        }
      }
    }
  }
}
