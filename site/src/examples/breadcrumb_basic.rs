use dioxus::prelude::*;
use dioxus_shadcn::{
  Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
};

#[component]
pub fn BreadcrumbBasicDemo(#[props(default)] zh: bool) -> Element {
  let lang = if zh { "zh" } else { "en" };
  let home = format!("https://ui.dioxuspress.dev/?lang={lang}");
  let link = "inline-flex min-h-[44px] min-w-[48px] items-center justify-center rounded-sm px-1 font-medium hover:underline hover:underline-offset-4 relative after:absolute after:inset-0 focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";

  rsx! {
    Breadcrumb { "aria-label": if zh { "组件路径" } else { "Component path" },
      BreadcrumbList { class: "gap-1",
        BreadcrumbItem {
          BreadcrumbLink { href: "{home}", class: link,
            if zh { "首页" } else { "Home" }
          }
          span { "aria-hidden": "true", "/" }
          BreadcrumbEllipsis { class: "size-auto pb-1" }
        }
        BreadcrumbItem {
          span { "aria-hidden": "true", "/" }
          BreadcrumbLink { href: "{home}#catalog", class: link,
            if zh { "组件目录" } else { "Catalog" }
          }
        }
        BreadcrumbItem {
          span { "aria-hidden": "true", "/" }
          BreadcrumbPage { class: "font-semibold",
            if zh { "面包屑" } else { "Breadcrumb" }
          }
        }
      }
    }
  }
}
