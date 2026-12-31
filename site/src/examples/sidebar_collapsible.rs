use dioxus::prelude::*;
use dioxus_shadcn::{
  Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
  SidebarItem, SidebarProvider, SidebarTrigger,
};

#[component]
pub fn SidebarCollapsibleDemo(#[props(default)] zh: bool) -> Element {
  let mut mobile_open = use_signal(|| false);
  let mut section = use_signal(|| 0_usize);
  let folders = if zh { "文件夹" } else { "Folders" };
  let items = [
    (if zh { "收件箱" } else { "Inbox" }, "M3 13l3-9h12l3 9v7H3zM3 13h5l2 3h4l2-3h5"),
    (if zh { "草稿" } else { "Drafts" }, "M4 20l1-5L17 3l4 4L9 19zM14 6l4 4"),
    (if zh { "已发送" } else { "Sent" }, "M3 3l18 9-18 9 3-9zM6 12h15"),
    (if zh { "归档" } else { "Archive" }, "M3 4h18v5H3zM5 9v11h14V9M10 13h4"),
  ];
  let selected = items[section()].0;

  // Keep both indicators in copies using the published 0.11.0 styles.
  let focus = "focus-visible:transition-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,currentColor)]";
  let item = format!("{focus} py-1 text-start data-[active=true]:font-semibold @max-[5em]:justify-center @max-[5em]:px-0");
  let current = format!("{item} relative before:absolute before:start-1 before:h-4 before:w-0.5 before:rounded-full before:bg-current forced-colors:before:[background-color:CanvasText]");

  rsx! {
    // Choosing a folder closes the mobile panel without changing desktop collapse.
    SidebarProvider {
      off_canvas: true,
      mobile_open: mobile_open(),
      on_mobile_open_change: move |next| mobile_open.set(next),
      div { lang: if zh { "zh" } else { "en" },
        class: "@container flex flex-wrap rounded-xl border border-border wrap-anywhere motion-reduce:**:transition-none in-[[data-dxui-motion=off]]:**:transition-none",
        Sidebar {
          class: "@container h-auto data-[mobile=false]:max-w-[100cqi] data-[mobile=false]:rounded-l-xl @[16em]:data-[mobile=false]:max-w-[50cqi]",
          "aria-label": if zh { "邮件" } else { "Mail" },
          shortcut: 'b',
          SidebarHeader { class: "@max-[5em]:hidden",
            span { class: "text-sm font-semibold", if zh { "Acme 邮箱" } else { "Acme Mail" } }
          }
          SidebarContent { class: "flex-auto p-1",
            SidebarGroup { role: "group", "aria-label": folders, class: "grid-cols-1",
              SidebarGroupLabel { class: "@max-[5em]:hidden", "{folders}" }
              for (i, (label, path)) in items.into_iter().enumerate() {
                SidebarItem {
                  key: "{i}",
                  active: section() == i,
                  disabled: i == 3,
                  title: label,
                  class: if section() == i { current.as_str() } else { item.as_str() },
                  onclick: move |_| {
                    section.set(i);
                    mobile_open.set(false);
                  },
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
            span { class: "text-xs text-muted-foreground", if zh { "当前用户 Ada" } else { "Signed in as Ada" } }
          }
        }
        div { class: "min-w-0 grow basis-1/2 p-[min(5%,1rem)] @max-[16em]:-order-1 @max-[16em]:basis-full",
          div { class: "flex flex-wrap items-center gap-2",
            SidebarTrigger {
              // Preserve the full hit target at the rounded corners.
              class: "{focus} focus-visible:ring-0 focus-visible:outline-solid relative after:absolute after:inset-0",
              "aria-label": if zh { "切换邮件侧栏" } else { "Toggle sidebar" },
              svg { class: "size-5", "aria-hidden": "true", view_box: "0 0 24 24",
                fill: "none", stroke: "currentColor", stroke_width: "2",
                path { d: "M3 4h18v16H3zM9 4v16" }
              }
            }
            p { role: "status", class: "text-sm font-semibold", "{selected}" }
          }
          p { class: "mt-3 text-xs text-muted-foreground",
            if zh { "按 Ctrl + B 或 ⌘ + B 切换侧栏。" } else { "Toggle with Ctrl + B or ⌘ + B." }
          }
        }
      }
    }
  }
}
