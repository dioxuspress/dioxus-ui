use dioxus::prelude::*;
use dioxus_shadcn::{Countdown, countdown_parts};

#[component]
pub fn CountdownSaleDemo(#[props(default)] zh: bool) -> Element {
  let remaining = use_signal(|| 2 * 86_400 + 10 * 3_600 + 24 * 60 + 59_u64);

  // Dropping the component cancels both the future and its pending timeout.
  #[cfg(target_arch = "wasm32")]
  use_future(move || async move {
    let mut remaining = remaining;
    while remaining() > 0 {
      gloo_timers::future::TimeoutFuture::new(1000).await;
      remaining -= 1;
    }
  });

  let parts = countdown_parts(remaining());
  let label = if zh { "距活动结束" } else { "Sale ends in" };
  let units = if zh { ["天", "时", "分", "秒"] } else { ["days", "hours", "min", "sec"] };
  let values = [parts.days, parts.hours, parts.minutes, parts.seconds];

  rsx! {
    div { class: "@container mx-auto grid w-full max-w-xs grid-cols-1 gap-3", lang: if zh { "zh" } else { "en" },
      p { class: "flex flex-wrap items-baseline justify-between gap-x-2 gap-y-1 text-sm text-muted-foreground",
        "{label}"
        Countdown {
          class: "text-foreground @max-[8rem]:[&>span]:px-0",
          dir: "ltr",
          remaining: remaining(),
          "aria-label": label,
        }
      }
      // countdown_parts gives the numbers for a layout with unit labels.
      div {
        class: "grid grid-cols-2 gap-px overflow-hidden rounded-lg border border-border bg-border @[15rem]:grid-cols-4",
        role: "timer", "aria-label": label,
        for (value, unit) in values.into_iter().zip(units) {
          div { key: "{unit}", class: "grid place-items-center gap-1 bg-background py-3",
            span { class: "text-2xl font-semibold tabular-nums @[18rem]:text-3xl", "{value:02}" }
            span { class: "text-xs wrap-anywhere text-muted-foreground", "{unit}" }
          }
        }
      }
    }
  }
}
