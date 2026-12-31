//! Radial Progress: a value from 0 to 100 drawn as a ring, with the percentage or a custom
//! label in the middle.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// How large the ring and its label are.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RadialProgressSize {
  /// A small ring with extra-small text.
  Sm,
  /// The standard ring.
  #[default]
  Md,
  /// A large ring with base-size text.
  Lg,
}

impl RadialProgressSize {
  /// The ring's diameter and text size classes. Fit the height so a flex row cannot stretch it.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "w-12 h-fit aspect-square text-xs",
      Self::Md => "w-20 h-fit aspect-square text-sm",
      Self::Lg => "w-28 h-fit aspect-square text-base",
    }
  }

  /// The ring's stroke width in the 100-unit view box.
  pub const fn stroke_width(self) -> f64 {
    match self {
      Self::Sm => 10.0,
      Self::Md => 8.0,
      Self::Lg => 7.0,
    }
  }
}

/// Stroke tone of a [`RadialProgress`] indicator ring.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RadialProgressVariant {
  /// Primary stroke (default).
  #[default]
  Default,
  /// Success stroke for completed or healthy progress.
  Success,
  /// Warning stroke for elevated usage or attention thresholds.
  Warning,
  /// Destructive stroke for critical or over-quota usage.
  Destructive,
  /// Informational stroke.
  Info,
}

impl RadialProgressVariant {
  /// The indicator stroke class for this tone.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Default => "stroke-primary",
      Self::Success => "stroke-success",
      Self::Warning => "stroke-warning",
      Self::Destructive => "stroke-destructive",
      Self::Info => "stroke-info",
    }
  }
}

const RADIAL_PROGRESS_BASE_CLASS: &str =
  "relative inline-grid max-w-full shrink-0 place-items-center font-medium tabular-nums";
const RADIAL_PROGRESS_TRACK_CLASS: &str = "stroke-muted";
const RADIAL_PROGRESS_INDICATOR_CORE_CLASS: &str = "transition-[stroke-dashoffset] duration-300 motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
// Children fill the slot; while it is empty the default percentage shows.
const RADIAL_PROGRESS_SLOT_CLASS: &str = "peer relative empty:hidden";
const RADIAL_PROGRESS_DEFAULT_LABEL_CLASS: &str = "relative hidden peer-empty:inline";

/// Classes for the root: base classes and the size's, with `class` merged over them.
pub fn radial_progress_class(size: RadialProgressSize, class: &str) -> String {
  merge_classes(classes([Some(RADIAL_PROGRESS_BASE_CLASS), Some(size.class())]), class)
}

/// Classes for the ring indicator with an explicit [`RadialProgressVariant`].
pub fn radial_progress_indicator_class(variant: RadialProgressVariant, class: &str) -> String {
  merge_classes(classes([Some(variant.class()), Some(RADIAL_PROGRESS_INDICATOR_CORE_CLASS)]), class)
}

/// The value clamped to 0 through 100; anything that is not a number is 0.
fn radial_progress_value(value: f64) -> f64 {
  if value.is_nan() { 0.0 } else { value.clamp(0.0, 100.0) }
}

/// The ring's radius and the dash offset that leaves `value` percent drawn.
fn radial_progress_geometry(value: f64, stroke_width: f64) -> (f64, f64, f64) {
  let radius = 50.0 - stroke_width / 2.0;
  let circumference = 2.0 * std::f64::consts::PI * radius;
  let offset = circumference * (1.0 - radial_progress_value(value) / 100.0);
  (radius, circumference, offset)
}

