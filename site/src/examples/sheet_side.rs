use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonVariant, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter,
  SheetHeader, SheetOverlay, SheetSide, SheetTitle,
};

#[component]
pub fn SheetSideDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let mut side = use_signal(SheetSide::default);
  let position = side();

  rsx! {
    div { class: "flex flex-wrap gap-2",
      for (value, en, cn) in [
        (SheetSide::Left, "Left", "左侧"),
        (SheetSide::Right, "Right", "右侧"),
        (SheetSide::Top, "Top", "顶部"),
        (SheetSide::Bottom, "Bottom", "底部"),
      ] {
        Button {
          key: "{en}",
          variant: ButtonVariant::Outline,
          onclick: move |_| {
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
      SheetContent { side: position, class: "flex flex-col gap-5",
        SheetHeader {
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
        }
        code { class: "rounded-md bg-muted p-3 text-sm", "SheetSide::{position:?}" }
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
