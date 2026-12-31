use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeSize, BadgeStyle, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink,
  BreadcrumbList, BreadcrumbPage,
};

#[component]
pub fn BreadcrumbCustomDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let repo = "https://github.com/dioxuspress/dioxus-ui";
  let link = "inline-flex min-h-[44px] min-w-[48px] items-center justify-center rounded-sm px-1 font-medium hover:underline hover:underline-offset-4 relative after:absolute after:inset-0 focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
  let chevron = rsx! {
    svg {
      class: "size-3.5 shrink-0 rtl:rotate-180",
      view_box: "0 0 16 16", fill: "none", stroke: "currentColor", stroke_width: "1.5",
      "aria-hidden": "true",
      path { d: "m6 3 5 5-5 5" }
    }
  };

  rsx! {
    div { class: "grid grid-cols-1 gap-2 wrap-anywhere",
      Breadcrumb { "aria-label": if zh { "仓库路径" } else { "Repository path" },
        BreadcrumbList {
          BreadcrumbItem {
            BreadcrumbLink { href: repo, class: "{link} gap-1.5",
              svg {
                class: "size-4 shrink-0",
                view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75",
                "aria-hidden": "true",
                path { d: "M5 18V5a2 2 0 0 1 2-2h12v18H7a2 2 0 0 1 0-4h12M9 3v8l3-2 3 2V3" }
              }
              if zh { "代码仓库" } else { "Repository" }
            }
          }
          BreadcrumbItem {
            {chevron.clone()}
            BreadcrumbLink { href: "{repo}/tree/main/crates", class: link,
              if zh { "包目录" } else { "Crates" }
            }
          }
          BreadcrumbItem { class: "items-start [&>svg]:mt-1",
            {chevron}
            BreadcrumbPage { class: "inline-flex flex-wrap items-center gap-2 font-semibold",
              bdi { dir: "ltr", "dioxus-shadcn" }
              Badge {
                variant: BadgeVariant::Secondary,
                style: BadgeStyle::Soft,
                size: BadgeSize::Sm,
                "Rust"
              }
            }
          }
        }
      }
      Breadcrumb { "aria-label": if zh { "文件路径" } else { "File path" },
        class: "border-t border-border pt-2",
        BreadcrumbList {
          BreadcrumbItem {
            BreadcrumbLink { href: "https://ui.dioxuspress.dev/blocks?lang={lang}", class: link,
              if zh { "区块" } else { "Blocks" }
            }
          }
          BreadcrumbItem {
            span { "aria-hidden": "true", "·" }
            BreadcrumbLink { href: "https://ui.dioxuspress.dev/blocks/files?lang={lang}", class: link,
              if zh { "文件管理器" } else { "Files" }
            }
          }
          BreadcrumbItem {
            span { "aria-hidden": "true", "·" }
            BreadcrumbPage { class: "font-semibold",
              if zh { "设计" } else { "Design" }
            }
          }
        }
      }
    }
  }
}
