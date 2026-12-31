use dioxus::prelude::*;
use dioxus_shadcn::{Checkbox, CheckboxSize, Label, UiDensity, use_density};

#[component]
pub fn CheckboxBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut terms = use_signal(|| true);
  let mut compact = use_signal(|| true);
  let mut prominent = use_signal(|| false);
  let mut items = use_signal(|| [true, false]);
  let all = items().iter().all(|item| *item);
  let some = items().iter().any(|item| *item);

  let (group, row) = if use_density() == UiDensity::Touch {
    ("grid gap-4 py-1.5 ps-4 wrap-anywhere", "flex min-h-8 items-center gap-2")
  } else {
    ("grid gap-3 wrap-anywhere", "flex items-center gap-2")
  };

  rsx! {
    div { class: group,
      div { class: "flex flex-wrap items-center gap-5",
        div { class: row,
          Checkbox {
            id: "checkbox-basic-sm",
            size: CheckboxSize::Sm,
            checked: compact(),
            on_checked_change: move |checked| compact.set(checked),
          }
          Label { r#for: "checkbox-basic-sm", if zh { "小号" } else { "Small" } }
        }
        div { class: row,
          Checkbox {
            id: "checkbox-basic-terms",
            checked: terms(),
            on_checked_change: move |checked| terms.set(checked),
          }
          Label { r#for: "checkbox-basic-terms", if zh { "中号 · 默认" } else { "Default (Md)" } }
        }
        div { class: row,
          Checkbox {
            id: "checkbox-basic-lg",
            size: CheckboxSize::Lg,
            checked: prominent(),
            on_checked_change: move |checked| prominent.set(checked),
          }
          Label { r#for: "checkbox-basic-lg", if zh { "大号" } else { "Large" } }
        }
      }
      div { class: row,
        Checkbox { id: "checkbox-basic-disabled", disabled: true }
        Label { r#for: "checkbox-basic-disabled", if zh { "已禁用" } else { "Disabled" } }
      }
      div { class: row,
        Checkbox {
          id: "checkbox-basic-all",
          checked: all,
          indeterminate: some && !all,
          on_checked_change: move |checked| items.set([checked, checked]),
        }
        Label { r#for: "checkbox-basic-all", if zh { "全选" } else { "Select all" } }
      }
      for (index, (name, label)) in [("Email", "邮件"), ("Push", "推送")].into_iter().enumerate() {
        div { key: "{name}", class: "{row} ms-6",
          Checkbox {
            id: "checkbox-basic-{name}",
            checked: items()[index],
            on_checked_change: move |checked| items.with_mut(|items| items[index] = checked),
          }
          Label { r#for: "checkbox-basic-{name}", if zh { "{label}" } else { "{name}" } }
        }
      }
    }
  }
}
