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
  // Keep the published 0.11.0 example readable when shadows disappear.
  let focus = "[&_label:focus-within]:[box-shadow:none] [&_label:focus-within]:outline-2 [&_label:focus-within]:outline-offset-1 [&_label:focus-within]:outline-[color:var(--dxui-focus,var(--foreground))]";
  let stars = "forced-colors:[&_[data-filled]]:[background-color:CanvasText]! \
    supports-[color:light-dark(oklch(from_red_l_c_h),red)]:[&_[data-filled=true]]:bg-[color:light-dark(oklch(from_var(--warning)_min(l,0.55)_c_h),var(--warning))] \
    [&_[data-filled=false]]:bg-muted-foreground \
    [&_[data-filled=false]]:[mask-image:url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2024%2024%27%3E%3Cpath%20fill=%27none%27%20stroke=%27black%27%20stroke-width=%272%27%20stroke-linejoin=%27round%27%20d=%27M12%202l3.09%206.26L22%209.27l-5%204.87%201.18%206.88L12%2017.77l-6.18%203.25L7%2014.14%202%209.27l6.91-1.01L12%202z%27/%3E%3C/svg%3E)]";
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
    div { class: "@container mx-auto grid max-w-[29.75rem] grid-cols-1 gap-5 text-sm {targets} {focus} {stars}",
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
