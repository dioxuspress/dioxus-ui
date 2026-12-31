use dioxus::prelude::*;
use dioxus_shadcn::{Kbd, KbdSize};

#[component]
pub fn KbdShortcutsDemo(#[props(default)] zh: bool) -> Element {
  let row = "flex flex-wrap items-center justify-between gap-2 py-3";

  rsx! {
    dl {
      lang: if zh { "zh" } else { "en" },
      class: "mx-auto w-full max-w-sm divide-y divide-border text-sm wrap-anywhere",
      div { class: row,
        dt { if zh { "下一个字段" } else { "Next field" } }
        dd { Kbd { size: KbdSize::Sm, class: "text-[0.6875rem]", "Tab" } }
      }
      div { class: row,
        dt { if zh { "上一个字段" } else { "Previous field" } }
        dd { dir: "ltr", class: "flex max-w-full flex-wrap items-center gap-0.5",
          Kbd { size: KbdSize::Sm, class: "text-[0.6875rem]", "Shift" }
          "+"
          Kbd { size: KbdSize::Sm, class: "text-[0.6875rem]", "Tab" }
        }
      }
      div { class: row,
        dt { if zh { "切换复选框" } else { "Toggle checkbox" } }
        dd { Kbd { "Space" } }
      }
      div { class: row,
        dt { if zh { "触发按钮" } else { "Activate button" } }
        dd { class: "max-w-full", Kbd { size: KbdSize::Lg, "Enter" } }
      }
    }
  }
}
