//! Rating: lets the user pick a score from one to five stars, or to another
//! maximum.

use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

use crate::density::{density_control_class, use_density};
use crate::element_id::next_element_id;

/// Star dimensions of a [`Rating`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RatingSize {
  /// Compact 16-pixel stars for inline cards and tables.
  Sm,
  /// Standard 24-pixel stars (default).
  #[default]
  Md,
  /// Prominent 32-pixel stars for review prompts.
  Lg,
}

impl RatingSize {
  /// The width and height class for each star.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "size-4",
      Self::Md => "size-6",
      Self::Lg => "size-8",
    }
  }
}

const RATING_BASE_CLASS: &str = "inline-flex flex-wrap items-center gap-1";
// The mask that draws the star would clip a focus outline, so the wrapper
// shows it. After arrow navigation WebKit can focus a radio without matching
// :focus-visible, so track focus within the label.
const RATING_STAR_WRAPPER_CLASS: &str = "inline-flex rounded-sm focus-within:outline-2 focus-within:outline-offset-1 focus-within:outline-[color:var(--dxui-focus,var(--foreground))]";
// Share the two SVG masks across the row. The standalone helper also
// supplies these variables when there is no Rating ancestor.
const RATING_STAR_VARS_CLASS: &str = "supports-[color:light-dark(oklch(from_red_l_c_h),red)]:[--dxui-rating-fill:light-dark(oklch(from_var(--warning)_min(l,0.55)_c_h),var(--warning))] \
  [--dxui-rating-solid:url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2024%2024%27%3E%3Cpath%20d=%27M12%202l3.09%206.26L22%209.27l-5%204.87%201.18%206.88L12%2017.77l-6.18%203.25L7%2014.14%202%209.27l6.91-1.01L12%202z%27/%3E%3C/svg%3E)] \
  [--dxui-rating-empty:url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2024%2024%27%3E%3Cpath%20fill=%27none%27%20stroke=%27black%27%20stroke-width=%272%27%20stroke-linejoin=%27round%27%20d=%27M12%202l3.09%206.26L22%209.27l-5%204.87%201.18%206.88L12%2017.77l-6.18%203.25L7%2014.14%202%209.27l6.91-1.01L12%202z%27/%3E%3C/svg%3E)]";
// Hollow stars preserve the score when the system supplies a single ink color.
const RATING_STAR_CORE_CLASS: &str = "appearance-none focus-visible:outline-none bg-muted-foreground data-[filled=true]:bg-[color:var(--dxui-rating-fill,var(--warning))] \
  forced-colors:[background-color:CanvasText]! [mask:var(--dxui-rating-solid)_center/contain_no-repeat] data-[filled=false]:[mask-image:var(--dxui-rating-empty)]";
const RATING_STAR_INTERACTIVE_CLASS: &str =
  "cursor-pointer disabled:cursor-not-allowed disabled:opacity-50";
const RATING_STAR_READONLY_CLASS: &str = "inline-block shrink-0";

/// Classes for the row of stars, with `class` merged over them.
pub fn rating_class(class: &str) -> String {
  merge_classes(classes([Some(RATING_BASE_CLASS), Some(RATING_STAR_VARS_CLASS)]), class)
}

/// Classes for an individual star with explicit `size` and `read_only` mode.
pub fn rating_star_class(size: RatingSize, read_only: bool, class: &str) -> String {
  merge_classes(star_classes(size, read_only, RATING_STAR_VARS_CLASS), class)
}

fn star_classes(size: RatingSize, read_only: bool, extra: &str) -> String {
  let mode = if read_only { RATING_STAR_READONLY_CLASS } else { RATING_STAR_INTERACTIVE_CLASS };
  classes([Some(size.class()), Some(mode), Some(RATING_STAR_CORE_CLASS), Some(extra)])
}

fn rating_has_accessible_name(attributes: &[Attribute]) -> bool {
  attributes
    .iter()
    .any(|attribute| attribute.name == "aria-label" || attribute.name == "aria-labelledby")
}

