use dioxus::prelude::*;
use dioxus_shadcn::{
  Menubar, MenubarContent, MenubarItem, MenubarLabel, MenubarMenu, MenubarRadioGroup,
  MenubarRadioItem, MenubarSeparator, MenubarSub, MenubarSubContent, MenubarSubTrigger,
  MenubarTrigger,
};

#[component]
pub fn MenubarSubmenuDemo(#[props(default)] zh: bool) -> Element {
  let mut project = use_signal(|| "Atlas");
  let mut layout = use_signal(|| "list".to_string());
  let grid = layout.read().as_str() == "grid";
  let files = match (project(), zh) {
    ("Atlas", true) => ["地图", "路线", "笔记"],
    ("Atlas", false) => ["Maps", "Trails", "Notes"],
    (_, true) => ["恒星", "卫星", "轨道"],
    (_, false) => ["Stars", "Moons", "Orbits"],
  };

  rsx! {
    div { class: "mx-auto max-w-sm",
      Menubar {
        class: "h-auto flex-wrap rounded-b-none border-b-0 bg-muted/40",
        "aria-label": if zh { "工作区" } else { "Workspace" },
        MenubarMenu { value: "project",
          MenubarTrigger { if zh { "项目" } else { "Project" } }
          MenubarContent {
            MenubarLabel { if zh { "本地项目" } else { "Local projects" } }
            MenubarSub {
              MenubarSubTrigger { if zh { "打开" } else { "Open" } }
              MenubarSubContent {
                for name in ["Atlas", "Orbit"] {
                  MenubarItem { key: "{name}", onclick: move |_| project.set(name), "{name}" }
                }
              }
            }
            MenubarSeparator {}
            MenubarItem {
              onclick: move |_| {
                project.set("Atlas");
                layout.set("list".to_string());
              },
              if zh { "重置" } else { "Reset" }
            }
          }
        }
        MenubarMenu { value: "layout",
          MenubarTrigger { if zh { "布局" } else { "Layout" } }
          MenubarContent {
            MenubarLabel { class: "ps-8", if zh { "文件视图" } else { "Files" } }
            MenubarRadioGroup { value: Some(layout()), on_value_change: move |next| layout.set(next),
              MenubarRadioItem { value: "list", if zh { "列表" } else { "List" } }
              MenubarRadioItem { value: "grid", if zh { "网格" } else { "Grid" } }
            }
          }
        }
      }
      div { role: "status", class: "@container rounded-b-md border border-border bg-background px-1.5 py-3 text-sm wrap-anywhere",
        p { class: "mb-2 px-1.5 font-medium", "{project}" }
        ul { class: if grid { "grid grid-cols-2 gap-1 @[15em]:grid-cols-3 @[15em]:gap-2" } else { "space-y-1.5 px-1.5" },
          for file in files {
            li {
              key: "{file}",
              class: "flex items-center gap-2",
              class: if grid { "flex-col rounded-md bg-muted/50 py-3 text-center" },
              svg {
                "aria-hidden": "true",
                class: "shrink-0 text-primary",
                class: if grid { "size-7" } else { "size-4" },
                view_box: "0 0 20 20",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.5",
                stroke_linejoin: "round",
                path { d: "M4 2h8l4 4v12H4z M12 2v5h4 M7 10h6 M7 13h4" }
              }
              "{file}"
            }
          }
        }
      }
    }
  }
}
