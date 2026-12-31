use dioxus::prelude::*;
use dioxus_shadcn::{Label, NumberInput};

#[component]
pub fn NumberInputCartDemo(#[props(default)] zh: bool) -> Element {
  let mut quantity = use_signal(|| 1.0_f64);
  let mut weight = use_signal(|| 2.5_f64);
  let total = quantity() * weight();

  rsx! {
    div { class: "mx-auto grid w-full max-w-xs grid-cols-1 gap-4 wrap-anywhere",
      div { class: "grid grid-cols-1 gap-2",
        Label { r#for: "number-input-quantity", if zh { "数量" } else { "Quantity" } }
        NumberInput {
          id: "number-input-quantity",
          min: 1.0,
          max: 10.0,
          decrement_label: if zh { "减少数量" } else { "Decrease quantity" },
          increment_label: if zh { "增加数量" } else { "Increase quantity" },
          value: quantity(),
          on_value_change: move |value| quantity.set(value),
        }
      }
      div { class: "grid grid-cols-1 gap-2",
        Label { r#for: "number-input-weight", class: "text-balance leading-tight",
          if zh { "单件重量（千克）" } else { "Weight (kg)" }
        }
        NumberInput {
          id: "number-input-weight",
          min: 0.0,
          step: 0.1,
          decrement_label: if zh { "减少单件重量" } else { "Decrease weight" },
          increment_label: if zh { "增加单件重量" } else { "Increase weight" },
          value: weight(),
          on_value_change: move |value| weight.set(value),
        }
      }
      div { role: "status", class: "flex flex-wrap items-baseline justify-between gap-2 border-t border-border pt-3 text-sm",
        if !(1.0..=10.0).contains(&quantity()) || quantity().fract() != 0.0 {
          if zh { "请输入 1 到 10 之间的整数。" } else { "Enter a whole quantity from 1 to 10." }
        } else if weight() < 0.0 || !total.is_finite() {
          if zh { "请检查单件重量。" } else { "Check the weight per item." }
        } else {
          span { class: "text-muted-foreground", if zh { "总重量" } else { "Total weight" } }
          strong { class: "tabular-nums", if zh { "{total:.1} 千克" } else { "{total:.1} kg" } }
        }
      }
    }
  }
}
