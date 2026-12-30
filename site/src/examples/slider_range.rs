use dioxus::prelude::*;
use dioxus_shadcn::{Label, RangeSlider};

#[component]
pub fn SliderRangeDemo(#[props(default)] zh: bool) -> Element {
  let mut price = use_signal(|| (20.0, 80.0));
  let (low, high) = price();

  rsx! {
    div { lang: if zh { "zh" } else { "en" }, class: "grid max-w-sm grid-cols-1 gap-2",
      div { class: "flex flex-wrap items-baseline justify-between gap-x-2",
        Label { id: "price-range-label", if zh { "价格" } else { "Price" } }
        span { dir: "ltr", class: "text-sm text-muted-foreground tabular-nums", "${low} – ${high}" }
      }
      RangeSlider {
        "aria-labelledby": "price-range-label",
        class: "mx-[22px] min-h-[44px] w-auto",
        thumb_class: "after:size-[44px] focus-visible:z-10 focus-visible:outline-hidden",
        value: price(),
        max: 200.0,
        step: 5.0,
        min_steps_between: 2,
        start_label: if zh { "最低价（美元）" } else { "Minimum price (USD)" },
        end_label: if zh { "最高价（美元）" } else { "Maximum price (USD)" },
        on_value_change: move |next| price.set(next),
      }
    }
  }
}
