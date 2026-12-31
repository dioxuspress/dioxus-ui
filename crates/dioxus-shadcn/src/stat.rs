//! Stat: key numbers, such as revenue or sign-ups, each with a title, an optional
//! description, and an optional figure.

use crate::default_attribute::default_attribute;
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Which way a `StatGroup` lays out its stats.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StatGroupOrientation {
  /// Side by side in one row, divided by vertical rules; scrolls when too wide.
  #[default]
  Horizontal,
  /// Stacked in one column, divided by horizontal rules.
  Vertical,
}

impl StatGroupOrientation {
  /// The grid flow and dividers for this orientation.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Horizontal => {
        "grid-flow-col divide-x auto-cols-[minmax(min(100%,12rem),1fr)] overflow-x-auto snap-x snap-mandatory focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-[color:var(--dxui-focus,var(--card-foreground))]"
      }
      Self::Vertical => "grid-flow-row divide-y",
    }
  }
}

const STAT_GROUP_BASE_CLASS: &str = "inline-grid max-w-full divide-border rounded-lg border border-border bg-card text-card-foreground";
// Inline size containment lets the figure respond to its own stat. Give the
// shrink-to-fit group an intrinsic track width even when content is contained.
const STAT_BASE_CLASS: &str = "grid min-w-0 snap-start grid-cols-[minmax(0,1fr)_auto] content-start px-[min(1.5rem,4%)] py-4 wrap-anywhere [container:stat/inline-size] [contain-intrinsic-inline-size:15rem]";
const STAT_TITLE_BASE_CLASS: &str = "col-start-1 text-sm text-muted-foreground";
const STAT_VALUE_BASE_CLASS: &str = "col-start-1 text-3xl font-bold tracking-tight tabular-nums";
const STAT_DESCRIPTION_BASE_CLASS: &str = "col-start-1 text-xs text-muted-foreground";
const STAT_FIGURE_BASE_CLASS: &str = "col-start-2 row-span-3 row-start-1 self-center ms-3 @max-[12em]/stat:col-start-1 @max-[12em]/stat:row-start-4 @max-[12em]/stat:row-span-1 @max-[12em]/stat:ms-0 @max-[12em]/stat:mt-2";

/// Classes for the group: base classes, the orientation's, then `class` merged over
/// them.
pub fn stat_group_class(orientation: StatGroupOrientation, class: &str) -> String {
  merge_classes(classes([Some(STAT_GROUP_BASE_CLASS), Some(orientation.class())]), class)
}

/// Classes for one stat: base classes with `class` merged over them.
pub fn stat_class(class: &str) -> String {
  merge_classes(classes([Some(STAT_BASE_CLASS)]), class)
}

/// Classes for the title: base classes with `class` merged over them.
pub fn stat_title_class(class: &str) -> String {
  merge_classes(classes([Some(STAT_TITLE_BASE_CLASS)]), class)
}

/// Classes for the value: base classes with `class` merged over them.
pub fn stat_value_class(class: &str) -> String {
  merge_classes(classes([Some(STAT_VALUE_BASE_CLASS)]), class)
}

/// Classes for the description: base classes with `class` merged over them.
pub fn stat_description_class(class: &str) -> String {
  merge_classes(classes([Some(STAT_DESCRIPTION_BASE_CLASS)]), class)
}

/// Classes for the figure beside the text: base classes with `class` merged over
/// them.
pub fn stat_figure_class(class: &str) -> String {
  merge_classes(classes([Some(STAT_FIGURE_BASE_CLASS)]), class)
}

/// A definition list of stats; each `Stat` inside pairs a title with its
/// value for assistive technology.
#[component]
pub fn StatGroup(
  #[props(default)] orientation: StatGroupOrientation,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stat_group_class(orientation, &class);

  let tabindex = match orientation {
    StatGroupOrientation::Horizontal => default_attribute(&attributes, "tabindex", "0"),
    StatGroupOrientation::Vertical => None,
  };

  rsx! {
    dl { class, tabindex, ..attributes, {children} }
  }
}

