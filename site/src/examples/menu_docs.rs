use dioxus::prelude::*;
use dioxus_shadcn::{Menu, MenuGroup, MenuItem, MenuTitle};

#[component]
pub fn MenuDocsDemo(#[props(default)] zh: bool) -> Element {
  let mut page = use_signal(|| 0_usize);
  let guides = [
    (if zh { "入门" } else { "Setup" }, "dxui init"),
    (if zh { "主题" } else { "Themes" }, "dxui theme add nord"),
    (if zh { "按钮" } else { "Button" }, "dxui add button"),
    (if zh { "对话框" } else { "Dialog" }, "dxui add dialog"),
    (if zh { "菜单" } else { "Menu" }, "dxui add menu"),
  ];
  let (title, command) = guides[page()];
  // Keep the same indicators when the example uses the published 0.11.0 styles.
  let item = "focus-visible:ring-0 focus-visible:outline-solid motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:transition-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,currentColor)]";
  let current = format!("{item} relative before:absolute before:start-1 before:h-4 before:w-0.5 before:rounded-full before:bg-current forced-colors:before:[background-color:CanvasText]");
  let item_class = |index| if page() == index { current.as_str() } else { item };

  rsx! {
    div { class: "grid w-full max-w-xs grid-cols-1 gap-3 text-sm wrap-anywhere",
      nav { class: "rounded-md border border-border p-1", "aria-label": if zh { "文档" } else { "Documentation" },
        Menu {
          MenuTitle { if zh { "指南" } else { "Guides" } }
          for index in 0..2 {
            MenuItem { key: "{index}", class: item_class(index), active: page() == index, onclick: move |_| page.set(index),
              "{guides[index].0}"
            }
          }
          MenuItem { disabled: true, if zh { "迁移（即将推出）" } else { "Migration (soon)" } }
          MenuGroup {
            class: "{item} forced-colors:after:[background-color:ButtonText] motion-reduce:after:transition-none in-[[data-dxui-motion=off]]:after:transition-none",
            label: rsx! { if zh { "组件" } else { "UI kit" } },
            default_open: true,
            for index in 2..guides.len() {
              MenuItem { key: "{index}", class: item_class(index), active: page() == index, onclick: move |_| page.set(index),
                "{guides[index].0}"
              }
            }
          }
        }
      }
      p { role: "status",
        span { class: "font-medium", "{title}" }
        code { class: "mt-1 block rounded-md bg-muted px-3 py-2", "{command}" }
      }
    }
  }
}
