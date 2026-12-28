use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant, Step, StepStatus, Steps, StepsOrientation};

#[component]
pub fn StepsCheckoutDemo(#[props(default)] zh: bool) -> Element {
  let mut current = use_signal(|| 1_usize);
  let (lang, steps) = if zh {
    ("zh", ["购物车", "配送", "付款", "确认订单"])
  } else {
    ("en", ["Cart", "Shipping", "Payment", "Review"])
  };
  let index = current();
  let label = steps[index];
  let last = steps.len() - 1;
  let action = "aria-disabled:cursor-not-allowed aria-disabled:opacity-50";

  rsx! {
    div { class: "@container mx-auto grid max-w-lg grid-cols-1 gap-4 wrap-anywhere",
      // Keep the numbers separate on 0.11.0 when four full circles would overlap.
      Steps {
        class: "[&_li]:min-w-0 [&_[aria-hidden]>span]:size-[min(2rem,20cqi)]",
        "aria-label": if zh { "结账进度" } else { "Checkout progress" },
        for (i, name) in steps.into_iter().enumerate() {
          Step {
            key: "{i}",
            lang,
            status: match i.cmp(&index) {
              std::cmp::Ordering::Less => StepStatus::Complete,
              std::cmp::Ordering::Equal => StepStatus::Current,
              std::cmp::Ordering::Greater => StepStatus::Upcoming,
            },
            span { class: "@max-[20em]:sr-only", "{name}" }
          }
        }
      }
      p { class: "text-center text-sm font-semibold @[20em]:sr-only", role: "status",
        "{label}"
      }
      div { class: "flex flex-wrap justify-center gap-2",
        // Keep keyboard focus on the action at either end of the list.
        Button {
          r#type: "button",
          variant: ButtonVariant::Outline,
          class: action,
          "aria-disabled": (index == 0).to_string(),
          onclick: move |_| {
            if current() > 0 { current -= 1; }
          },
          if zh { "上一步" } else { "Back" }
        }
        Button {
          r#type: "button",
          class: action,
          "aria-disabled": (index == last).to_string(),
          onclick: move |_| {
            if current() < last { current += 1; }
          },
          if zh { "下一步" } else { "Next" }
        }
      }
      Steps {
        orientation: StepsOrientation::Vertical,
        class: "border-t border-border pt-4 [&>li]:text-start! [&>li]:gap-[min(4cqi,0.75rem)]! [&_[aria-hidden]>span]:size-[min(2rem,20cqi)]",
        "aria-label": if zh { "设置账号" } else { "Account setup" },
        Step { lang, status: StepStatus::Complete,
          if zh { "创建账号" } else { "Create account" }
        }
        Step { lang, status: StepStatus::Current,
          p { if zh { "验证邮箱" } else { "Verify email" } }
          p { class: "mt-1 text-xs font-normal text-muted-foreground",
            if zh { "打开邮件中的验证链接。" } else { "Open the link in your inbox." }
          }
        }
        Step { lang, if zh { "邀请团队成员" } else { "Invite your team" } }
      }
    }
  }
}
