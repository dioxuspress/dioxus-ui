use dioxus::prelude::*;
use dioxus_shadcn::{Label, Switch, SwitchSize, UiDensity, use_density};

#[component]
pub fn SwitchBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut compact = use_signal(|| true);
  let mut wifi = use_signal(|| true);
  let mut focus_mode = use_signal(|| false);

  let (group, row) = if use_density() == UiDensity::Touch {
    (
      "grid gap-3 py-1.5",
      "grid min-h-8 grid-cols-[3.25rem_1fr] items-center gap-2 [&>button]:justify-self-center",
    )
  } else {
    ("grid gap-3", "flex items-center gap-2")
  };

  rsx! {
    div { class: group,
      div { class: row,
        Switch {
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
          id: "switch-basic-focus",
          size: SwitchSize::Lg,
          checked: focus_mode(),
          on_checked_change: move |checked| focus_mode.set(checked),
        }
        Label { r#for: "switch-basic-focus",
          if zh { "专注模式（大号）" } else { "Focus mode (Lg)" }
        }
      }
      div { class: row,
        Switch { id: "switch-basic-airplane", checked: true, disabled: true }
        Label { r#for: "switch-basic-airplane",
          if zh { "飞行模式（由管理员控制）" } else { "Airplane mode (managed)" }
        }
      }
    }
  }
}
