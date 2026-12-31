use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Command, CommandEmpty, CommandGroup, CommandInput, CommandItem,
  CommandLabel, CommandList, CommandStatus, Dialog, DialogClose, DialogContent, DialogDescription,
  DialogOverlay, DialogTitle, DialogTrigger, button_class, command_matches, use_density,
};

const INSTALLS: [(&str, &str, &str, &str); 4] = [
  ("command", "Command", "命令面板", "dxui add command"),
  ("dialog", "Dialog", "对话框", "dxui add dialog"),
  ("themes", "Theme controller", "主题控制器", "dxui add theme-controller"),
  ("example", "This example", "本示例", "dxui add command button dialog"),
];

async fn copy_install(command: &str) -> bool {
  #[cfg(target_arch = "wasm32")]
  {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = "export async function copyInstall(text) { await navigator.clipboard.writeText(text); }")]
    extern "C" {
      #[wasm_bindgen(catch, js_name = copyInstall)]
      async fn write_text(text: &str) -> Result<(), JsValue>;
    }

    write_text(command).await.is_ok()
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = command;
    false
  }
}

#[component]
pub fn CommandDialogDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut query = use_signal(String::new);
  let mut result = use_signal(|| None::<(String, bool)>);
  let mut pending = use_signal(|| None::<dioxus::core::Task>);
  let search = query();
  let matches = INSTALLS
    .into_iter()
    .filter(|(_, en, cn, command)| {
      [en, cn, command].iter().any(|text| command_matches(text, &search))
    })
    .collect::<Vec<_>>();
  let count = matches.len();

  rsx! {
    Dialog {
      open: open(),
      on_open_change: move |next| {
        if next {
          query.set(String::new());
        }
        open.set(next);
      },
      DialogTrigger {
        class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), "h-auto max-w-full px-3 py-2"),
        if zh { "打开命令面板" } else { "Open command palette" }
      }
      p { role: "status", class: "mt-3 grid gap-1 text-sm text-muted-foreground",
        if let Some((command, copied)) = result.read().as_ref() {
          if *copied {
            if zh { "已复制" } else { "Copied" }
          } else if zh { "复制失败，请手动复制下方命令。" } else { "Copy failed. Select the command below to copy it manually." }
          code { class: "w-fit max-w-full select-all wrap-anywhere text-foreground", "{command}" }
        } else if pending.read().is_some() {
          if zh { "正在复制…" } else { "Copying…" }
        } else if zh { "选择一条安装命令即可复制。" } else { "Choose an install command to copy." }
      }
      DialogOverlay {}
      DialogContent { class: "top-[10dvh] translate-y-0 w-[calc(100%-2rem)] bottom-auto gap-0 overflow-hidden p-0",
        DialogTitle { class: "sr-only", if zh { "复制安装命令" } else { "Copy an install command" } }
        DialogDescription { class: "sr-only",
          if zh { "用方向键移动，回车复制，Esc 关闭。" } else { "Use the arrow keys to move, Enter to copy and Escape to close." }
        }
        Command {
          on_select: move |command: String| {
            open.set(false);
            if let Some(task) = pending.take() {
              task.cancel();
            }
            result.set(None);
            pending.set(Some(spawn(async move {
              let copied = copy_install(&command).await;
              result.set(Some((command, copied)));
              pending.set(None);
            })));
          },
          div { class: "flex border-b border-border",
            label { class: "min-w-0 flex-1",
              span { class: "sr-only", if zh { "筛选安装命令" } else { "Filter installs" } }
              CommandInput {
                class: "h-12 text-base focus-visible:outline-solid focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
                value: search,
                placeholder: if zh { "搜索…" } else { "Search…" },
                oninput: move |event: FormEvent| query.set(event.value()),
              }
            }
            DialogClose {
              class: "static me-1 inline-flex size-12 shrink-0 items-center justify-center rounded-[min(var(--radius),4px)] text-xl focus-visible:outline-hidden focus-visible:-outline-offset-2 focus-visible:ring-inset",
              span { class: "sr-only", if zh { "关闭" } else { "Close" } }
              span { "aria-hidden": "true", "×" }
            }
          }
          CommandStatus {
            if count == 0 {
              if zh { "没有匹配结果" } else { "No results" }
            } else if zh { "{count} 个结果" } else if count == 1 { "1 result" } else { "{count} results" }
          }
          if count == 0 {
            CommandEmpty { if zh { "没有匹配的安装命令" } else { "No matching installs" } }
          }
          CommandList { class: "@container max-h-[min(22rem,calc(90dvh-3rem-16px))]",
            if count > 0 {
              CommandGroup {
                CommandLabel { if zh { "选择要复制的命令" } else { "Select a command to copy" } }
                for (id, en, cn, command) in matches {
                  CommandItem {
                    key: "{id}",
                    id: "command-dialog-{id}",
                    value: command,
                    class: "cursor-pointer flex-col items-start justify-between gap-x-3 gap-y-1 wrap-anywhere @[24em]:flex-row @[24em]:items-center",
                    span { if zh { "{cn}" } else { "{en}" } }
                    code { class: "text-xs", "{command}" }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
}
