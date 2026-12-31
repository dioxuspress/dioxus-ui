//! Timeline: events in order along a connector line, each with an optional time
//! and a marker.
use super::utils::{classes, merge_classes};
use dioxus::prelude::*;

/// The direction a `Timeline` runs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TimelineOrientation {
  /// Runs top to bottom, the time beside each marker.
  #[default]
  Vertical,
  /// Runs along the row, the time above each marker.
  Horizontal,
}

impl TimelineOrientation {
  /// The list's `data-orientation` value: `vertical` or `horizontal`.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Vertical => "vertical",
      Self::Horizontal => "horizontal",
    }
  }
}

// Size against the list, including in narrow sidebars. Keep an intrinsic
// width for shrink-to-fit parents when inline size containment is active.
const TIMELINE_BASE_CLASS: &str = "group/timeline grid min-w-0 max-w-full auto-cols-fr wrap-anywhere [container:timeline/inline-size] [contain-intrinsic-inline-size:28rem]";
// A shared marker track keeps dots and icons on the same axis. Horizontal
// items share three rows so even a multi-line date keeps its marker aligned.
const TIMELINE_ITEM_BASE_CLASS: &str = "group/item grid grid-cols-[8rem_1rem_minmax(0,1fr)] gap-x-3 @max-[24em]/timeline:grid-cols-[1rem_minmax(0,1fr)] @max-[24em]/timeline:gap-x-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:row-span-3 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:row-start-1 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:grid-cols-1 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:grid-rows-subgrid";
const TIMELINE_TIME_BASE_CLASS: &str = "col-start-1 row-start-1 pt-0.5 text-end text-sm text-muted-foreground @max-[24em]/timeline:col-start-2 @max-[24em]/timeline:text-start @max-[24em]/timeline:pt-0 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:self-end @[24em]/timeline:group-data-[orientation=horizontal]/timeline:pt-0 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:pb-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:text-center";
// The line above the dot is hidden on the first item and the line below it
// on the last, so the connector runs only between markers.
const TIMELINE_MARKER_BASE_CLASS: &str = "col-start-2 row-start-1 flex flex-col items-center self-stretch before:h-1.5 before:w-px before:bg-border after:w-px after:flex-1 after:bg-border group-first/item:before:invisible group-last/item:after:invisible @max-[24em]/timeline:col-start-1 @max-[24em]/timeline:row-span-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:col-start-1 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:row-start-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:flex-row @[24em]/timeline:group-data-[orientation=horizontal]/timeline:before:h-px @[24em]/timeline:group-data-[orientation=horizontal]/timeline:before:w-auto @[24em]/timeline:group-data-[orientation=horizontal]/timeline:before:flex-1 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:after:h-px @[24em]/timeline:group-data-[orientation=horizontal]/timeline:after:w-auto";
// An empty slot draws the default dot; an icon child replaces it.
const TIMELINE_MARKER_SLOT_CLASS: &str =
  "flex shrink-0 items-center justify-center empty:size-3 empty:rounded-full empty:bg-primary";
const TIMELINE_CONTENT_BASE_CLASS: &str = "col-start-3 row-start-1 pb-8 group-last/item:pb-0 @max-[24em]/timeline:col-start-2 @max-[24em]/timeline:row-start-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:col-start-1 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:row-start-3 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:px-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:pt-2 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:pb-0 @[24em]/timeline:group-data-[orientation=horizontal]/timeline:text-center";

/// Classes for the list, a row when horizontal, with `class` merged over them.
pub fn timeline_class(class: &str) -> String {
  merge_classes(classes([Some(TIMELINE_BASE_CLASS)]), class)
}

/// Classes for an item's grid of time, marker, and content, by orientation, with
/// `class` merged over them.
pub fn timeline_item_class(class: &str) -> String {
  merge_classes(classes([Some(TIMELINE_ITEM_BASE_CLASS)]), class)
}

/// Classes for the muted time, beside the marker or above it by orientation, with
/// `class` merged over them.
pub fn timeline_time_class(class: &str) -> String {
  merge_classes(classes([Some(TIMELINE_TIME_BASE_CLASS)]), class)
}

/// Classes for the marker and its connector lines, which skip the outer ends of the
/// first and last items, with `class` merged over them.
pub fn timeline_marker_class(class: &str) -> String {
  merge_classes(classes([Some(TIMELINE_MARKER_BASE_CLASS)]), class)
}

/// Classes for the content, beside the marker or below it by orientation, with `class`
/// merged over them.
pub fn timeline_content_class(class: &str) -> String {
  merge_classes(classes([Some(TIMELINE_CONTENT_BASE_CLASS)]), class)
}

/// An ordered list of events. Below 24 em both orientations stack the time
/// above the description. Wider lists show the time beside the marker by
/// default or above the marker with `TimelineOrientation::Horizontal`.
#[component]
pub fn Timeline(
  #[props(default)] orientation: TimelineOrientation,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = timeline_class(&class);

  rsx! {
    ol { class, "data-orientation": orientation.as_str(), ..attributes, {children} }
  }
}

#[component]
pub fn TimelineItem(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = timeline_item_class(&class);

  rsx! {
    li { class, ..attributes, {children} }
  }
}

/// The event's time, a `time` element; pass `datetime` with a machine-readable
/// value.
#[component]
pub fn TimelineTime(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = time)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = timeline_time_class(&class);

  rsx! {
    time { class, ..attributes, {children} }
  }
}

/// The dot on the connector, hidden from assistive technology. Without
/// children it draws a primary dot; an icon child replaces the dot.
#[component]
pub fn TimelineMarker(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = timeline_marker_class(&class);

  rsx! {
    div { class, "aria-hidden": "true", ..attributes,
      span { class: TIMELINE_MARKER_SLOT_CLASS, {children} }
    }
  }
}

#[component]
pub fn TimelineContent(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = timeline_content_class(&class);

  rsx! {
    div { class, ..attributes, {children} }
  }
}
