use dioxus::prelude::*;
use dioxus_shadcn::{
  Label, NavigationOrientation, RadioGroup, RadioGroupItem, UiDensity, use_density,
};

#[component]
pub fn RadioGroupHorizontalDemo(#[props(default)] zh: bool) -> Element {
  let mut cadence = use_signal(|| "annual".to_string());

  let cycles = [
    ("monthly", if zh { "按月" } else { "Monthly" }),
    ("quarterly", if zh { "按季" } else { "Quarterly" }),
    ("annual", if zh { "按年（省 20%）" } else { "Annual (save 20%)" }),
  ];
  let current =
    cycles.iter().find(|(id, _)| *id == cadence.read().as_str()).map_or("", |(_, label)| *label);
  let (group, row) = if use_density() == UiDensity::Touch {
    ("flex flex-wrap gap-4 py-1.5 ps-4", "flex min-h-8 items-center gap-2")
  } else {
    ("flex flex-wrap gap-4", "flex items-center gap-2")
  };

  rsx! {
    div { class: "grid gap-3",
      RadioGroup {
        orientation: NavigationOrientation::Horizontal,
        class: group,
        "aria-label": if zh { "计费周期" } else { "Billing cadence" },
        value: Some(cadence()),
        on_value_change: move |value| cadence.set(value),
        for (value, label) in cycles {
          div { key: "{value}", class: row,
            RadioGroupItem { id: "radio-horizontal-{value}", value }
            Label { r#for: "radio-horizontal-{value}", "{label}" }
          }
        }
      }
      p { role: "status", class: "text-sm text-muted-foreground",
        if zh { "计费周期：{current}" } else { "Billing cycle: {current}" }
      }
    }
  }
}
