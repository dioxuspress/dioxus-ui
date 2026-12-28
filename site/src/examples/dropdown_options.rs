use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Dropdown, DropdownAlign, DropdownCheckboxItem, DropdownContent,
  DropdownLabel, DropdownRadioGroup, DropdownRadioItem, DropdownSeparator, DropdownShortcut,
  DropdownTrigger, button_class, use_density,
};

#[component]
pub fn DropdownOptionsDemo(#[props(default)] zh: bool) -> Element {
  let mut status_bar = use_signal(|| true);
  let mut minimap = use_signal(|| false);
  let mut panel = use_signal(|| "bottom".to_string());
  let right = panel.read().as_str() == "right";

  rsx! {
    div {
      class: "mx-auto grid max-w-sm grid-cols-1 gap-3",
      onkeydown: move |event| {
        if event.modifiers() == Modifiers::CONTROL && event.key() == Key::Character("/".into())
          && !event.is_composing() && !event.is_auto_repeating()
        {
          event.prevent_default();
          status_bar.toggle();
        }
      },
      div { class: "flex flex-wrap items-center justify-between gap-2",
        code { class: "text-sm", "main.rs" }
        Dropdown {
          DropdownTrigger {
            class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), "gap-2 px-3"),
            "aria-keyshortcuts": "Control+/",
            if zh { "视图" } else { "View" }
            span { "aria-hidden": "true", class: "size-2 -translate-y-0.5 rotate-45 border-r-2 border-b-2" }
          }
          // Keep the copied example scrollable with the published 0.11.0 styles.
          DropdownContent {
            align: DropdownAlign::End,
            class: "w-[min(14rem,calc(100vw-16px))] max-h-[calc(100dvh-16px)] overflow-y-auto",
            DropdownLabel { class: "ps-8", if zh { "外观" } else { "Appearance" } }
            DropdownCheckboxItem {
              checked: status_bar(),
              onclick: move |_| status_bar.toggle(),
              if zh { "状态栏" } else { "Status bar" }
              DropdownShortcut { "Ctrl+/" }
            }
            DropdownCheckboxItem { checked: minimap(), onclick: move |_| minimap.toggle(),
              if zh { "缩略图" } else { "Minimap" }
            }
            DropdownSeparator {}
            DropdownLabel { class: "ps-8", if zh { "面板位置" } else { "Panel position" } }
            DropdownRadioGroup { value: Some(panel()), on_value_change: move |next| panel.set(next),
              DropdownRadioItem { value: "bottom", if zh { "底部" } else { "Bottom" } }
              DropdownRadioItem { value: "right", if zh { "右侧" } else { "Right" } }
            }
          }
        }
      }
      div { "aria-hidden": "true", class: "overflow-hidden rounded-md border border-border",
        div { class: if right { "flex" } else { "flex flex-col" },
          div { class: "flex min-w-0 flex-1 gap-3 p-3",
            div { class: "grid flex-1 gap-1.5",
              div { class: "h-1 w-2/3 rounded-full bg-primary" }
              div { class: "ms-[12%] h-1 w-1/2 rounded-full bg-muted-foreground/50" }
              div { class: "ms-[12%] h-1 w-3/4 rounded-full bg-muted-foreground/50" }
              div { class: "h-1 w-1/4 rounded-full bg-primary" }
            }
            if minimap() {
              div { class: "w-1/5 border-s border-border ps-1",
                for width in ["w-2/3", "w-1/2", "w-3/4", "w-1/4"] {
                  div { class: "{width} mb-px h-px bg-muted-foreground" }
                }
              }
            }
          }
          div { class: if right { "w-1/3 bg-muted p-2" } else { "bg-muted p-2" },
            code { class: "text-xs text-muted-foreground", ">_" }
          }
        }
        if status_bar() {
          div { class: "bg-primary px-2 py-1 text-end text-xs text-primary-foreground", "UTF-8" }
        }
      }
      p { role: "status", class: "sr-only",
        if zh {
          if right { "面板在右侧" } else { "面板在底部" }
          if status_bar() { "，显示状态栏" } else { "，隐藏状态栏" }
          if minimap() { "，显示缩略图" } else { "，隐藏缩略图" }
        } else {
          if right { "Panel on right" } else { "Panel at bottom" }
          if status_bar() { ", status bar on" } else { ", status bar off" }
          if minimap() { ", minimap on" } else { ", minimap off" }
        }
      }
    }
  }
}
