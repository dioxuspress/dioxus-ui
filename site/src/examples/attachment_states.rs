use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
  AttachmentGroup, AttachmentMedia, AttachmentState, AttachmentTitle, AttachmentTrigger,
};

const FILES: [(&str, &str, &str, AttachmentState); 4] = [
  ("report.pdf", "Uploaded 2.4 MB", "已上传 · 2.4 MB", AttachmentState::Done),
  ("photo.png", "Uploading · 60%", "上传中 · 60%", AttachmentState::Uploading),
  ("notes.txt", "Scanning", "扫描中", AttachmentState::Processing),
  ("archive.zip", "Upload failed", "上传失败", AttachmentState::Error),
];
const RESTORE: usize = FILES.len();

#[component]
pub fn AttachmentStatesDemo(#[props(default)] zh: bool) -> Element {
  let mut files = use_signal(|| (0..FILES.len()).collect::<Vec<_>>());
  let mut buttons = use_signal(|| vec![None::<Rc<MountedData>>; FILES.len() + 1]);
  let mut pending = use_signal(|| None::<usize>);

  // A restored row gets a new button. Wait for its mount before moving focus.
  use_effect(move || {
    if let Some(i) = pending()
      && let Some(button) = buttons.read()[i].clone()
    {
      pending.set(None);
      spawn(async move {
        use dioxus::html::{ScrollBehavior, ScrollLogicalPosition, ScrollToOptions};
        let _ = button.set_focus(true).await;
        // After a row disappears WebKit can leave the new focus behind a sticky header.
        let _ = button
          .scroll_to_with_options(ScrollToOptions {
            behavior: ScrollBehavior::Instant,
            horizontal: ScrollLogicalPosition::Nearest,
            vertical: ScrollLogicalPosition::Nearest,
          })
          .await;
      });
    }
  });

  let remove = if zh { "移除" } else { "Remove" };
  // Keep the copied example usable with the published 0.11.0 buttons.
  let focus = "focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]";
  let rows = files().into_iter().map(|i| (i, FILES[i]));
  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      role: "group",
      "aria-label": if zh { "附件" } else { "Attachments" },
      class: "@container mx-auto max-w-xl wrap-anywhere [&_button:focus-visible]:outline-hidden motion-reduce:**:transition-none in-[[data-dxui-motion=off]]:**:transition-none",
      AttachmentGroup { class: "flex-col",
        for (i, (name, en, cn, state)) in rows {
          Attachment {
            key: "{name}", state,
            class: "gap-2 p-[min(4%,0.75rem)] @max-[13em]:flex-col @max-[13em]:items-stretch",
            AttachmentMedia { class: "@max-[18em]:hidden",
              svg { class: "size-5", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", "aria-hidden": "true",
                path { d: "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" }
                path { d: "M14 3v5h5" }
              }
            }
            AttachmentContent {
              AttachmentTitle { class: "whitespace-normal", "{name}" }
              AttachmentDescription { class: "line-clamp-none text-foreground text-balance", if zh { "{cn}" } else { "{en}" } }
            }
            AttachmentActions {
              AttachmentAction {
                class: "{focus} relative min-w-14 scroll-mt-20 scroll-mb-2 bg-background text-foreground after:absolute after:inset-0 @max-[13em]:w-full",
                attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
                  buttons.write()[i] = Some(event.data());
                })],
                "aria-label": "{remove} {name}",
                onclick: move |_| {
                  buttons.write()[i] = None;
                  let mut remaining = files.write();
                  remaining.retain(|&id| id != i);
                  let next = remaining.iter().find(|&&id| id > i).or(remaining.last());
                  pending.set(Some(next.copied().unwrap_or(RESTORE)));
                },
                "{remove}"
              }
            }
          }
        }
      }
      AttachmentTrigger {
        class: "{focus} mt-3 w-full scroll-mt-20 scroll-mb-2 text-balance",
        disabled: files.read().len() == FILES.len(),
        attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
          buttons.write()[RESTORE] = Some(event.data());
        })],
        onclick: move |_| {
          pending.set((0..FILES.len()).find(|i| !files.read().contains(i)));
          files.set((0..FILES.len()).collect());
        },
        if zh { "恢复文件" } else { "Restore files" }
      }
    }
  }
}
