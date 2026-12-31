use dioxus::prelude::*;
use dioxus_shadcn::{ScrollArea, ScrollAreaContent, ScrollAreaViewport};

#[component]
pub fn ScrollAreaTagsDemo(#[props(default)] zh: bool) -> Element {
  let title = if zh { "版本标签" } else { "Versions" };
  let count = 30;

  rsx! {
    ScrollArea {
      class: "mx-auto grid h-56 w-48 max-w-full grid-cols-1 grid-rows-[auto_minmax(0,1fr)] rounded-lg border border-border bg-card text-card-foreground",
      div { class: "flex flex-wrap items-center justify-between gap-x-2 border-b border-border bg-muted/50 px-[min(6%,1rem)] py-2",
        p { class: "text-sm font-semibold", "{title}" }
        span { class: "text-xs text-muted-foreground tabular-nums", "{count}" }
      }
      ScrollAreaViewport { class: "rounded-t-none", role: "region", aria_label: title,
        ScrollAreaContent { class: "px-[min(6%,1rem)]",
          ul { role: "list", class: "divide-y divide-border font-mono text-sm",
            for version in (1..=count).rev() {
              li { key: "{version}", class: "py-2", "v0.{version}.0" }
            }
          }
        }
      }
    }
  }
}
