use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonVariant, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter,
  SheetOverlay, SheetSide, SheetTitle,
};

#[component]
pub fn SheetSideDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut side = use_signal(SheetSide::default);
  let position = side();
  let sides = [
    (SheetSide::Left, "Left", "左侧"),
    (SheetSide::Right, "Right", "右侧"),
    (SheetSide::Top, "Top", "顶部"),
    (SheetSide::Bottom, "Bottom", "底部"),
  ];
  let mut triggers = use_signal(move || vec![None::<Rc<MountedData>>; sides.len()]);

  rsx! {
    div { class: "flex flex-wrap gap-2",
      for (index, (value, en, cn)) in sides.into_iter().enumerate() {
        Button {
          key: "{en}",
          variant: ButtonVariant::Outline,
          attributes: vec![dioxus::html::onmounted(move |event: MountedEvent| {
            triggers.write()[index] = Some(event.data());
          })],
          onclick: move |_| async move {
            // All four buttons open the same controlled sheet.
            let trigger = triggers.read()[index].clone();
            if let Some(button) = trigger {
              let _ = button.set_focus(true).await;
            }
            side.set(value);
            open.set(true);
          },
          if zh { "{cn}" } else { "{en}" }
        }
      }
    }
    Sheet {
      open: open(),
      on_open_change: move |next| open.set(next),
      SheetOverlay {}
      SheetContent { side: position, class: "min-w-[min(100%,9rem)] gap-y-3",
        SheetTitle { if zh { "面板位置" } else { "Panel position" } }
        SheetDescription {
          if matches!(position, SheetSide::Left | SheetSide::Right) {
            if zh { "侧边面板占满屏幕高度。" } else { "Side panels fill the screen height." }
          } else if zh {
            "顶部和底部面板的高度随内容变化。"
          } else {
            "Top and bottom panels fit their content."
          }
        }
        code { class: "rounded-md bg-muted p-3 text-sm", "SheetSide" wbr {} "::{position:?}" }
        SheetFooter {
          Button { onclick: move |_| open.set(false), if zh { "完成" } else { "Done" } }
        }
        SheetClose {
          span { class: "sr-only", if zh { "关闭" } else { "Close" } }
          span { "aria-hidden": "true", "×" }
        }
      }
    }
  }
}
