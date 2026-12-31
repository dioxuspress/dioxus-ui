use dioxus::html::FileData;
use dioxus::prelude::*;
use dioxus_shadcn::{Badge, BadgeStyle, Button, ButtonSize, ButtonVariant, FileDropzone, FileInput, Label};

const ACCEPT: &str = ".pdf,.png,.json";

#[component]
pub fn FileInputDropzoneDemo(#[props(default)] zh: bool) -> Element {
  enum Reason {
    Format,
    Size,
  }

  let mut files = use_signal(Vec::<String>::new);
  let mut skipped = use_signal(Vec::<(String, Reason)>::new);
  let mut disabled = use_signal(|| false);
  let mut add_files = move |batch: Vec<FileData>| {
    let mut errors = skipped.write();
    errors.clear();
    for file in batch {
      let name = file.name();
      let supported = name.rfind('.').is_some_and(|i| {
        i > 0 && ACCEPT.split(',').any(|ext| name[i..].eq_ignore_ascii_case(ext))
      });
      if !supported {
        errors.push((name, Reason::Format));
      } else if file.size() > 10_000_000 {
        errors.push((name, Reason::Size));
      } else {
        files.write().push(name);
      }
    }
  };
  let count = files.read().len();

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "grid w-full max-w-md grid-cols-1 gap-3 wrap-anywhere",
      FileDropzone {
        disabled: disabled(),
        class: "p-[min(5%,1.5rem)]",
        role: "group",
        "aria-labelledby": "file-dropzone-title",
        on_files: add_files,
        div { class: "grid grid-cols-1 gap-2",
          p { id: "file-dropzone-title", class: "font-medium text-foreground",
            if zh { "拖放文件" } else { "Drop files here" }
          }
          p { id: "file-dropzone-hint", class: "text-xs text-balance",
            if zh { "支持 PDF、PNG 和 JSON，每个文件不超过 10 MB。" }
            else { "PDF, PNG or JSON, up to 10 MB per file." }
          }
          Label {
            r#for: "file-dropzone-picker",
            class: "relative mx-auto mt-1 flex min-h-11 max-w-full items-center justify-center rounded-md border border-border bg-background px-3 py-2 leading-normal focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-[color:var(--dxui-focus,var(--foreground))]",
            if zh { "选择文件" } else { "Choose files" }
            FileInput {
              id: "file-dropzone-picker",
              class: "absolute inset-0 h-full opacity-0 disabled:opacity-0",
              "aria-describedby": "file-dropzone-hint",
              accept: ACCEPT,
              multiple: true,
              disabled: disabled(),
              onchange: move |event: FormEvent| add_files(event.files()),
            }
          }
        }
      }
      div { class: "flex flex-wrap items-center justify-between gap-2",
        p { class: "text-sm", role: "status",
          if zh { "已选择 {count} 个文件" } else { "{count} selected" }
        }
        Button {
          r#type: "button",
          size: ButtonSize::Xs,
          variant: ButtonVariant::Outline,
          class: "h-auto py-1.5",
          onclick: move |_| disabled.toggle(),
          if disabled() {
            if zh { "启用拖放区" } else { "Enable dropzone" }
          } else if zh { "禁用拖放区" } else { "Disable dropzone" }
        }
      }
      if count > 0 {
        ul { class: "flex flex-wrap gap-1.5", "aria-label": if zh { "已选择的文件" } else { "Selected files" },
          for (i, name) in files.read().iter().enumerate() {
            li { key: "{i}", class: "max-w-full",
              Badge { style: BadgeStyle::Soft, class: "max-w-full", bdi { "{name}" } }
            }
          }
        }
      }
      div { "aria-live": "polite", class: "empty:sr-only",
        if !skipped.read().is_empty() {
          ul {
            "aria-label": if zh { "已跳过的文件" } else { "Skipped files" },
            class: "grid grid-cols-1 gap-1 border-s-2 border-destructive ps-3 text-sm",
            for (i, (name, reason)) in skipped.read().iter().enumerate() {
              li { key: "{i}",
                bdi { class: "font-medium", "{name}" }
                " — "
                span { class: "inline-block max-w-full",
                  match (reason, zh) {
                    (Reason::Format, true) => "不支持的格式",
                    (Reason::Format, false) => "Unsupported format",
                    (Reason::Size, true) => "超过 10 MB",
                    (Reason::Size, false) => "Over 10 MB",
                  }
                }
              }
            }
          }
        }
      }
    }
  }
}
