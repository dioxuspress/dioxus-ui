use dioxus::prelude::*;
use dioxus_shadcn::{Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator, ToolbarToggle};

#[derive(Clone, Copy)]
struct Canvas {
  grid: bool,
  snap: bool,
  fit: bool,
}

#[component]
pub fn ToolbarWorkbenchDemo(#[props(default)] zh: bool) -> Element {
  let mut canvas = use_signal(|| Canvas { grid: true, snap: false, fit: false });
  let mut history = use_signal(Vec::new);
  let mut undone = use_signal(Vec::new);
  let state = canvas();
  let mut change = move |next| {
    history.write().push(canvas());
    undone.write().clear();
    canvas.set(next);
  };
  let zoom = if state.fit { 100 } else { 150 };
  let grid = match (zh, state.grid) {
    (true, true) => "网格开启",
    (true, false) => "网格关闭",
    (false, true) => "Grid on",
    (false, false) => "Grid off",
  };
  let snap = match (zh, state.snap) {
    (true, true) => "吸附开启",
    (true, false) => "吸附关闭",
    (false, true) => "Snap on",
    (false, false) => "Snap off",
  };
  // Leave room for short Touch labels on 0.11.0 as well.
  let action = "min-w-[max(48px,2.75rem)] aria-disabled:cursor-not-allowed aria-disabled:opacity-50";
  let toggle = "min-w-[max(48px,2.75rem)] aria-pressed:bg-primary aria-pressed:text-primary-foreground";

  rsx! {
    div { class: "@container mx-auto flex max-w-md flex-col items-center gap-3",
      Toolbar { class: "max-w-full justify-center gap-0.5", "aria-label": if zh { "画布工具" } else { "Canvas controls" },
        ToolbarGroup { class: "flex-wrap justify-center gap-0.5", "aria-label": if zh { "操作历史" } else { "History" },
          // Keep focus on the action when its stack becomes empty.
          ToolbarButton {
            class: action,
            "aria-disabled": history.read().is_empty().to_string(),
            onclick: move |_| {
              if let Some(previous) = history.write().pop() {
                undone.write().push(canvas());
                canvas.set(previous);
              }
            },
            if zh { "撤销" } else { "Undo" }
          }
          ToolbarButton {
            class: action,
            "aria-disabled": undone.read().is_empty().to_string(),
            onclick: move |_| {
              if let Some(next) = undone.write().pop() {
                history.write().push(canvas());
                canvas.set(next);
              }
            },
            if zh { "重做" } else { "Redo" }
          }
        }
        ToolbarSeparator { class: "hidden @[20em]:block" }
        ToolbarGroup { class: "flex-wrap justify-center gap-0.5", "aria-label": if zh { "对齐辅助" } else { "Guides" },
          ToolbarToggle {
            class: toggle,
            pressed: state.grid,
            onclick: move |_| change(Canvas { grid: !state.grid, ..state }),
            if zh { "网格" } else { "Grid" }
          }
          ToolbarToggle {
            class: toggle,
            pressed: state.snap,
            onclick: move |_| change(Canvas { snap: !state.snap, ..state }),
            if zh { "吸附" } else { "Snap" }
          }
        }
        ToolbarSeparator { class: "hidden @[20em]:block" }
        ToolbarButton {
          class: action,
          onclick: move |_| change(Canvas { fit: !state.fit, ..state }),
          if state.fit {
            if zh { "放大" } else { "Zoom" }
          } else if zh { "适配" } else { "Fit" }
        }
      }
      svg {
        class: "w-full rounded-md border border-border bg-muted/30 text-primary",
        view_box: if state.fit { "0 0 336 144" } else { "56 24 224 96" },
        "aria-hidden": "true",
        if state.grid {
          g { stroke: "currentColor", opacity: "0.14", stroke_width: "0.6",
            for x in (0..=336).step_by(16) {
              line { key: "x{x}", x1: "{x}", y1: "0", x2: "{x}", y2: "144" }
            }
            for y in (0..=144).step_by(16) {
              line { key: "y{y}", x1: "0", y1: "{y}", x2: "336", y2: "{y}" }
            }
          }
        }
        if state.snap {
          path { d: "M144 0V144M0 48H336", stroke: "currentColor", stroke_dasharray: "3 3" }
        }
        g { transform: if state.snap { "translate(144 48)" } else { "translate(151 41)" },
          rect { width: "48", height: "48", rx: "6", fill: "currentColor" }
          circle { cx: "33", cy: "14", r: "5", class: "fill-primary-foreground" }
          path { d: "M5 38 17 16 27 31 33 24 43 38Z", class: "fill-primary-foreground" }
          for (x, y) in [(0, 0), (48, 0), (0, 48), (48, 48)] {
            rect { key: "{x}-{y}", x: "{x - 2}", y: "{y - 2}", width: "4", height: "4",
              stroke: "currentColor", class: "fill-background" }
          }
        }
      }
      p { role: "status", class: "flex flex-wrap justify-center gap-x-4 gap-y-1 text-sm whitespace-nowrap text-muted-foreground tabular-nums",
        span { "{grid}" }
        span { " {snap} " }
        span { "{zoom}%" }
      }
    }
  }
}
