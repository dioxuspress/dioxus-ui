use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, RadialProgress, RadialProgressSize, RadialProgressVariant,
};

#[component]
pub fn RadialProgressUsageDemo(#[props(default)] zh: bool) -> Element {
  let mut value = use_signal(|| 60.0_f64);
  let tasks = (value() / 20.0).round();

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "grid grid-cols-1 gap-5",
      div { class: "flex flex-wrap items-center justify-center gap-6",
        RadialProgress {
          value: value(),
          size: RadialProgressSize::Sm,
          variant: RadialProgressVariant::Info,
          "aria-label": if zh { "下载进度" } else { "Download progress" },
        }
        RadialProgress { value: value(), "aria-label": if zh { "上传进度" } else { "Upload progress" } }
        RadialProgress {
          value: value(),
          size: RadialProgressSize::Lg,
          variant: RadialProgressVariant::Success,
          class: "max-w-full h-fit aspect-square",
          "aria-label": if zh { "已完成任务" } else { "Tasks done" },
          "aria-valuetext": if zh { "已完成 {tasks} 项，共 5 项" } else { "{tasks} of 5 tasks" },
          span { class: "text-center leading-tight",
            "{tasks}/5"
            br {}
            span { class: "text-xs text-muted-foreground", if zh { "任务" } else { "tasks" } }
          }
        }
        RadialProgress {
          value: (value() + 20.0).min(100.0),
          variant: RadialProgressVariant::Warning,
          "aria-label": if zh { "内存用量" } else { "Memory usage" },
        }
        RadialProgress {
          value: (value() + 30.0).min(100.0),
          variant: RadialProgressVariant::Destructive,
          "aria-label": if zh { "磁盘用量" } else { "Disk usage" },
        }
      }
      div { class: "flex flex-wrap justify-center gap-2",
        Button {
          variant: ButtonVariant::Outline,
          size: ButtonSize::Sm,
          disabled: value() <= 0.0,
          aria_label: if zh { "减少进度 (-20)" } else { "Decrease progress (-20)" },
          onclick: move |_| value.set((value() - 20.0).max(0.0)),
          "-20"
        }
        Button {
          variant: ButtonVariant::Outline,
          size: ButtonSize::Sm,
          disabled: value() >= 100.0,
          aria_label: if zh { "增加进度 (+20)" } else { "Increase progress (+20)" },
          onclick: move |_| value.set((value() + 20.0).min(100.0)),
          "+20"
        }
      }
    }
  }
}
