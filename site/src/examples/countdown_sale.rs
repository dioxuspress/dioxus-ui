use dioxus::prelude::*;
use dioxus_shadcn::{Countdown, countdown_parts};

#[component]
pub fn CountdownSaleDemo() -> Element {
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

  rsx! {
    div { class: "grid gap-6",
      p { class: "text-sm text-muted-foreground",
        "Sale ends in "
        Countdown { class: "text-foreground", remaining: remaining(), "aria-label": "Sale ends in" }
      }
      // countdown_parts gives the numbers for a layout with unit labels.
      div { class: "grid max-w-xs grid-cols-4 gap-1 sm:gap-3", role: "timer", "aria-label": "Sale ends in",
        for (value, unit) in [(parts.days, "days"), (parts.hours, "hours"), (parts.minutes, "min"), (parts.seconds, "sec")] {
          div { key: "{unit}", class: "grid place-items-center rounded-md bg-muted px-1 py-2",
            span { class: "text-3xl font-semibold tabular-nums", "{value:02}" }
            span { class: "text-xs text-muted-foreground", "{unit}" }
          }
        }
      }
    }
  }
}
