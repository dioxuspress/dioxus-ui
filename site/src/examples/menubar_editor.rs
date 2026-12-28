use dioxus::prelude::*;
use dioxus_shadcn::{
  Menubar, MenubarCheckboxItem, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator,
  MenubarShortcut, MenubarTrigger,
};

#[component]
pub fn MenubarEditorDemo(#[props(default)] zh: bool) -> Element {
  let lines = if zh {
    ["发布清单", "试用触控", "检查深色模式"]
  } else {
    ["Release checklist", "Try Touch", "Check dark mode"]
  };
  let mut count = use_signal(|| 2_usize);
  let mut numbers = use_signal(|| true);

  rsx! {
    div { class: "mx-auto max-w-sm",
      onkeydown: move |event| {
        if event.modifiers() == Modifiers::CONTROL && event.key() == Key::Character("/".into())
          && !event.is_composing() && !event.is_auto_repeating()
        {
          event.prevent_default();
          numbers.toggle();
        }
      },
      // Allow the bar to wrap with the published 0.11.0 styles too.
      Menubar {
        class: "h-auto flex-wrap rounded-b-none border-b-0 bg-muted/40",
        "aria-label": if zh { "编辑器" } else { "Editor" },
        "aria-keyshortcuts": "Control+/",
        MenubarMenu { value: "file",
          MenubarTrigger { if zh { "文件" } else { "File" } }
          MenubarContent {
            MenubarItem { onclick: move |_| count.set(0), if zh { "新建笔记" } else { "New note" } }
            MenubarItem { onclick: move |_| count.set(lines.len()), if zh { "打开示例" } else { "Open sample" } }
            MenubarSeparator {}
            MenubarItem { disabled: true, if zh { "分享" } else { "Share" } }
          }
        }
        MenubarMenu { value: "edit",
          MenubarTrigger { if zh { "编辑" } else { "Edit" } }
          MenubarContent {
            MenubarItem { disabled: count() == lines.len(), onclick: move |_| count += 1,
              if zh { "添加一行" } else { "Add line" }
            }
            MenubarItem { disabled: count() == 0, onclick: move |_| count -= 1,
              if zh { "删除末行" } else { "Delete line" }
            }
          }
        }
        MenubarMenu { value: "view",
          MenubarTrigger { if zh { "视图" } else { "View" } }
          MenubarContent { class: "max-w-[calc(100vw-16px)] wrap-anywhere",
            MenubarCheckboxItem { checked: numbers(), onclick: move |_| numbers.toggle(),
              if zh { "行号" } else { "Line numbers" }
              MenubarShortcut { class: "max-w-none whitespace-nowrap", "Ctrl+/" }
            }
          }
        }
      }
      div {
        role: "status",
        class: "@container min-h-24 rounded-b-md border border-border bg-background py-3 text-sm leading-6 wrap-anywhere",
        if count() == 0 {
          p { class: "px-3 text-muted-foreground", if zh { "空笔记" } else { "Empty note" } }
        }
        for (i, line) in lines.into_iter().take(count()).enumerate() {
          p { key: "{i}", class: "flex gap-1 px-1 @[12em]:gap-3 @[12em]:px-3",
            if numbers() {
              span { "aria-hidden": "true", class: "border-e border-border pe-1 font-mono text-muted-foreground @[12em]:pe-3", "{i + 1}" }
            }
            span { class: if i == 0 { "font-semibold text-foreground" }, "{line}" }
          }
        }
      }
    }
  }
}
