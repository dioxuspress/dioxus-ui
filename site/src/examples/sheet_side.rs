use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonVariant, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter,
  SheetHeader, SheetOverlay, SheetSide, SheetTitle,
};

#[component]
pub fn SheetSideDemo() -> Element {
  let mut open = use_signal(|| false);
  let mut side = use_signal(SheetSide::default);

  rsx! {
    div { class: "flex flex-wrap gap-2",
      for (label, value) in [("Left", SheetSide::Left), ("Right", SheetSide::Right), ("Top", SheetSide::Top), ("Bottom", SheetSide::Bottom)] {
        Button {
          key: "{label}",
          variant: ButtonVariant::Outline,
          onclick: move |_| {
            side.set(value);
            open.set(true);
          },
          "{label}"
        }
      }
    }
    Sheet {
      open: open(),
      on_open_change: move |next| open.set(next),
      SheetOverlay {}
      SheetContent { side: side(),
        SheetHeader {
          SheetTitle { "Edit profile" }
          SheetDescription { "Make changes to your profile here." }
        }
        SheetFooter {
          Button { onclick: move |_| open.set(false), "Save changes" }
        }
        SheetClose { span { class: "sr-only", "Close" } span { "aria-hidden": "true", "×" } }
      }
    }
  }
}
