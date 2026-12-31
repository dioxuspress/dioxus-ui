use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription,
  DrawerFooter, DrawerHeader, DrawerOverlay, DrawerTitle, DrawerTrigger, button_class, use_density,
};

#[component]
pub fn DrawerActionsDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut last_action = use_signal(|| None::<usize>);
  let actions = if zh {
    [
      ("复制分享链接", "获得链接的任何人都可以查看"),
      ("创建工作区副本", "在团队内创建可编辑的副本"),
      ("导出 CSV 报表", "下载最近 30 天的指标"),
      ("移入归档", "从侧边栏隐藏此项目"),
    ]
  } else {
    [
      ("Copy share link", "Anyone with the link can view"),
      ("Duplicate workspace", "Create an editable copy in your team"),
      ("Export CSV report", "Download the last 30 days of metrics"),
      ("Move to archive", "Hide from the active sidebar"),
    ]
  };
  let last = last_action().map_or(if zh { "无" } else { "None" }, |index| actions[index].0);

  rsx! {
    div { class: "flex flex-wrap items-center gap-3",
      Drawer { open: open(), on_open_change: move |next| open.set(next),
        DrawerTrigger {
          class: button_class(ButtonVariant::Outline, ButtonSize::Sm, use_density(), "h-auto py-[calc(0.375rem-1px)] wrap-anywhere"),
          if zh { "打开操作列表" } else { "Open action sheet" }
        }
        DrawerOverlay {}
        // Published 0.11.0 needs explicit scrolling, focus outlines and an inline Cancel.
        DrawerContent { class: "max-h-[85dvh] auto-rows-max grid-cols-1 overflow-auto overscroll-contain scroll-py-6 wrap-anywhere p-[clamp(20px,5%,1.5rem)] [&_button:focus-visible]:outline-hidden",
          DrawerHeader {
            DrawerTitle { if zh { "项目操作" } else { "Project actions" } }
            DrawerDescription {
              if zh { "此示例只记录你选择的操作。" } else { "This example only records your choice." }
            }
          }
          div { class: "mx-auto grid w-full max-w-md grid-cols-1 gap-2",
            for (index, (title, hint)) in actions.into_iter().enumerate() {
              Button {
                key: "{index}",
                variant: ButtonVariant::Outline,
                class: "h-auto justify-start px-[min(5%,1rem)] py-3 text-start",
                onclick: move |_| {
                  last_action.set(Some(index));
                  open.set(false);
                },
                span { class: "grid gap-0.5",
                  span { class: "text-sm font-medium", "{title}" }
                  span { class: "text-xs font-normal text-muted-foreground", "{hint}" }
                }
              }
            }
          }
          DrawerFooter { class: "mx-auto w-full max-w-md",
            DrawerClose {
              class: button_class(ButtonVariant::Ghost, ButtonSize::Md, use_density(), "static opacity-100 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"),
              if zh { "取消" } else { "Cancel" }
            }
          }
        }
      }
      p { class: "text-sm text-muted-foreground", role: "status",
        if zh { "上次操作：{last}" } else { "Last action: {last}" }
      }
    }
  }
}
