use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription,
  DrawerFooter, DrawerHeader, DrawerOverlay, DrawerTitle, DrawerTrigger, button_class, use_density,
};

#[component]
pub fn DrawerBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut goal = use_signal(|| 350);
  let mut draft = use_signal(|| 350);

  rsx! {
    Drawer {
      open: open(),
      on_open_change: move |next| {
        if next {
          draft.set(goal());
        }
        open.set(next);
      },
      DrawerTrigger {
        class: button_class(ButtonVariant::Outline, ButtonSize::Md, use_density(), ""),
        if zh { "设置每日目标" } else { "Set daily goal" }
      }
      p { class: "mt-3 text-sm text-muted-foreground", role: "status",
        if zh { "每日目标：{goal}" } else { "Daily goal: {goal}" }
      }
      DrawerOverlay {}
      DrawerContent {
        DrawerHeader {
          DrawerTitle { if zh { "运动目标" } else { "Move goal" } }
          DrawerDescription { if zh { "设置每天的运动目标。" } else { "Set your daily activity goal." } }
        }
        div { class: "flex items-center justify-center gap-4",
          Button {
            variant: ButtonVariant::Outline,
            "aria-label": if zh { "减少目标" } else { "Decrease" },
            onclick: move |_| draft -= 10,
            "-"
          }
          span { class: "text-4xl font-bold", "{draft}" }
          Button {
            variant: ButtonVariant::Outline,
            "aria-label": if zh { "增加目标" } else { "Increase" },
            onclick: move |_| draft += 10,
            "+"
          }
        }
        DrawerFooter {
          Button {
            onclick: move |_| {
              goal.set(draft());
              open.set(false);
            },
            if zh { "提交" } else { "Submit" }
          }
          DrawerClose { if zh { "取消" } else { "Cancel" } }
        }
      }
    }
  }
}
