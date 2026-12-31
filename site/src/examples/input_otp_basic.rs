use dioxus::prelude::*;
use dioxus_shadcn::{InputOtp, InputOtpGroup, InputOtpHiddenInput, InputOtpSeparator, InputOtpSlot, Label};

#[component]
pub fn InputOtpBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut code = use_signal(|| "12".to_string());
  let filled = code().chars().count();

  // Keep the outline when copying this example into a 0.11.0 app.
  let focus = "rounded-[min(var(--radius-md),8px)] focus-within:outline-2 focus-within:outline-offset-4 focus-within:outline-[color:var(--dxui-focus,var(--foreground))]";

  rsx! {
    div { class: "mx-auto grid w-full max-w-84 grid-cols-1 gap-3 px-[8px] wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      Label { r#for: "input-otp-basic", if zh { "验证码" } else { "Verification code" } }
      InputOtp { class: "gap-[6px] {focus}", length: 6, value: code(), on_value_change: move |value| code.set(value),
        InputOtpGroup { class: "min-w-0 flex-1 gap-[4px]",
          for index in 0..3 {
            InputOtpSlot { key: "{index}", index, class: "min-w-0 flex-1" }
          }
        }
        InputOtpSeparator { class: "px-0" }
        InputOtpGroup { class: "min-w-0 flex-1 gap-[4px]",
          for index in 3..6 {
            InputOtpSlot { key: "{index}", index, class: "min-w-0 flex-1" }
          }
        }
        InputOtpHiddenInput { id: "input-otp-basic", "aria-describedby": "input-otp-progress" }
      }
      p { id: "input-otp-progress", class: "text-sm text-muted-foreground",
        if zh { "已输入 {filled} 位，共 6 位。" } else { "Entered {filled} of 6 digits." }
      }
    }
  }
}
