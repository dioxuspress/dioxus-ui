use dioxus::prelude::*;
use dioxus_shadcn::{InputOtp, InputOtpGroup, InputOtpHiddenInput, InputOtpSeparator, InputOtpSlot, Label};

#[component]
pub fn InputOtpBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut code = use_signal(|| "12".to_string());
  let filled = code().chars().count();

  rsx! {
    Label { r#for: "input-otp-basic", if zh { "验证码" } else { "Verification code" } }
    InputOtp { class: "mt-2 max-w-80", length: 6, value: code(), on_value_change: move |value| code.set(value),
      InputOtpGroup { class: "min-w-0 flex-1",
        for index in 0..3 {
          InputOtpSlot { key: "{index}", index, class: "min-w-0 flex-1" }
        }
      }
      InputOtpSeparator {}
      InputOtpGroup { class: "min-w-0 flex-1",
        for index in 3..6 {
          InputOtpSlot { key: "{index}", index, class: "min-w-0 flex-1" }
        }
      }
      InputOtpHiddenInput { id: "input-otp-basic", "aria-describedby": "input-otp-progress" }
    }
    p { id: "input-otp-progress", class: "mt-3 text-sm text-muted-foreground",
      if zh { "已输入 {filled} 位，共 6 位。" } else { "Entered {filled} of 6 digits." }
    }
  }
}