/// A circular progress bar for a value from 0 to 100. Children replace the
/// centered `{value}%` label. Name it with `aria-label` or
/// `aria-labelledby`.
#[component]
pub fn RadialProgress(
  value: f64,
  #[props(default)] size: RadialProgressSize,
  #[props(default)] variant: RadialProgressVariant,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = radial_progress_class(size, &class);
  let indicator_class = radial_progress_indicator_class(variant, "");
  let value = radial_progress_value(value);
  let stroke_width = size.stroke_width();
  let (radius, circumference, offset) = radial_progress_geometry(value, stroke_width);
  let rounded = value.round();

  rsx! {
    div {
      class,
      role: "progressbar",
      "aria-valuemin": "0",
      "aria-valuemax": "100",
      "aria-valuenow": "{rounded}",
      ..attributes,
      // The ring starts at the top and runs clockwise.
      svg {
        class: "absolute inset-0 size-full -rotate-90",
        view_box: "0 0 100 100",
        fill: "none",
        "aria-hidden": "true",
        circle {
          class: RADIAL_PROGRESS_TRACK_CLASS,
          cx: "50",
          cy: "50",
          r: "{radius}",
          stroke_width: "{stroke_width}",
        }
        circle {
          class: indicator_class,
          cx: "50",
          cy: "50",
          r: "{radius}",
          stroke_width: "{stroke_width}",
          stroke_linecap: "round",
          stroke_dasharray: "{circumference}",
          stroke_dashoffset: "{offset}",
        }
      }
      span { class: RADIAL_PROGRESS_SLOT_CLASS, {children} }
      span { class: RADIAL_PROGRESS_DEFAULT_LABEL_CLASS, "{rounded}%" }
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
  fn rings_fit_their_container_and_accept_explicit_sizes() {
    for (size, width) in [
      (RadialProgressSize::Sm, "w-12"),
      (RadialProgressSize::Md, "w-20"),
      (RadialProgressSize::Lg, "w-28"),
    ] {
      let class = radial_progress_class(size, "");
      assert!(class.contains(width));
      assert!(class.contains("h-fit"));
      assert!(class.contains("aspect-square"));
      assert!(class.contains("max-w-full"));
      let resized = radial_progress_class(size, "size-16 max-w-none");
      assert!(!resized.contains("max-w-full"));
      assert!(!resized.contains(width));
      assert!(!resized.contains("h-fit"));
      assert!(resized.ends_with("size-16 max-w-none"));
    }
  }

  #[test]
  fn ssr_radial_progress_is_a_progressbar() {
    fn app() -> Element {
      rsx! { RadialProgress { value: 72.4, "aria-label": "Storage used" } }
    }
    let html = render(app);

    assert!(html.contains("role=\"progressbar\""));
    assert!(html.contains("aria-valuemin=\"0\""));
    assert!(html.contains("aria-valuemax=\"100\""));
    assert!(html.contains("aria-valuenow=\"72\""));
    assert!(html.contains("aria-label=\"Storage used\""));
    assert!(html.contains(">72%</span>"));
    assert!(html.contains("motion-reduce:transition-none"));
    assert!(html.contains("in-[[data-dxui-motion=off]]:transition-none"));
  }

  #[test]
  fn ssr_radial_progress_supports_semantic_variants() {
    fn app() -> Element {
      rsx! {
        RadialProgress {
          value: 85.0,
          variant: RadialProgressVariant::Success,
          "aria-label": "Tasks done",
        }
      }
    }
    let html = render(app);

    assert!(html.contains("stroke-success"), "{html}");
    assert!(html.contains("motion-reduce:transition-none"));
    assert!(html.contains("in-[[data-dxui-motion=off]]:transition-none"));
    assert!(
      radial_progress_indicator_class(RadialProgressVariant::Destructive, "")
        .contains("stroke-destructive")
    );
  }

  #[test]
  fn value_is_clamped() {
    assert_eq!(radial_progress_value(-5.0), 0.0);
    assert_eq!(radial_progress_value(140.0), 100.0);
    assert_eq!(radial_progress_value(f64::NAN), 0.0);
  }

  #[test]
  fn geometry_draws_the_value() {
    let (radius, circumference, offset) = radial_progress_geometry(25.0, 8.0);

    assert_eq!(radius, 46.0);
    assert!((offset - circumference * 0.75).abs() < 1e-9);
    assert_eq!(radial_progress_geometry(100.0, 8.0).2, 0.0);
    assert!((radial_progress_geometry(0.0, 8.0).2 - circumference).abs() < 1e-9);
  }
}