/// A star rating from 0 (none) to `max`, as a radio group: the arrow keys
/// move between stars, and a change calls `on_value_change` with the chosen
/// star. Name the group with `aria-label`. Each star is named "{n} of {max}"
/// by default. Set `lang: "zh"` on Rating for Chinese score names.
/// Set `read_only: true` to display a static score at full contrast without
/// interactive radio controls.
#[component]
pub fn Rating(
  #[props(default)] value: u8,
  #[props(default = 5)] max: u8,
  #[props(default)] size: RatingSize,
  #[props(default)] read_only: bool,
  #[props(default)] name: Option<String>,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] on_value_change: Option<EventHandler<u8>>,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
  let class = rating_class(&class);
  let generated_name = use_hook(|| format!("dxui-rating-{}", next_element_id()));

  let chinese = attributes.iter().any(|attr| {
    attr.name == "lang"
      && matches!(&attr.value, dioxus::dioxus_core::AttributeValue::Text(lang)
        if lang.split('-').next().is_some_and(|tag| tag.eq_ignore_ascii_case("zh")))
  });
  let score_name = |score: u8| {
    if chinese { format!("{score} 分，共 {max} 分") } else { format!("{score} of {max}") }
  };

  if read_only {
    let fallback_label = (!rating_has_accessible_name(&attributes)).then(|| score_name(value));
    let star_item_class = star_classes(size, true, "");

    return rsx! {
      div {
        class,
        role: "img",
        "aria-label": fallback_label,
        "data-readonly": "true",
        ..attributes,
        for star in 1..=max {
          span {
            key: "{star}",
            class: star_item_class.clone(),
            "aria-hidden": "true",
            "data-filled": star <= value,
          }
        }
      }
    };
  }

  // Chrome can retarget a tap on an enlarged label to a neighboring radio.
  // Size the input itself for Touch and keep the star at its visual size.
  let density = use_density();
  let star_input_class = star_classes(size, false, density_control_class(density));
  let mask_size = (density == UiDensity::Touch).then_some(match size {
    RatingSize::Sm => "1rem",
    RatingSize::Md => "1.5rem",
    RatingSize::Lg => "2rem",
  });
  let name = name.unwrap_or(generated_name);

  rsx! {
    div { class, role: "radiogroup", ..attributes,
      for star in 1..=max {
        label { key: "{star}", class: RATING_STAR_WRAPPER_CLASS,
          input {
            class: star_input_class.clone(),
            mask_size,
            r#type: "radio",
            name: name.clone(),
            value: "{star}",
            checked: star == value,
            disabled,
            "aria-label": score_name(star),
            "data-filled": star <= value,
            onchange: move |_| {
              if let Some(handler) = on_value_change {
                handler.call(star);
              }
            },
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  #[test]
  fn ssr_rating_is_a_group_of_named_radios() {
    fn app() -> Element {
      rsx! { Rating { value: 3, name: "product", "aria-label": "Product rating" } }
    }
    let html = render(app);

    assert!(html.contains("role=\"radiogroup\""));
    assert!(html.contains("aria-label=\"Product rating\""));
    assert_eq!(html.matches("type=\"radio\"").count(), 5);
    assert_eq!(html.matches("name=\"product\"").count(), 5);
    assert!(html.contains("aria-label=\"3 of 5\""));
    assert_eq!(
      html.matches("data-filled=true").count() + html.matches("data-filled=\"true\"").count(),
      3
    );
    assert_eq!(html.matches("checked").count(), 1);
  }

  #[test]
  fn filled_color_can_be_overridden() {
    let class = rating_star_class(RatingSize::Md, false, "data-[filled=true]:bg-primary");
    assert!(class.contains("data-[filled=true]:bg-primary"));
    assert_eq!(class.matches("data-[filled=true]:bg-").count(), 1);
    assert_eq!(class.matches("data:image/svg+xml").count(), 2);
  }

  #[test]
  fn ssr_rating_keeps_focus_outside_the_star_masks() {
    fn app() -> Element {
      rsx! {
        Rating { max: 2, value: 1 }
        Rating { max: 2, value: 1, read_only: true }
      }
    }
    let html = render(app);
    assert_eq!(html.matches("focus-within:outline-2").count(), 2);
    assert_eq!(html.matches("CanvasText").count(), 4);
    // Each group defines its masks once, regardless of the number of stars.
    assert_eq!(html.matches("data:image/svg+xml").count(), 4);
    assert_eq!(html.matches("stroke-width").count(), 2);
    assert!(!html.contains("forced-color-adjust-none"));
  }

  #[test]
  fn ssr_rating_wraps_and_reserves_space_only_for_touch_controls() {
    use crate::DensityProvider;
    fn app() -> Element {
      rsx! {
        Rating { max: 1 }
        DensityProvider { density: UiDensity::Touch,
          Rating { max: 2, disabled: true, size: RatingSize::Sm }
          Rating { max: 1, read_only: true }
        }
      }
    }
    let html = render(app);
    assert_eq!(html.matches("flex-wrap").count(), 3, "{html}");
    assert_eq!(html.matches("min-h-11").count(), 2);
    assert_eq!(html.matches("min-w-11").count(), 2);
    assert_eq!(html.matches(" disabled=true").count(), 2);
    assert_eq!(html.matches("mask-size:1rem").count(), 2, "{html}");
    assert!(!rating_class("flex-nowrap").contains("flex-wrap"));
  }

  #[test]
  fn ssr_rating_uses_explicit_chinese_language_and_respects_image_names() {
    fn app() -> Element {
      rsx! {
        Rating { lang: "ZH-Hant", max: 10 }
        Rating { lang: "zh", value: 0, read_only: true }
        Rating { lang: "zh-CN", value: 4, read_only: true, "aria-label": "平均四星" }
        Rating { lang: "zha", max: 1 }
      }
    }
    let html = render(app);
    assert!(html.contains("lang=\"ZH-Hant\""));
    assert!(html.contains("aria-label=\"7 分，共 10 分\""), "{html}");
    assert!(html.contains("aria-label=\"0 分，共 5 分\""));
    assert!(html.contains("aria-label=\"平均四星\""));
    assert!(!html.contains("4 分，共 5 分"));
    assert!(html.contains("aria-label=\"1 of 1\""));
  }

  #[test]
  fn ssr_ratings_get_distinct_names() {
    fn app() -> Element {
      rsx! {
        Rating { max: 1 }
        Rating { max: 1 }
      }
    }
    let html = render(app);
    let names =
      html.split("name=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect::<Vec<_>>();

    assert_eq!(names.len(), 2);
    assert_ne!(names[0], names[1]);
  }

  #[test]
  fn ssr_read_only_rating_renders_static_img_and_sizes() {
    fn app() -> Element {
      rsx! { Rating { value: 4, size: RatingSize::Sm, read_only: true } }
    }
    let html = render(app);

    assert!(html.contains("role=\"img\""), "{html}");
    assert!(html.contains("aria-label=\"4 of 5\""), "{html}");
    assert!(html.contains("data-readonly=\"true\""), "{html}");
    assert!(html.contains("size-4"), "{html}");
    assert!(!html.contains("type=\"radio\""), "{html}");
    assert!(!html.contains("opacity-50"), "{html}");
  }
}
