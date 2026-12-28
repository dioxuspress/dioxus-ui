use dioxus::prelude::*;
use dioxus_shadcn::{Rating, RatingSize, UiDensity, use_density};

#[component]
pub fn RatingReviewDemo(#[props(default)] zh: bool) -> Element {
  let mut quality = use_signal(|| 4_u8);
  let mut service = use_signal(|| 7_u8);
  let (lang, quality_name, service_name) = if zh {
    ("zh", "商品质量", "客户服务")
  } else {
    ("en", "Product quality", "Customer service")
  };
  let caption = "flex flex-wrap items-baseline justify-between gap-x-2 font-medium";
  let score = "font-semibold tabular-nums";
  // On 0.11.0, let the radios receive taps through the old label overlay.
  let (targets, large, medium) = if use_density() == UiDensity::Touch {
    (
      "[&_label]:after:hidden [&_input]:min-h-11 [&_input]:min-w-11",
      "[&_input]:[mask-size:2rem]",
      "@max-[29.75rem]:max-w-[14.75rem] [&_input]:[mask-size:1.5rem]",
    )
  } else {
    ("", "", "@max-[17.25rem]:max-w-[8.5rem]")
  };

  rsx! {
    div { class: "@container mx-auto grid max-w-[29.75rem] grid-cols-1 gap-5 text-sm {targets}",
      div { class: "grid gap-1",
        p { class: caption,
          "{quality_name}"
          span { class: score, dir: "ltr", "{quality} / 5" }
        }
        Rating {
          lang,
          class: "flex-wrap {large}",
          "aria-label": quality_name,
          size: RatingSize::Lg,
          value: quality(),
          on_value_change: move |value| quality.set(value),
        }
      }
      div { class: "grid gap-1",
        p { class: caption,
          "{service_name}"
          span { class: score, dir: "ltr", "{service} / 10" }
        }
        Rating {
          lang,
          class: "flex-wrap {medium}",
          "aria-label": service_name,
          max: 10,
          value: service(),
          on_value_change: move |value| service.set(value),
        }
      }
      div { class: "grid gap-1 border-t border-border pt-4 text-muted-foreground",
        p { class: caption,
          if zh { "已购用户均分" } else { "Verified average" }
          span { class: score, dir: "ltr", "4.0 / 5" }
        }
        Rating {
          lang,
          class: "flex-wrap",
          value: 4,
          size: RatingSize::Sm,
          read_only: true,
          "aria-label": if zh { "已购用户均分，5 星中 4 星" } else { "Verified average, 4 of 5 stars" },
        }
      }
    }
  }
}
