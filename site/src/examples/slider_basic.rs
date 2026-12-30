use dioxus::prelude::*;
use dioxus_shadcn::{Label, Slider, SliderOrientation};

#[component]
pub fn SliderBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut volume = use_signal(|| 40.0);
  let mut balance = use_signal(|| 50.0);

  rsx! {
    div {
      lang: if zh { "zh" } else { "en" },
      class: "flex max-w-sm flex-wrap items-start gap-6 text-sm tabular-nums",
      div { class: "grid min-w-0 grow basis-40 grid-cols-1 gap-2",
        div { class: "flex flex-wrap items-baseline justify-between gap-x-2",
          Label { id: "slider-basic-volume", if zh { "音量" } else { "Volume" } }
          span { class: "text-muted-foreground", "{volume}%" }
        }
        // A 44 px target extends 22 px past each track endpoint.
        Slider {
          "aria-labelledby": "slider-basic-volume",
          "aria-valuetext": "{volume}%",
          class: "mx-[22px] min-h-[44px] w-auto",
          thumb_class: "after:size-[44px]",
          step: 5.0,
          value: volume(),
          on_value_change: move |value| volume.set(value),
        }
        div { class: "mt-2 flex flex-wrap items-baseline justify-between gap-x-2",
          Label { id: "slider-basic-locked", if zh { "已锁定" } else { "Locked" } }
          span { class: "text-muted-foreground", "30%" }
        }
        Slider {
          "aria-labelledby": "slider-basic-locked",
          "aria-valuetext": "30%",
          class: "mx-[22px] min-h-[44px] w-auto data-[disabled=true]:opacity-50",
          thumb_class: "after:size-[44px]",
          value: 30.0,
          disabled: true,
        }
      }
      div { class: "grid grow justify-items-center gap-2",
        Label { id: "slider-basic-balance", if zh { "平衡" } else { "Balance" } }
        Slider {
          "aria-labelledby": "slider-basic-balance",
          "aria-valuetext": "{balance}%",
          class: "my-[22px] h-20 min-w-[44px]",
          thumb_class: "after:size-[44px]",
          orientation: SliderOrientation::Vertical,
          step: 10.0,
          value: balance(),
          on_value_change: move |value| balance.set(value),
        }
        span { class: "text-muted-foreground", "{balance}%" }
      }
    }
  }
}