/// One stat; place it inside a `StatGroup`, title first.
#[component]
pub fn Stat(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stat_class(&class);

  rsx! {
    div { class, ..attributes, {children} }
  }
}

#[component]
pub fn StatTitle(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stat_title_class(&class);

  rsx! {
    dt { class, ..attributes, {children} }
  }
}

#[component]
pub fn StatValue(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stat_value_class(&class);

  rsx! {
    dd { class, ..attributes, {children} }
  }
}

#[component]
pub fn StatDescription(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stat_description_class(&class);

  rsx! {
    dd { class, ..attributes, {children} }
  }
}

/// An icon or image beside the stat; mark a purely decorative icon
/// `aria-hidden`.
#[component]
pub fn StatFigure(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stat_figure_class(&class);

  rsx! {
    dd { class, ..attributes, {children} }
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
  fn ssr_stats_form_a_definition_list() {
    fn app() -> Element {
      rsx! {
        StatGroup {
          Stat {
            StatTitle { "Revenue" }
            StatValue { "$45,231" }
            StatDescription { "+20% from last month" }
          }
        }
      }
    }
    let html = render(app);

    assert!(html.starts_with("<dl"));
    assert!(html.contains("<div class=\"grid"));
    assert!(html.contains("<dt class=\"col-start-1 text-sm"));
    assert!(html.contains(">Revenue</dt><dd"));
    assert!(html.contains(">$45,231</dd>"));
  }

  #[test]
  fn ssr_only_horizontal_groups_default_to_a_tab_stop() {
    fn app() -> Element {
      rsx! {
        StatGroup { "aria-label": "Metrics" }
        StatGroup { tabindex: "-1" }
        StatGroup { orientation: StatGroupOrientation::Vertical }
      }
    }
    let html = render(app);
    let mut groups = html.split("</dl>");
    let horizontal = groups.next().unwrap();
    assert!(horizontal.contains(r#"tabindex="0""#));
    assert!(horizontal.contains(r#"aria-label="Metrics""#));
    assert!(groups.next().unwrap().contains(r#"tabindex="-1""#));
    assert!(!groups.next().unwrap().contains("tabindex"));
    assert_eq!(html.matches("tabindex=").count(), 2);
  }

  #[test]
  fn horizontal_focus_color_can_change_without_losing_the_inset() {
    let default = stat_group_class(StatGroupOrientation::Horizontal, "");
    assert!(default.contains("focus-visible:outline-2"));
    assert!(default.contains("var(--dxui-focus,var(--card-foreground))"));
    let custom =
      stat_group_class(StatGroupOrientation::Horizontal, "focus-visible:outline-foreground");
    assert!(custom.contains("focus-visible:outline-foreground"));
    assert!(!custom.contains("--dxui-focus"));
    assert!(custom.contains("focus-visible:outline-2"));
    assert!(custom.contains("focus-visible:-outline-offset-4"));
    assert!(!stat_group_class(StatGroupOrientation::Vertical, "").contains("focus-visible:"));
  }

  #[test]
  fn narrow_defaults_allow_custom_tracks_and_spacing() {
    let group = stat_group_class(StatGroupOrientation::Horizontal, "auto-cols-max max-w-lg");
    assert!(group.contains("auto-cols-max"));
    assert_eq!(group.matches("auto-cols-").count(), 1);
    assert!(!group.contains("max-w-full"));
    let stat = stat_class("px-2 grid-cols-1");
    assert!(stat.contains("px-2 grid-cols-1"));
    assert_eq!(stat.matches("px-").count(), 1);
    assert_eq!(stat.matches("grid-cols-").count(), 1);
  }

  #[test]
  fn stat_group_class_reflects_orientation() {
    assert!(
      stat_group_class(StatGroupOrientation::Horizontal, "").contains("grid-flow-col divide-x")
    );
    assert!(
      stat_group_class(StatGroupOrientation::Vertical, "w-full").contains("grid-flow-row divide-y")
    );
    assert!(stat_group_class(StatGroupOrientation::Vertical, "w-full").ends_with("w-full"));
  }
}
