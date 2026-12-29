use dioxus::prelude::*;
use dioxus_shadcn::{Input, Label};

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
pub fn InputValidationDemo(#[props(default)] zh: bool) -> Element {
  let mut email = use_signal(|| "ada@dioxuspress".to_string());
  let mut validity = use_signal(|| Some(false));
  let show_error = validity() == Some(false);

  rsx! {
    div {
      class: "grid max-w-sm gap-2 wrap-anywhere",
      oninput: move |event| validity.set(email_validity(&event)),
      Label { r#for: "input-validation-email", if zh { "工作邮箱" } else { "Work email" } }
      Input {
        id: "input-validation-email",
        r#type: "email",
        pattern: r".+@.+\..+",
        invalid: show_error,
        "aria-describedby": "input-validation-hint",
        value: email(),
        on_value_change: move |value| email.set(value),
      }
      p {
        id: "input-validation-hint",
        class: if show_error { "text-xs text-destructive" } else { "text-xs text-muted-foreground" },
        role: "status",
        if show_error {
          if zh { "请输入含完整域名的邮箱，如 ada@dioxuspress.dev。" }
          else { "Enter an email with a full domain, such as ada@dioxuspress.dev." }
        } else if validity() == Some(true) && !email.read().is_empty() {
          if zh { "邮箱格式正确。" } else { "Valid format." }
        } else {
          if zh { "选填。请使用工作邮箱。" } else { "Optional. Use your work email." }
        }
      }
    }
  }
}
