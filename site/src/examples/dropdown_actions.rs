use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Dropdown, DropdownContent, DropdownGroup, DropdownItem, DropdownLabel,
  DropdownSeparator, DropdownSub, DropdownSubContent, DropdownSubTrigger, DropdownTrigger,
  button_class, use_density,
};

#[component]
pub fn DropdownActionsDemo(#[props(default)] zh: bool) -> Element {
  let mut pinned = use_signal(|| false);
  let mut shared = use_signal(|| false);
  let mut removed = use_signal(|| false);
  let access = match (zh, removed(), shared()) {
    (true, true, _) => "已移除",
    (false, true, _) => "Removed",
    (true, _, true) => "团队可见",
    (false, _, true) => "Shared with team",
    (true, _, _) => "仅自己可见",
    (false, _, _) => "Private",
  };

  rsx! {
    div { class: "mx-auto flex max-w-sm flex-wrap items-center justify-between gap-3 text-sm",
      div { class: "flex min-w-0 items-center gap-3",
        svg {
          "aria-hidden": "true", view_box: "0 0 32 32",
          class: "size-9 shrink-0 text-primary", fill: "currentColor",
          path { d: "M2 8a3 3 0 0 1 3-3h7l4 4h11a3 3 0 0 1 3 3v12a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3Z", opacity: "0.25" }
          path { d: "M2 16a3 3 0 0 1 3-3h22a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3Z" }
        }
        div { class: "wrap-anywhere",
          p { class: if removed() { "line-through" } else { "font-medium" }, "Atlas" }
          p { role: "status", class: "text-xs text-muted-foreground",
            "{access}"
            if pinned() && !removed() {
              if zh { " · 已置顶" } else { " · Pinned" }
            }
          }
        }
      }
      Dropdown {
        DropdownTrigger {
          class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), "gap-2 px-3"),
          if zh { "操作" } else { "Actions" }
          span { "aria-hidden": "true", class: "size-2 -translate-y-0.5 rotate-45 border-r-2 border-b-2" }
        }
        DropdownContent {
          DropdownGroup {
            DropdownLabel { if zh { "项目" } else { "Project" } }
            DropdownItem { disabled: removed(), onclick: move |_| pinned.toggle(),
              if pinned() {
                if zh { "取消置顶" } else { "Unpin" }
              } else if zh { "置顶" } else { "Pin" }
            }
            DropdownSub {
              DropdownSubTrigger { disabled: removed(), if zh { "分享" } else { "Share" } }
              DropdownSubContent {
                DropdownItem { onclick: move |_| shared.set(false), if zh { "仅自己" } else { "Only me" } }
                DropdownItem { onclick: move |_| shared.set(true), if zh { "团队" } else { "Team" } }
              }
            }
          }
          DropdownSeparator {}
          DropdownItem { destructive: !removed(), onclick: move |_| removed.toggle(),
            if removed() {
              if zh { "恢复" } else { "Restore" }
            } else if zh { "移除" } else { "Remove" }
          }
        }
      }
    }
  }
}
