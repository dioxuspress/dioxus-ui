use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant, Label, Progress};

#[component]
pub fn ProgressUploadDemo(#[props(default)] zh: bool) -> Element {
  let mut uploaded = use_signal(|| 3_u8);
  let count = uploaded();
  let files =
    if zh { format!("已上传 {count} 个，共 5 个") } else { format!("{count} of 5 files") };

  rsx! {
    div { class: "mx-auto grid max-w-sm grid-cols-1 gap-3 wrap-anywhere", lang: if zh { "zh" } else { "en" },
      div { class: "flex flex-wrap items-baseline justify-between gap-1",
        Label { id: "progress-upload-label", class: "leading-snug",
          if zh { "文件上传" } else { "File upload" }
        }
        span { role: "status", dir: "auto", class: "text-sm text-muted-foreground tabular-nums", "{files}" }
      }
      Progress {
        indicator_class: "duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)]",
        value: f32::from(count),
        max: 5.0,
        "aria-labelledby": "progress-upload-label",
        "aria-valuetext": files,
      }
      div { class: "flex flex-wrap gap-2",
        Button { variant: ButtonVariant::Outline, class: "h-auto py-2.5 max-w-full flex-1 basis-28 px-2",
          disabled: count == 0,
          onclick: move |_| uploaded.set(count.saturating_sub(1)),
          if zh { "减少" } else { "Remove" }
        }
        Button { class: "h-auto py-2.5 max-w-full flex-1 basis-28 px-2",
          disabled: count == 5,
          onclick: move |_| uploaded.set((count + 1).min(5)),
          if zh { "增加" } else { "Add" }
        }
      }
    }
  }
}
