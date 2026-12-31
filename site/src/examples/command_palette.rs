use dioxus::prelude::*;
use dioxus_shadcn::{
  Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandLabel, CommandList,
  CommandShortcut, CommandStatus, command_matches,
};

const COMMANDS: [(&str, &str, &str, &str); 5] = [
  ("Suggestions", "calendar", "Calendar", "日历"),
  ("Suggestions", "search", "Search", "搜索"),
  ("Account", "profile", "Profile", "个人资料"),
  ("Account", "billing", "Billing", "账单"),
  ("Account", "settings", "Settings", "设置"),
];

#[component]
pub fn CommandPaletteDemo(#[props(default)] zh: bool) -> Element {
  let mut query = use_signal(String::new);
  let mut chosen = use_signal(String::new);
  let search = query();
  let matches = COMMANDS
    .into_iter()
    .filter(|(_, _, en, cn)| command_matches(en, &search) || command_matches(cn, &search))
    .collect::<Vec<_>>();
  let count = matches.len();
  let selected = COMMANDS.into_iter().find(|(_, id, _, _)| *id == *chosen.read());

  rsx! {
    Command {
      class: "mx-auto my-1 h-auto w-[calc(100%-0.5rem)] max-w-sm rounded-xl border border-border shadow-sm focus-within:ring-2 focus-within:ring-[color:var(--dxui-focus,var(--foreground))]",
      on_select: move |value: String| chosen.set(value),
      label { class: "flex items-center border-b border-border ps-3",
        span { class: "sr-only", if zh { "筛选命令" } else { "Filter commands" } }
        svg { class: "size-4 shrink-0 text-muted-foreground", view_box: "0 0 24 24", fill: "none",
          stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", "aria-hidden": "true",
          circle { cx: "10", cy: "10", r: "7" }
          path { d: "m15 15 6 6" }
        }
        CommandInput {
          class: "min-w-0 text-base focus-visible:outline-solid focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-transparent",
          value: search,
          placeholder: if zh { "搜索…" } else { "Search…" },
          oninput: move |event: FormEvent| query.set(event.value()),
        }
      }
      CommandStatus {
        if zh { "{count} 个结果" } else if count == 1 { "1 result" } else { "{count} results" }
      }
      if count == 0 {
        CommandEmpty { if zh { "没有匹配的命令" } else { "No matching commands" } }
      }
      CommandList {
        for (group, title) in [("Suggestions", "建议"), ("Account", "账户")] {
          if matches.iter().any(|(section, ..)| *section == group) {
            CommandGroup { key: "{group}",
              CommandLabel { if zh { "{title}" } else { "{group}" } }
              for (_, id, en, cn) in matches.iter().filter(|(section, ..)| *section == group) {
                CommandItem {
                  key: "{id}",
                  id: "command-palette-{id}",
                  value: *id,
                  class: "group cursor-pointer gap-1 wrap-anywhere forced-colors:data-highlighted:outline-solid forced-colors:data-highlighted:outline-2 forced-colors:-outline-offset-2",
                  if zh { "{cn}" } else { "{en}" }
                  CommandShortcut { class: "hidden group-data-highlighted:block",
                    span { "aria-hidden": "true", "↵" }
                  }
                }
              }
            }
          }
        }
      }
      p { class: "border-t border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground", role: "status",
        if let Some((_, _, en, cn)) = selected {
          if zh { "已选择{cn}" } else { "Selected {en}" }
        } else if zh { "↑ ↓ 移动，回车选择" } else { "↑ ↓ to move, Enter to select" }
      }
    }
  }
}
