//! Stat: key numbers, such as revenue or sign-ups, each with a title, an optional
//! description, and an optional figure.
use super::default_attribute::default_attribute;
use super::utils::{classes, merge_classes};
use dioxus::prelude::*;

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
