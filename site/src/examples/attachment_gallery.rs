use dioxus::prelude::*;
use dioxus_shadcn::{
  Attachment, AttachmentContent, AttachmentDescription, AttachmentGroup, AttachmentMedia,
  AttachmentMediaVariant, AttachmentOrientation, AttachmentSize, AttachmentState, AttachmentTitle,
};

#[component]
pub fn AttachmentGalleryDemo(#[props(default)] zh: bool) -> Element {
  let rows = [
    (
      "MD",
      "CHANGELOG.md",
      AttachmentSize::Xs,
      AttachmentState::Idle,
      if zh { "待上传" } else { "Pending" },
      "18 KB",
    ),
    (
      "RS",
      "components.rs",
      AttachmentSize::Sm,
      AttachmentState::Done,
      if zh { "已完成" } else { "Complete" },
      "42 KB",
    ),
  ];

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container mx-auto grid max-w-xl grid-cols-1 gap-4 wrap-anywhere",
      div { class: "grid grid-cols-1 gap-2",
        for (ext, name, size, state, status, file_size) in rows {
          Attachment {
            key: "{name}", size, state,
            class: "gap-2 p-[min(4%,0.75rem)] @max-[12em]:flex-col @max-[12em]:items-stretch",
            AttachmentMedia { variant: AttachmentMediaVariant::Icon, class: "@max-[12em]:h-7",
              span { class: "text-xs font-semibold", "aria-hidden": "true", "{ext}" }
            }
            AttachmentContent {
              AttachmentTitle { class: "whitespace-normal", "{name}" }
              AttachmentDescription { class: "line-clamp-none text-foreground text-balance",
                "{status} · "
                span { class: "inline-block", "{file_size}" }
              }
            }
          }
        }
      }
      AttachmentGroup { class: "grid grid-cols-1 gap-3 @[22em]:grid-cols-2",
        Attachment {
          class: "gap-2 p-[min(4%,0.75rem)]",
          orientation: AttachmentOrientation::Vertical,
          state: AttachmentState::Idle,
          AttachmentMedia { variant: AttachmentMediaVariant::Image, class: "h-24 w-full bg-primary/10",
            svg {
              class: "size-full text-primary", "aria-hidden": "true",
              view_box: "0 0 200 100", preserve_aspect_ratio: "xMidYMid slice", fill: "currentColor",
              circle { cx: "128", cy: "34", r: "12" }
              path { d: "M0 80 63 22 143 100H0Z", opacity: "0.4" }
              path { d: "M0 90 48 64 94 86 154 43 200 76V100H0Z", opacity: "0.7" }
            }
          }
          AttachmentContent {
            AttachmentTitle { class: "whitespace-normal", "hero-preview.png" }
            AttachmentDescription { class: "line-clamp-none text-foreground", "1280 × 720" }
          }
        }
        Attachment {
          class: "gap-2 p-[min(4%,0.75rem)]",
          orientation: AttachmentOrientation::Vertical,
          state: AttachmentState::Done,
          AttachmentMedia { variant: AttachmentMediaVariant::Image, class: "h-24 w-full gap-1",
            for color in ["bg-primary", "bg-info", "bg-success", "bg-warning"] {
              span { key: "{color}", class: "h-10 w-1/6 rounded-sm {color}" }
            }
          }
          AttachmentContent {
            AttachmentTitle { class: "whitespace-normal", "theme-tokens.svg" }
            AttachmentDescription { class: "line-clamp-none text-foreground", if zh { "已验证" } else { "Verified" } }
          }
        }
      }
    }
  }
}
