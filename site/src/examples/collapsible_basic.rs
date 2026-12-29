use dioxus::prelude::*;
use dioxus_shadcn::{Collapsible, CollapsibleContent, CollapsibleTrigger};

#[component]
pub fn CollapsibleBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let (show, hide) = if zh { ("展开另 2 个", "收起") } else { ("Show 2 more", "Show less") };
  let row = "rounded-md border border-border px-3 py-2 font-mono text-sm wrap-anywhere";

  rsx! {
    // The app reads `open` for the trigger label, so it controls the root.
    Collapsible {
      class: "mx-auto w-full max-w-sm wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      open: open(),
      on_open_change: move |next| open.set(next),
      div { class: "flex flex-wrap items-center justify-between gap-2",
        span { class: "text-sm font-semibold",
          if zh { "@ada 收藏了 3 个仓库" } else { "@ada starred 3 repositories" }
        }
        CollapsibleTrigger {
          class: "grid grid-cols-1 justify-items-center bg-muted px-2 py-1.5 text-center hover:text-foreground hover:underline",
          // Both labels size the same cell so the button stays under the pointer.
          span { class: "col-start-1 row-start-1", class: if open() { "invisible" }, "{show}" }
          span { class: "col-start-1 row-start-1", class: if !open() { "invisible" }, "{hide}" }
        }
      }
      div { class: row, "dioxus-shadcn" }
      CollapsibleContent {
        div { class: "grid gap-2",
          div { class: row, "dioxus" }
          div { class: row, "tailwindcss" }
        }
      }
    }
  }
}
