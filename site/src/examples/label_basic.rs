use dioxus::prelude::*;
use dioxus_shadcn::{Input, Label, Switch};

#[component]
pub fn LabelBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut name = use_signal(String::new);
  let mut notify = use_signal(|| false);

  rsx! {
    div { class: "grid max-w-sm gap-4",
      div { class: "grid gap-2",
        Label { r#for: "label-basic-name", if zh { "显示名称" } else { "Display name" } }
        Input {
          id: "label-basic-name",
          placeholder: "Ada Lovelace",
          value: name(),
          on_value_change: move |value| name.set(value),
        }
      }
      div { class: "flex flex-wrap items-center gap-2 wrap-anywhere",
        Switch {
          id: "label-basic-notify",
          checked: notify(),
          on_checked_change: move |checked| notify.set(checked),
        }
        Label { r#for: "label-basic-notify", if zh { "邮件通知" } else { "Email notifications" } }
      }
    }
  }
}
