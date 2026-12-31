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
      // Published 0.11.0 needs explicit scrolling, focus outlines and an inline Cancel.
      DrawerContent { class: "@container max-h-[85dvh] auto-rows-max grid-cols-1 overflow-auto overscroll-contain scroll-py-6 wrap-anywhere p-[clamp(20px,5%,1.5rem)] [&_button:focus-visible]:outline-hidden",
        DrawerHeader {
          DrawerTitle { if zh { "运动目标" } else { "Move goal" } }
          DrawerDescription { if zh { "设置每天的运动目标。" } else { "Set your daily activity goal." } }
        }
        // When the value moves above the buttons, keep it in view as Tab wraps.
        div { class: "grid grid-cols-[auto_minmax(0,max-content)_auto] items-center justify-center gap-4 @max-[16rem]:grid-cols-[auto_auto] @max-[16rem]:[&>button]:scroll-mt-10",
          Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconLg,
            class: "rounded-[min(var(--radius),8px)]",
            "aria-label": if zh { "减少目标" } else { "Decrease" },
            onclick: move |_| draft -= 10,
            "−"
          }
          span {
            class: "text-center text-4xl font-bold tabular-nums @max-[16rem]:col-span-full @max-[16rem]:row-start-1",
            "aria-live": "polite",
            "{draft}"
          }
          Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconLg,
            class: "rounded-[min(var(--radius),8px)]",
            "aria-label": if zh { "增加目标" } else { "Increase" },
            onclick: move |_| draft += 10,
            "+"
          }
        }
        DrawerFooter { class: "mx-auto w-full max-w-md flex-col sm:items-center",
          Button {
            onclick: move |_| {
              goal.set(draft());
              open.set(false);
            },
            if zh { "提交" } else { "Submit" }
          }
          DrawerClose {
            class: "static min-h-11 px-3 opacity-100 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]",
            if zh { "取消" } else { "Cancel" }
          }
        }
      }
    }
  }
}
