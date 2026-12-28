use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonSize, ButtonVariant, Step, StepStatus, Steps, StepsOrientation};

#[component]
pub fn StepsClickableDemo(#[props(default)] zh: bool) -> Element {
  let mut active = use_signal(|| 0_usize);
  let lang = if zh { "zh" } else { "en" };
  let stages = if zh {
    [
      ("工作区", "为项目命名并选择默认区域。"),
      ("主题", "选择一款预设主题，或自定义配色。"),
      ("部署", "关联代码仓库并生成预览链接。"),
    ]
  } else {
    [
      ("Workspace", "Name your project and choose a default region."),
      ("Theme", "Pick a preset or customize your colors."),
      ("Deploy", "Connect your repository to create a preview link."),
    ]
  };
  let index = active();
  let last = stages.len() - 1;
  let (title, summary) = stages[index];
  let action = "aria-disabled:cursor-not-allowed aria-disabled:opacity-50";

  rsx! {
    div { class: "@container mx-auto max-w-lg wrap-anywhere",
      div { class: "grid grid-cols-1 items-center gap-3 @[28em]:grid-cols-[10rem_1fr]",
        Steps {
          orientation: StepsOrientation::Vertical,
          class: "[&>li]:text-start! [&>li]:gap-[min(4cqi,0.75rem)]! [&_[aria-hidden]>span]:size-[min(2rem,20cqi)]",
          "aria-label": if zh { "项目设置" } else { "Onboarding stages" },
          for (i, (name, _)) in stages.into_iter().enumerate() {
            Step {
              key: "{i}",
              lang,
              status: match i.cmp(&index) {
                std::cmp::Ordering::Less => StepStatus::Complete,
                std::cmp::Ordering::Equal => StepStatus::Current,
                std::cmp::Ordering::Greater => StepStatus::Upcoming,
              },
              Button {
                r#type: "button",
                variant: ButtonVariant::Link,
                size: ButtonSize::Sm,
                class: "-my-3 h-auto max-w-full min-w-[48px] justify-start px-0 py-3 text-start group-data-[status=current]/step:underline",
                onclick: move |_| active.set(i),
                "{name}"
              }
            }
          }
        }
        div { class: "rounded-lg border border-border bg-card p-[min(4cqi,1rem)] text-sm text-card-foreground",
          div { role: "status",
            p { class: "font-semibold", "{title}" }
            p { class: "mt-1 text-muted-foreground", "{summary}" }
          }
          div { class: "mt-4 flex flex-wrap justify-end gap-2",
            Button {
              r#type: "button",
              variant: ButtonVariant::Outline,
              size: ButtonSize::Sm,
              class: action,
              "aria-disabled": (index == 0).to_string(),
              onclick: move |_| {
                if active() > 0 { active -= 1; }
              },
              if zh { "上一步" } else { "Previous" }
            }
            Button {
              r#type: "button",
              size: ButtonSize::Sm,
              class: action,
              "aria-disabled": (index == last).to_string(),
              onclick: move |_| {
                if active() < last { active += 1; }
              },
              if zh { "继续" } else { "Continue" }
            }
          }
        }
      }
    }
  }
}
