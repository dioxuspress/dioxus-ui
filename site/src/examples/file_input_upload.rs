use dioxus::prelude::*;
use dioxus_shadcn::{FileInput, Label};

#[component]
pub fn FileInputUploadDemo(#[props(default)] zh: bool) -> Element {
  let mut names = use_signal(Vec::<String>::new);

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container grid w-full max-w-sm grid-cols-1 gap-2 px-1 wrap-anywhere",
      Label { r#for: "file-input-documents", if zh { "文档" } else { "Documents" } }
      FileInput {
        id: "file-input-documents",
        class: "focus-visible:outline-hidden focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] @max-[18rem]:pe-0 @max-[18rem]:file:w-full @max-[18rem]:file:border-0 @max-[18rem]:file:px-1",
        multiple: true,
        accept: ".pdf,.md,.txt",
        "aria-describedby": "file-input-hint",
        onchange: move |event: FormEvent| {
          names.set(event.files().iter().map(|file| file.name()).collect());
        },
      }
      p { id: "file-input-hint", class: "text-sm text-muted-foreground",
        if zh { "可多选 PDF、Markdown 或文本文件。" } else { "Choose one or more PDF, Markdown or text files." }
      }
      div { role: "status", class: "text-sm",
        if names.read().is_empty() {
          p { class: "@[18rem]:hidden", if zh { "尚未选择文件" } else { "No files selected" } }
        } else {
          ul { class: "list-disc ps-5",
            for (i, name) in names.read().iter().enumerate() {
              li { key: "{i}", bdi { "{name}" } }
            }
          }
        }
      }
    }
  }
}
