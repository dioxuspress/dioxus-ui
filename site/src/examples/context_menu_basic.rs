use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuItem, ContextMenuSeparator,
  ContextMenuShortcut, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut anchor = use_signal(|| None);
  let mut button = use_signal(|| None::<Rc<MountedData>>);
  let actions = if zh { "文件操作" } else { "File actions" };
  let mut starred = use_signal(|| false);
  let mut copied = use_signal(|| false);

  rsx! {
    ContextMenu {
      open: open(),
      on_open_change: move |next| {
        // A new context event uses its own pointer or keyboard coordinates.
        anchor.set(None);
        open.set(next);
      },
      ContextMenuTrigger {
        class: "@container mx-auto flex max-w-sm items-start gap-[8px] rounded-lg border border-border bg-card p-[8px] text-sm text-card-foreground",
        div { role: "status", class: "min-w-0 flex-1 wrap-anywhere",
          div { class: "flex items-center gap-2 p-1",
            svg {
              "aria-hidden": "true",
              class: "hidden size-7 shrink-0 text-primary @[13em]:block",
              view_box: "0 0 24 24",
              fill: "none",
              stroke: "currentColor",
              stroke_width: "1.5",
              stroke_linejoin: "round",
              path { d: "M5 2h9l5 5v15H5z M14 2v6h5 M8 12h8 M8 16h5" }
            }
            div {
              p { class: "font-semibold", if zh { "野外笔记" } else { "Field notes" } }
              p { class: "text-xs text-muted-foreground",
                if starred() {
                  if zh { "★ 已加星" } else { "★ Starred" }
                } else if zh { "文本文件" } else { "Text file" }
              }
            }
          }
          if copied() {
            p { class: "mt-2 border-t border-border px-1 pt-2",
              if zh { "野外笔记副本" } else { "Field notes copy" }
            }
          }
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
            "aria-keyshortcuts": "s",
            onkeydown: move |event| {
              if event.modifiers().is_empty() && event.key() == Key::Character("s".into())
                && !event.is_composing() && !event.is_auto_repeating()
              {
                starred.toggle();
              }
            },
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
      ContextMenuContent {
        anchor_point: anchor().map(|rect| (rect.center().x, rect.center().y)),
        side_offset: anchor().map_or(0, |rect| (rect.size.height / 2.0).ceil() as i32 + 12),
        "aria-label": actions,
        ContextMenuItem { disabled: copied(), onclick: move |_| copied.set(true),
          if zh { "创建副本" } else { "Duplicate" }
        }
        ContextMenuCheckboxItem { checked: starred(), onclick: move |_| starred.toggle(),
          if zh { "加星" } else { "Star" }
          ContextMenuShortcut { "S" }
        }
        ContextMenuSeparator {}
        ContextMenuItem { destructive: true, disabled: !copied(), onclick: move |_| copied.set(false),
          if zh { "删除副本" } else { "Delete copy" }
        }
      }
    }
  }
}
