//! Progress: a bar that shows how much of a bounded task is done.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Fill tone of a [`Progress`] bar indicator.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProgressVariant {
  /// Primary fill (default).
  #[default]
  Default,
  /// Success fill for completed or healthy progress.
  Success,
  /// Warning fill for elevated usage or attention thresholds.
  Warning,
  /// Destructive fill for critical or over-quota usage.
  Destructive,
  /// Informational fill.
  Info,
}

impl ProgressVariant {
  /// The indicator background class for this tone.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Default => "bg-primary",
      Self::Success => "bg-success",
      Self::Warning => "bg-warning",
      Self::Destructive => "bg-destructive",
      Self::Info => "bg-info",
    }
  }
}

/// Track height of a [`Progress`] bar.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProgressSize {
  /// Hairline 6px track.
  Xs,
  /// Compact 10px track.
  Sm,
  /// Standard 16px track (default).
  #[default]
  Md,
  /// Prominent 20px track.
  Lg,
}

impl ProgressSize {
  /// The track height class for this size.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Xs => "h-1.5",
      Self::Sm => "h-2.5",
      Self::Md => "h-4",
      Self::Lg => "h-5",
    }
  }
}

const PROGRESS_CORE_CLASS: &str = "relative w-full overflow-hidden rounded-full bg-muted forced-colors:outline forced-colors:-outline-offset-1 forced-colors:outline-[CanvasText]";
const PROGRESS_INDICATOR_CORE_CLASS: &str = "h-full transition-[width] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none forced-colors:[background-color:Highlight]";

/// Classes for the track: base classes with `class` merged over them.
pub fn progress_class(class: &str) -> String {
  progress_sized_class(ProgressSize::Md, class)
}

/// Classes for the track with an explicit [`ProgressSize`].
pub fn progress_sized_class(size: ProgressSize, class: &str) -> String {
  merge_classes(classes([Some(PROGRESS_CORE_CLASS), Some(size.class())]), class)
}

/// Classes for the filled indicator inside the track: base classes with `class`
/// merged over them.
pub fn progress_indicator_class(class: &str) -> String {
  progress_indicator_variant_class(ProgressVariant::Default, class)
}

/// Classes for the filled indicator with an explicit [`ProgressVariant`].
pub fn progress_indicator_variant_class(variant: ProgressVariant, class: &str) -> String {
  merge_classes(classes([Some(PROGRESS_INDICATOR_CORE_CLASS), Some(variant.class())]), class)
}

/// Horizontal progress bar with semantic tone and track size options.
/// An invalid maximum renders an empty default range. NaN counts as zero.
#[component]
pub fn Progress(
  #[props(default)] value: f32,
  #[props(default = 100.0)] max: f32,
  #[props(default)] variant: ProgressVariant,
  #[props(default)] size: ProgressSize,
  #[props(default)] class: String,
  #[props(default)] indicator_class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
  let class = progress_sized_class(size, &class);
  let indicator_class = progress_indicator_variant_class(variant, &indicator_class);
  let (value, max) =
    if max.is_finite() && max > 0.0 { (value.max(0.0).min(max), max) } else { (0.0, 100.0) };
  // Widen before scaling so even f32::MAX is safe and 3 of 5 yields exactly 60%.
  let percent = (f64::from(value) * 100.0 / f64::from(max)) as f32;

  rsx! {
    div {
      role: "progressbar",
      class,
      "aria-valuemin": "0",
      "aria-valuemax": max.to_string(),
      "aria-valuenow": value.to_string(),
      ..attributes,
      div {
        class: indicator_class,
        style: "width: {percent}%;",
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn progress_class_appends_user_class() {
    let actual = progress_class("h-2");

    assert!(!actual.contains("h-4"));
    assert!(actual.contains("bg-muted"));
    assert!(actual.ends_with("h-2"));
  }

  fn check_bar(value: f32, max: f32, now: f32, upper: f32, percent: u8) {
    let html = dioxus_ssr::render_element(rsx! { Progress { value, max, "aria-label": "Files" } });
    for expected in [
      format!(r#"aria-valuenow="{now}""#),
      format!(r#"aria-valuemax="{upper}""#),
      format!("width: {percent}%;"),
    ] {
      assert!(html.contains(&expected), "missing {expected} in {html}");
    }
  }

  #[test]
  fn invalid_maxima_render_an_empty_default_range() {
    for max in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0] {
      check_bar(10.0, max, 0.0, 100.0, 0);
    }
  }

  #[test]
  fn progress_uses_the_same_clamped_range_for_aria_and_fill() {
    check_bar(3.0, 5.0, 3.0, 5.0, 60);
    check_bar(0.5, 2.0, 0.5, 2.0, 25);
    check_bar(f32::MAX, f32::MAX, f32::MAX, f32::MAX, 100);
    for value in [150.0, f32::INFINITY] {
      check_bar(value, 100.0, 100.0, 100.0, 100);
    }
    for value in [-10.0, f32::NEG_INFINITY, f32::NAN] {
      check_bar(value, 100.0, 0.0, 100.0, 0);
    }
  }

  #[test]
  fn progress_supports_semantic_variants_and_sizes() {
    let track = progress_sized_class(ProgressSize::Xs, "");
    let indicator = progress_indicator_variant_class(ProgressVariant::Success, "");

    assert!(track.contains("h-1.5"));
    assert!(indicator.contains("bg-success"));
  }
}
