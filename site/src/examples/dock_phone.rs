use dioxus::prelude::*;
use dioxus_shadcn::{Dock, DockItem, DockLabel};

#[component]
fn Icon(path: &'static str) -> Element {
  rsx! {
    svg {
      view_box: "0 0 24 24",
      fill: "none",
      stroke: "currentColor",
      stroke_width: "2",
      stroke_linecap: "round",
      stroke_linejoin: "round",
      "aria-hidden": "true",
      path { d: path }
    }
  }
}

#[component]
pub fn DockPhoneDemo(#[props(default)] zh: bool) -> Element {
  let mut current = use_signal(|| 0_usize);
  let tabs = [
    (if zh { "首页" } else { "Home" }, "M3 11l9-8 9 8M5 10v10h14V10"),
    (if zh { "搜索" } else { "Search" }, "M11 18a7 7 0 1 1 0-14 7 7 0 0 1 0 14zM21 21l-5-5"),
    (if zh { "收件箱" } else { "Inbox" }, "M4 4h16v16H4zM4 13h5l1 3h4l1-3h5"),
    (if zh { "我的" } else { "Profile" }, "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0"),
  ];
  let selected = tabs[current()].0;

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "@container mx-auto flex min-h-72 w-72 max-w-full flex-col overflow-hidden rounded-xl border border-border wrap-anywhere",
      div { class: "grid flex-1 place-items-center text-center text-sm text-muted-foreground", role: "status",
        if zh { "当前页面：{selected}" } else { "{selected} screen" }
      }
      Dock {
        fixed: false,
        class: "grid h-auto grid-cols-2 @[12em]:grid-cols-4",
        "aria-label": if zh { "主导航" } else { "Main" },
        for (i, (label, path)) in tabs.into_iter().enumerate() {
          DockItem {
            key: "{i}",
            // Keep the indicator and inset outline visible with the 0.11.0 classes.
            class: "min-h-16 scroll-mt-20 rounded-xl focus-visible:ring-0 focus-visible:outline-solid motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none after:top-1 after:h-0.5 after:bg-foreground forced-colors:after:[background-color:CanvasText] focus-visible:transition-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]",
            active: current() == i,
            onclick: move |_| current.set(i),
            Icon { path }
            DockLabel { "{label}" }
          }
        }
      }
    }
  }
}
