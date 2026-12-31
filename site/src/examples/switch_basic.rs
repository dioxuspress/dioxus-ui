use dioxus::prelude::*;
use dioxus_shadcn::{Label, Switch, SwitchSize};

#[component]
pub fn SwitchBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut compact = use_signal(|| true);
  let mut wifi = use_signal(|| true);
  let mut focus_mode = use_signal(|| false);

  let row = "grid auto-rows-[minmax(2rem,auto)] grid-cols-[3.25rem_1fr] items-center gap-x-2 gap-y-1.5 [&>button]:justify-self-center [&>label]:leading-snug @max-[12em]:[&>label]:col-span-full";
  // Keep the keyboard outline and thumb visible with 0.11.0 too.
  let contrast =
    "focus-visible:outline-hidden forced-colors:[&>span]:[background-color:ButtonText]";

  rsx! {
    div { class: "@container mx-auto grid w-full max-w-72 grid-cols-1 gap-3 py-1.5 wrap-anywhere",
      lang: if zh { "zh" } else { "en" },
      div { class: row,
        Switch {
          class: contrast,
          id: "switch-basic-compact",
          size: SwitchSize::Sm,
          checked: compact(),
          on_checked_change: move |checked| compact.set(checked),
        }
        Label { r#for: "switch-basic-compact",
          if zh { "精简通知（小号）" } else { "Compact notifications (Sm)" }
        }
      }
      div { class: row,
        Switch {
          class: contrast,
          id: "switch-basic-wifi",
          checked: wifi(),
          on_checked_change: move |checked| wifi.set(checked),
        }
        Label { r#for: "switch-basic-wifi",
          if zh { "无线网络（中号）" } else { "Wi-Fi (Md)" }
        }
      }
      div { class: row,
        Switch {
          class: contrast,
          id: "switch-basic-focus",
          size: SwitchSize::Lg,
          checked: focus_mode(),
          on_checked_change: move |checked| focus_mode.set(checked),
        }
        Label { r#for: "switch-basic-focus",
          if zh { "专注模式（大号）" } else { "Focus mode (Lg)" }
        }
      }
      // Leave space so a tap on the disabled track cannot activate Focus mode.
      div { class: "{row} border-t border-border pt-3",
        Switch { class: contrast, id: "switch-basic-airplane", checked: true, disabled: true }
        Label { r#for: "switch-basic-airplane",
          if zh { "飞行模式（由管理员控制）" } else { "Airplane mode (managed)" }
        }
      }
    }
  }
}
