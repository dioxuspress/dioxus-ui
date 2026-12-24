use dioxus::prelude::*;
use dioxus_shadcn::{Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator, ToolbarToggle};

#[component]
pub fn ToolbarWorkbenchDemo() -> Element {
  let mut grid = use_signal(|| true);
  let mut snap = use_signal(|| false);
  let mut status = use_signal(|| "Ready".to_string());

  rsx! {
    div { class: "flex flex-col items-start gap-3 p-4",
      Toolbar { "aria-label": "Canvas controls",
        ToolbarGroup { "aria-label": "History",
          ToolbarButton { onclick: move |_| status.set("Undo".to_string()), "Undo" }
          ToolbarButton { onclick: move |_| status.set("Redo".to_string()), "Redo" }
        }
        ToolbarSeparator {}
        ToolbarGroup { "aria-label": "Overlays",
          ToolbarToggle {
            pressed: grid(),
            onclick: move |_| {
              let next = !grid();
              grid.set(next);
              status.set(if next { "Grid on".to_string() } else { "Grid off".to_string() });
            },
            "Grid"
          }
          ToolbarToggle {
            pressed: snap(),
            onclick: move |_| {
              let next = !snap();
              snap.set(next);
              status.set(if next { "Snap on".to_string() } else { "Snap off".to_string() });
            },
            "Snap"
          }
        }
        ToolbarSeparator {}
        ToolbarButton { onclick: move |_| status.set("Fitted canvas".to_string()), "Fit" }
      }
      p { class: "text-xs text-muted-foreground", "Action: {status()}" }
    }
  }
}
