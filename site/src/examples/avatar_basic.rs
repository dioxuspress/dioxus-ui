use dioxus::prelude::*;
use dioxus_shadcn::{Avatar, AvatarFallback, AvatarImage};

// A small landscape keeps the profile photo available offline.
const PHOTO: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Cpath fill='%23ffddad' d='M0 0h64v64H0z'/%3E%3Ccircle fill='%23f27453' cx='40' cy='22' r='11'/%3E%3Cpath fill='%23369489' d='M0 38L20 20 64 54V64H0Z'/%3E%3Cpath fill='%23184149' d='M0 52L64 28V64H0Z'/%3E%3C/svg%3E";

#[component]
pub fn AvatarBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut show = use_signal(|| true);
  rsx! {
    div { class: "flex flex-wrap items-center justify-center gap-4 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: "flex flex-wrap items-center justify-center gap-3",
        // The adjacent name identifies the person in both states.
        span { "aria-hidden": "true",
          Avatar { class: "size-12",
            if show() {
              AvatarImage { src: PHOTO, alt: "" }
            }
            AvatarFallback { class: "bg-primary text-primary-foreground",
              if zh { "陈" } else { "MC" }
            }
          }
        }
        span { class: "text-sm font-medium", if zh { "陈米拉" } else { "Mira Chen" } }
      }
      button {
        r#type: "button",
        class: "min-h-[44px] rounded-md border border-border bg-background px-3 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
        onclick: move |_| show.toggle(),
        match (zh, show()) {
          (true, true) => "隐藏照片",
          (true, false) => "显示照片",
          (false, true) => "Hide photo",
          (false, false) => "Show photo",
        }
      }
    }
  }
}
