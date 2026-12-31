use dioxus::prelude::*;
use dioxus_shadcn::{
  Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
  SidebarItem, SidebarProvider, SidebarRail, SidebarSide, SidebarTrigger,
};

#[component]
pub fn SidebarRightRailDemo(#[props(default)] zh: bool) -> Element {
  let mut tab = use_signal(|| 0_usize);
  let inspector = if zh { "检查器" } else { "Inspector" };
  let properties = if zh { "属性" } else { "Properties" };
  let tabs = [
    (if zh { "令牌" } else { "Tokens" }, "M3 3h6v6H3zM15 3h6v6h-6zM3 15h6v6H3zM15 15h6v6h-6z"),
    (if zh { "布局" } else { "Layout" }, "M3 4h18v16H3zM3 10h18M10 10v10"),
    (if zh { "无障碍" } else { "Accessibility" }, "M10 4a2 2 0 1 0 4 0a2 2 0 1 0-4 0M4 8l8 2 8-2M12 10v4m-5 7 5-7 5 7"),
  ];
  let selected = tabs[tab()].0;

  // Keep both indicators in copies using the published 0.11.0 styles.
  let focus = "focus-visible:transition-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,currentColor)]";
  let item = format!("{focus} py-1 text-start data-[active=true]:font-semibold @max-[5em]:justify-center @max-[5em]:px-0");
  let current = format!("{item} relative before:absolute before:start-1 before:h-4 before:w-0.5 before:rounded-full before:bg-current forced-colors:before:[background-color:CanvasText]");

  rsx! {
    SidebarProvider {
      div { lang: if zh { "zh" } else { "en" },
        class: "flex flex-wrap justify-end rounded-xl border border-border wrap-anywhere motion-reduce:**:transition-none in-[[data-dxui-motion=off]]:**:transition-none",
        div { class: "min-w-0 grow basis-44 p-[min(5%,1rem)]",
          div { class: "flex flex-wrap items-center justify-between gap-2",
            p { class: "text-sm font-semibold", "{inspector}" }
            SidebarTrigger {
              // Preserve the full hit target at the rounded corners.
              class: "{focus} focus-visible:ring-0 focus-visible:outline-solid relative after:absolute after:inset-0",
              "aria-label": if zh { "切换检查器侧栏" } else { "Toggle inspector sidebar" },
              svg { class: "size-5", "aria-hidden": "true", view_box: "0 0 24 24",
                fill: "none", stroke: "currentColor", stroke_width: "2",
                path { d: "M3 4h18v16H3zM15 4v16" }
              }
            }
          }
          div { role: "status", class: "mt-3 grid gap-2 text-sm",
            p { class: "text-muted-foreground", "{selected}" }
            if tab() == 0 {
              div { class: "flex flex-wrap items-center gap-2",
                span { class: "size-5 rounded-md bg-primary" }
                if zh { "主色" } else { "Primary" }
              }
            } else if tab() == 1 {
              div { class: "grid h-5 grid-cols-3 gap-1", "aria-hidden": "true",
                for i in 0..3 {
                  span { key: "{i}", class: "rounded-sm bg-primary" }
                }
              }
              if zh { "三列网格" } else { "Three columns" }
            } else {
              if zh { "用 Tab 键移动焦点，按回车键选择。" } else { "Use Tab to move and Enter to select." }
            }
          }
        }
        Sidebar {
          side: SidebarSide::Right,
          class: "@container relative h-auto max-w-full shrink-0 rounded-r-xl data-[collapsed=false]:w-56",
          "aria-label": inspector,
          SidebarRail { class: "pointer-events-none left-0.5 w-1 bg-sidebar-primary" }
          SidebarHeader { class: "@max-[5em]:hidden",
            span { class: "text-sm font-semibold", if zh { "设计" } else { "Design" } }
          }
          SidebarContent { class: "flex-auto p-1",
            SidebarGroup { role: "group", "aria-label": properties, class: "grid-cols-1",
              SidebarGroupLabel { class: "@max-[5em]:hidden", "{properties}" }
              for (i, (label, path)) in tabs.into_iter().enumerate() {
                SidebarItem {
                  key: "{i}",
                  active: tab() == i,
                  title: label,
                  class: if tab() == i { current.as_str() } else { item.as_str() },
                  onclick: move |_| tab.set(i),
                  svg {
                    class: "size-4 shrink-0 @[5em]:@max-[10em]:hidden",
                    "aria-hidden": "true", view_box: "0 0 24 24",
                    fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linejoin: "round",
                    path { d: path }
                  }
                  span { class: "@max-[5em]:sr-only", "{label}" }
                }
              }
            }
          }
          SidebarFooter { class: "@max-[5em]:hidden",
            span { class: "text-xs text-muted-foreground", if zh { "停靠在右侧" } else { "Docked right" } }
          }
        }
      }
    }
  }
}
