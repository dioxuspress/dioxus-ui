use dioxus::prelude::*;
use dioxus_shadcn::{Input, Validator, ValidatorHint, ValidatorState};

// Dioxus 0.7.10 FormData::valid() only checks for a nonempty value.
fn email_validity(event: &FormEvent) -> Option<bool> {
  #[cfg(target_arch = "wasm32")]
  {
    use wasm_bindgen::JsCast;
    let target = event.downcast::<web_sys::Event>()?.target()?;
    let input = target.dyn_into::<web_sys::HtmlInputElement>().ok()?;
    Some(input.validity().valid())
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = event;
    None
  }
}

#[component]
pub fn ValidatorStatesDemo(#[props(default)] zh: bool) -> Element {
  let mut email = use_signal(|| "invalid-email".to_string());
  let mut validity = use_signal(|| Some(false));
  let state = match validity() {
    Some(false) => ValidatorState::Invalid,
    Some(true) if !email.read().is_empty() => ValidatorState::Valid,
    _ => ValidatorState::Neutral,
  };

  rsx! {
    div {
      class: "grid max-w-sm gap-4",
      oninput: move |event| validity.set(email_validity(&event)),
      Validator { state: ValidatorState::Valid,
        label { r#for: "validator-package", class: "text-sm font-medium",
          if zh { "包名" } else { "Package name" }
        }
        Input {
          id: "validator-package",
          value: "dioxus-shadcn",
          readonly: true,
          "aria-describedby": "validator-package-hint",
        }
        ValidatorHint { id: "validator-package-hint", state: ValidatorState::Valid,
          if zh { "包名格式正确。" } else { "Valid package name format." }
        }
      }
      Validator { state,
        label { r#for: "validator-email", class: "text-sm font-medium",
          if zh { "邮箱地址" } else { "Email address" }
        }
        Input {
          id: "validator-email",
          r#type: "email",
          value: email(),
          on_value_change: move |value| email.set(value),
          invalid: state == ValidatorState::Invalid,
          "aria-describedby": "validator-email-hint",
        }
        ValidatorHint { id: "validator-email-hint", state,
          match state {
            ValidatorState::Invalid => if zh { "请输入有效的邮箱地址。" } else { "Enter a valid email address." },
            ValidatorState::Valid => if zh { "邮箱格式正确。" } else { "Valid format." },
            ValidatorState::Neutral => if zh { "选填。" } else { "Optional." },
          }
        }
      }
    }
  }
}
