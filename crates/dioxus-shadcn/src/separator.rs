//! Separator: a thin line that divides content, exposed as a separator or hidden
//! as decoration.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Which way the line runs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SeparatorOrientation {
  /// A full-width line between stacked content.
  #[default]
  Horizontal,
  /// A full-height line between side-by-side content.
  Vertical,
}

impl SeparatorOrientation {
  /// The line's size: one pixel thick, full length.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Horizontal => "h-px w-full",
      Self::Vertical => "h-full w-px",
    }
  }

  /// The `aria-orientation` value: `horizontal` or `vertical`.
  pub const fn aria_orientation(self) -> &'static str {
    match self {
      Self::Horizontal => "horizontal",
      Self::Vertical => "vertical",
    }
  }
}

const SEPARATOR_BASE_CLASS: &str = "shrink-0 bg-border forced-colors:[background-color:CanvasText]";

/// Classes for the line: border color, the orientation's size, then `class` merged
/// over them.
pub fn separator_class(orientation: SeparatorOrientation, class: &str) -> String {
  merge_classes(classes([Some(SEPARATOR_BASE_CLASS), Some(orientation.class())]), class)
}

#[component]
pub fn Separator(
  #[props(default)] orientation: SeparatorOrientation,
  #[props(default)] class: String,
  #[props(default)] decorative: bool,
) -> Element {
  let class = separator_class(orientation, &class);
  let role = if decorative { "presentation" } else { "separator" };
  let aria_hidden = decorative.to_string();

  rsx! {
    div {
      class,
      role,
      "aria-hidden": aria_hidden,
      "aria-orientation": (!decorative).then_some(orientation.aria_orientation()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn separator_class_reflects_orientation() {
    let actual = separator_class(SeparatorOrientation::Vertical, "mx-2");

    assert!(actual.contains(SEPARATOR_BASE_CLASS));
    assert!(actual.contains("h-full w-px"));
    assert!(actual.ends_with("mx-2"));
  }

  #[test]
  fn system_fill_and_normal_fill_can_be_overridden_independently() {
    // Keep test-only utilities out of the scoped Tailwind scan.
    let normal = concat!("bg-", "primary");
    let forced = concat!("forced-colors:[background-color:", "Highlight]");
    let horizontal = separator_class(SeparatorOrientation::Horizontal, normal);
    assert!(horizontal.contains("forced-colors:[background-color:CanvasText]"));
    assert!(horizontal.contains(normal));
    assert!(!horizontal.contains("bg-border"));

    let vertical = separator_class(SeparatorOrientation::Vertical, forced);
    assert!(vertical.contains("bg-border"));
    assert!(vertical.contains(forced));
    assert!(!vertical.contains("CanvasText"));
  }

  #[test]
  fn only_semantic_lines_expose_orientation() {
    let mut dom = VirtualDom::new(|| {
      rsx! {
        Separator {}
        Separator { orientation: SeparatorOrientation::Vertical }
        Separator { decorative: true }
        Separator { decorative: true, orientation: SeparatorOrientation::Vertical }
      }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(html.matches(r#"role="separator""#).count(), 2);
    assert_eq!(html.matches(r#"role="presentation""#).count(), 2);
    assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 2);
    for orientation in ["horizontal", "vertical"] {
      assert_eq!(html.matches(&format!(r#"aria-orientation="{orientation}""#)).count(), 1);
    }
  }
}
