use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonSize, ButtonVariant, button_class, use_density};

#[component]
pub fn ButtonIconsDemo(#[props(default)] zh: bool) -> Element {
  let mut project = use_signal(|| 1_u32);
  let mut tasks = use_signal(|| 0_u32);
  let mut saved = use_signal(|| None);
  let mut saving = use_signal(|| false);
  let draft = (project(), tasks());
  let title = if zh { format!("项目 {project}") } else { format!("Project {project}") };
  let count = if zh {
    format!("{tasks} 个任务")
  } else if tasks() == 1 {
    "1 task".to_string()
  } else {
    format!("{tasks} tasks")
  };
  let download = button_class(
    ButtonVariant::Soft,
    ButtonSize::Md,
    use_density(),
    "max-w-full grow gap-1 rounded-full px-1.5",
  );

  rsx! {
    div { class: "grid max-w-md grid-cols-1 gap-3",
      div { role: "status", class: "flex flex-wrap items-baseline gap-x-3 gap-y-1 text-sm tabular-nums",
        strong { class: "font-medium", "{title}" }
        span { "{count}" }
        span { class: "ms-auto text-muted-foreground",
          if saving() {
            if zh { "保存中…" } else { "Saving…" }
          } else if saved() == Some(draft) {
            if zh { "已在预览中保存" } else { "Saved in preview" }
          } else {
            if zh { "未保存" } else { "Unsaved" }
          }
        }
      }
      div { class: "flex flex-wrap items-center gap-2",
        Button {
          class: "max-w-full grow gap-1 px-1.5",
          disabled: saving(),
          onclick: move |_| {
            project += 1;
            tasks.set(0);
          },
          svg {
            class: "size-4",
            view_box: "0 0 16 16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M8 3v10M3 8h10" }
          }
          if zh { "新建项目" } else { "New project" }
        }
        a {
          class: download,
          download: "project-{project}.txt",
          href: "data:text/plain;charset=utf-8,{title}%0A{count}%0A",
          if zh { "下载" } else { "Download" }
          svg {
            class: "size-4",
            view_box: "0 0 16 16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M8 2.5v8M4.5 7.5 8 11l3.5-3.5M3 13.5h10" }
          }
        }
        Button {
          variant: ButtonVariant::Secondary,
          class: "grow px-2",
          loading: saving(),
          disabled: saved() == Some(draft),
          onclick: move |_| async move {
            saving.set(true);
            // Simulate latency only in the Web demo. The snapshot lives in this preview.
            #[cfg(target_arch = "wasm32")]
            gloo_timers::future::TimeoutFuture::new(1500).await;
            saved.set(Some(draft));
            saving.set(false);
          },
          if saving() {
            if zh { "保存中…" } else { "Saving…" }
          } else {
            if zh { "保存更改" } else { "Save changes" }
          }
        }
      }
      Button {
        variant: ButtonVariant::Dash,
        size: ButtonSize::Sm,
        class: "w-full",
        disabled: saving(),
        onclick: move |_| tasks += 1,
        if zh { "添加任务" } else { "Add task" }
      }
    }
  }
}
