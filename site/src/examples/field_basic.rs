use dioxus::prelude::*;
use dioxus_shadcn::{Field, FieldDescription, FieldError, FieldGroup, FieldLabel, Input};

#[component]
pub fn FieldBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut email = use_signal(String::new);
  let mut username = use_signal(|| "ab".to_string());
  let too_short = username.read().trim().chars().count() < 3;

  rsx! {
    FieldGroup { class: "max-w-sm",
      Field {
        FieldLabel { r#for: "field-basic-email", if zh { "邮箱" } else { "Email" } }
        Input {
          id: "field-basic-email",
          r#type: "email",
          value: email(),
          on_value_change: move |value| email.set(value),
          placeholder: "you@example.com",
          "aria-describedby": "field-basic-email-hint",
        }
        FieldDescription { id: "field-basic-email-hint",
          if zh { "我们不会分享你的邮箱地址。" } else { "We never share your email." }
        }
      }
      Field { invalid: too_short,
        FieldLabel { r#for: "field-basic-username", if zh { "用户名" } else { "Username" } }
        Input {
          id: "field-basic-username",
          invalid: too_short,
          "aria-describedby": too_short.then_some("field-basic-username-error"),
          value: username(),
          on_value_change: move |value| username.set(value),
        }
        if too_short {
          FieldError { id: "field-basic-username-error",
            if zh { "用户名至少需要 3 个字符。" } else { "Use at least 3 characters." }
          }
        }
      }
      Field { disabled: true,
        FieldLabel { r#for: "field-basic-workspace", if zh { "工作区" } else { "Workspace" } }
        Input { id: "field-basic-workspace", disabled: true, value: "acme" }
      }
    }
  }
}
