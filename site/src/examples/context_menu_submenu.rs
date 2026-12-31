use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuLabel,
  ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuSeparator, ContextMenuSub,
  ContextMenuSubContent, ContextMenuSubTrigger, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuSubmenuDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut anchor = use_signal(|| None);
  let mut button = use_signal(|| None::<Rc<MountedData>>);
  let actions = if zh { "画布操作" } else { "Canvas actions" };
  let mut light = use_signal(|| 0_usize);
  let mut zoom = use_signal(|| "100".to_string());
  let names = if zh { ["晨光", "正午", "暮色"] } else { ["Dawn", "Noon", "Dusk"] };
  let (sky, sun, far, near, lake) = [
    ("#ffdbaf", "#fff7d0", "#d88465", "#754661", "#e9a387"),
    ("#a9def3", "#fffad6", "#5398ad", "#16475d", "#6fc3c5"),
    ("#6666a2", "#ffce8a", "#564b83", "#242644", "#9277a7"),
  ][light()];
  let scale = match zoom.read().as_str() {
    "75" => 0.75,
    "150" => 1.5,
    _ => 1.0,
  };

  rsx! {
    ContextMenu {
      open: open(),
      on_open_change: move |next| {
        // A new context event uses its own pointer or keyboard coordinates.
        anchor.set(None);
        open.set(next);
      },
      ContextMenuTrigger { class: "mx-auto max-w-sm rounded-lg border border-border bg-card p-[8px] text-card-foreground",
        svg {
          class: "w-full rounded-md",
          role: "img",
          "aria-label": if zh { "雪山下的湖泊" } else { "Lake below a snowy ridge" },
          view_box: "0 0 320 144",
          rect { width: "320", height: "144", fill: sky }
          g { transform: "translate(160 72) scale({scale}) translate(-160 -72)",
            circle { cx: "214", cy: "53", r: "23", fill: sun }
            path { d: "M-60 80L35 49 90 77 132 57 192 84 270 50 380 89V104H-60Z", fill: far }
            path { d: "M-60 89L20 76 96 27 147 75 168 69 238 102H-60Z", fill: near }
            path { d: "M56 53L96 27 123 52 101 43 93 50 88 42Z", fill: sun }
            path { d: "M-60 99H380V190H-60Z", fill: lake }
            path { d: "M180 103h60m-48 6h33m-21 6h28m-38 7h20", stroke: sun, stroke_width: "2" }
            path { d: "M380 65L313 74 266 98 296 105 228 116 380 126ZM-60 100L108 125 67 129 380 170V200H-60Z", fill: near }
          }
        }
        div { class: "flex items-center justify-between gap-[8px] pt-[8px] ps-1",
          p { role: "status", class: "text-sm font-medium tabular-nums wrap-anywhere",
            "{names[light()]} · {zoom}%"
          }
          span {
            class: "shrink-0",
            // Keep focus on dismissal and suppress the subsequent synthetic click.
            onmousedown: move |event| event.prevent_default(),
            ontouchend: move |event| event.prevent_default(),
            button {
              ontouchend: move |event| event.stop_propagation(),
              r#type: "button",
              // Let the menu's outside press dismiss it without reopening on click.
              class: "group block p-[4px] aria-expanded:pointer-events-none focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
              "aria-label": actions,
              "aria-haspopup": "menu",
              "aria-expanded": open().to_string(),
              title: actions,
              onmounted: move |event| button.set(Some(event.data())),
              onclick: move |_| async move {
                let Some(target) = button() else { return };
                let _ = target.set_focus(true).await;
                if let Ok(rect) = target.get_client_rect().await {
                  anchor.set(Some(rect));
                  open.set(true);
                }
              },
              span {
                "aria-hidden": "true",
                class: "grid size-[40px] place-items-center rounded-md border border-border bg-background text-[22px] leading-none group-hover:bg-accent group-hover:text-accent-foreground",
                "⋯"
              }
            }
          }
        }
      }
      ContextMenuContent {
        anchor_point: anchor().map(|rect| (rect.center().x, rect.center().y)),
        side_offset: anchor().map_or(0, |rect| (rect.size.height / 2.0).ceil() as i32 + 12),
        "aria-label": actions,
        ContextMenuGroup {
          ContextMenuSub {
            ContextMenuSubTrigger { if zh { "光线" } else { "Light" } }
            ContextMenuSubContent {
              for (index, name) in names.into_iter().enumerate() {
                ContextMenuItem { key: "{index}", onclick: move |_| light.set(index), "{name}" }
              }
            }
          }
        }
        ContextMenuSeparator {}
        ContextMenuLabel { class: "ps-8", if zh { "缩放" } else { "Zoom" } }
        ContextMenuRadioGroup { value: Some(zoom()), on_value_change: move |next| zoom.set(next),
          for percent in ["75", "100", "150"] {
            ContextMenuRadioItem { key: "{percent}", value: percent, "{percent}%" }
          }
        }
      }
    }
  }
}
