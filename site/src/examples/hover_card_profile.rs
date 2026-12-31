use dioxus::prelude::*;
use dioxus_shadcn::{
  HoverCard, HoverCardContent, HoverCardDescription, HoverCardHeader, HoverCardSide,
  HoverCardTitle, HoverCardTrigger,
};

#[component]
pub fn HoverCardProfileDemo(#[props(default)] zh: bool) -> Element {
  let focus = "focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]";
  let description = if zh {
    "用 Rust 开发网页、桌面和移动应用。"
  } else {
    "Build web, desktop and mobile apps in Rust."
  };

  rsx! {
    div { class: "mx-auto grid max-w-xs justify-items-center gap-1 text-sm wrap-anywhere",
      HoverCard {
        HoverCardTrigger {
          href: "https://dioxuslabs.com",
          class: "inline-flex min-h-11 max-w-full items-center gap-2 rounded-md px-1 font-semibold underline underline-offset-4 hover:text-primary {focus}",
          svg {
            "aria-hidden": "true",
            class: "size-8 shrink-0 text-primary",
            view_box: "0 0 32 32",
            fill: "currentColor",
            path { d: "M16 2 30 9 16 16 2 9Z" }
            path { opacity: "0.7", d: "M2 13 16 20 30 13V17L16 24 2 17Z" }
            path { opacity: "0.45", d: "M2 20 16 27 30 20V24L16 31 2 24Z" }
          }
          span { dir: "ltr", "@dioxus" }
        }
        HoverCardContent {
          side: HoverCardSide::Top,
          class: "max-w-[calc(100vw-16px)] max-h-[min(calc(100dvh-16px),var(--dxui-available-height,100dvh))] overflow-auto wrap-anywhere p-[12px] focus-visible:ring-0 focus-visible:outline-solid {focus}",
          HoverCardHeader { class: "gap-[4px]",
            HoverCardTitle { "Dioxus" }
            HoverCardDescription { class: "leading-tight", "{description}" }
          }
        }
      }
      details { class: "group min-w-0",
        summary {
          class: "mx-auto flex min-h-11 w-fit max-w-full cursor-pointer items-center gap-2 rounded-md px-2 font-medium text-muted-foreground hover:bg-accent hover:text-accent-foreground {focus}",
          if zh { "项目简介" } else { "Project details" }
          svg {
            "aria-hidden": "true",
            class: "size-4 shrink-0 group-open:rotate-180",
            view_box: "0 0 16 16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.5",
            path { d: "m3 6 5 5 5-5" }
          }
        }
        p { class: "mt-2 border-t border-border pt-3", "{description}" }
      }
    }
  }
}
