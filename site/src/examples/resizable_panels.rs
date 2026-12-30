use dioxus::prelude::*;
use dioxus_shadcn::{
  LayoutOrientation, ResizableHandle, ResizablePanel, ResizablePanelGroup, ResizablePanelState,
  resizable_resize_pair,
};

#[component]
pub fn ResizablePanelsDemo(#[props(default)] zh: bool) -> Element {
  let mut panels =
    use_signal(|| (ResizablePanelState::new(35.0, 20.0, 80.0), ResizablePanelState::new(65.0, 20.0, 80.0)));

  rsx! {
    ResizablePanelGroup {
      lang: if zh { "zh" } else { "en" },
      class: "h-40 max-w-md overflow-hidden rounded-md border border-border bg-background text-sm font-medium",
      orientation: LayoutOrientation::Horizontal,
      ResizablePanel {
        id: "resizable-panels-files",
        class: "@container grid place-items-center bg-muted/50",
        size: panels().0.size,
        span { class: "leading-none @max-[3rem]:[writing-mode:vertical-rl]",
          if zh { "文件" } else { "Files" }
        }
      }
      ResizableHandle {
        class: "after:w-[44px] before:absolute before:h-7 before:w-[4px] before:rounded-full before:bg-muted-foreground forced-colors:before:hidden forced-colors:[background-color:CanvasText] forced-colors:focus-visible:[outline:2px_solid_Highlight]",
        orientation: LayoutOrientation::Horizontal,
        "aria-controls": "resizable-panels-files",
        "aria-label": if zh { "调整文件面板宽度" } else { "Resize the files panel" },
        "aria-valuetext": format!("{:.0}%", panels().0.size),
        value: panels().0.size,
        min: 20.0,
        max: 80.0,
        on_resize: move |delta| {
          let (first, second) = panels();
          panels.set(resizable_resize_pair(first, second, delta));
        },
      }
      ResizablePanel { class: "@container grid place-items-center", size: panels().1.size,
        span { class: "leading-none @max-[3rem]:[writing-mode:vertical-rl]",
          if zh { "编辑器" } else { "Editor" }
        }
      }
    }
  }
}
