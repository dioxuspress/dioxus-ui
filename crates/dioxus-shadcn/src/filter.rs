//! Filter: a radio-style filter bar with an automatic reset button when a filter is active.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

use crate::roving_group::use_roving_group;

/// A single selectable filter option.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilterOption {
  /// Value emitted when this option is selected.
  pub value: String,
  /// Visible label rendered inside the filter pill.
  pub label: String,
}

impl FilterOption {
  /// Creates a new `FilterOption`.
  pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
    Self { value: value.into(), label: label.into() }
  }
}

const FILTER_BASE_CLASS: &str = "inline-flex max-w-full flex-wrap items-center gap-1.5";
const FILTER_BUTTON_CLASS: &str = "inline-flex min-h-8 max-w-full cursor-pointer items-center justify-center rounded-md border wrap-anywhere text-sm font-medium transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const FILTER_ITEM_UNSELECTED_CLASS: &str =
  "border-border bg-background text-foreground hover:bg-accent hover:text-accent-foreground";
const FILTER_ITEM_SELECTED_CLASS: &str =
  "border-primary bg-primary text-primary-foreground shadow-xs forced-colors:underline";
const FILTER_RESET_BASE_CLASS: &str = "min-w-8 border-border bg-background text-muted-foreground hover:bg-accent hover:text-accent-foreground";

/// Classes for the `Filter` container.
pub fn filter_class(class: &str) -> String {
  merge_classes(classes([Some(FILTER_BASE_CLASS)]), class)
}

/// Classes for a `Filter` option pill based on its selection state.
pub fn filter_item_class(selected: bool, class: &str) -> String {
  let state_class =
    if selected { FILTER_ITEM_SELECTED_CLASS } else { FILTER_ITEM_UNSELECTED_CLASS };
  merge_classes(classes([Some(FILTER_BUTTON_CLASS), Some("px-3"), Some(state_class)]), class)
}

/// Classes for the `Filter` reset button.
pub fn filter_reset_class(class: &str) -> String {
  merge_classes(classes([Some(FILTER_BUTTON_CLASS), Some(FILTER_RESET_BASE_CLASS)]), class)
}

/// A filter pill bar with a reset button shown whenever a non-empty option is active.
/// Tab reaches the checked option or the first option. Arrows wrap and select.
/// Clearing emits an empty string. Use distinct values and provide a group label.
#[component]
pub fn Filter(
  #[props(default)] options: Vec<FilterOption>,
  #[props(default)] value: Option<String>,
  #[props(default)] default_value: String,
  #[props(default)] on_change: Option<EventHandler<String>>,
  #[props(default = "×".to_string())] reset_label: String,
  #[props(default = "Clear filter".to_string())] reset_aria_label: String,
  #[props(default)] label: Option<String>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
  let mut internal = use_signal(|| default_value);
  let active_value = value.unwrap_or_else(|| internal.read().clone());
  let has_selection = !active_value.is_empty();
  let group_class = filter_class(&class);
  let tab_stop = options.iter().position(|option| option.value == active_value).unwrap_or(0);
  let change = use_callback(move |next: String| {
    internal.set(next.clone());
    if let Some(handler) = on_change {
      handler.call(next);
    }
  });
  let scope_id = use_roving_group(Some(change));

  rsx! {
    div {
      class: group_class,
      role: "radiogroup",
      "aria-label": label,
      "data-dxui-roving-group": scope_id,
      "data-dxui-roving-activation": "focus",
      ..attributes,
      if has_selection {
        button {
          r#type: "button",
          class: filter_reset_class(""),
          "aria-label": "{reset_aria_label}",
          "data-dxui-roving-reset": "",
          onclick: move |_| change.call(String::new()),
          "{reset_label}"
        }
      }
      for (index, option) in options.into_iter().enumerate() {
        {
          let is_selected = active_value == option.value;
          let item_class = filter_item_class(is_selected, "");
          rsx! {
            button {
              key: "{option.value}",
              r#type: "button",
              role: "radio",
              class: item_class,
              tabindex: if index == tab_stop { "0" } else { "-1" },
              "data-dxui-roving-item": "",
              "data-value": option.value,
              "aria-checked": if is_selected { "true" } else { "false" },
              "data-state": if is_selected { "checked" } else { "unchecked" },
              "{option.label}"
            }
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn filter_item_class_reflects_selection() {
    let selected = filter_item_class(true, "");
    let unselected = filter_item_class(false, "px-4");
    assert!(selected.contains("bg-primary"));
    assert!(unselected.contains("bg-background"));
    assert!(unselected.ends_with("px-4"));
  }

  #[test]
  fn filter_has_one_tab_stop_even_before_mount() {
    for (value, stop) in [("wasm", 1), ("", 0), ("missing", 0)] {
      let html = render_element(rsx! {
        Filter {
          options: vec![FilterOption::new("rust", "Rust"), FilterOption::new("wasm", "WASM")],
          value: Some(value.to_string()),
        }
      });
      let radios: Vec<_> = html.split("<button").filter(|s| s.contains("role=\"radio\"")).collect();
      assert_eq!(radios.len(), 2);
      assert!(radios[stop].contains("tabindex=\"0\""), "{html}");
      assert!(radios[1 - stop].contains("tabindex=\"-1\""), "{html}");
    }
  }

  #[test]
  fn long_filter_labels_can_wrap_and_accept_overrides() {
    for class in [filter_item_class(true, ""), filter_reset_class("")] {
      assert!(class.contains("max-w-full"));
      assert!(class.contains("wrap-anywhere"));
    }
    assert!(!filter_item_class(false, "max-w-48").contains("max-w-full"));
    assert!(!filter_reset_class("min-w-12").contains("min-w-8"));
  }

  #[test]
  fn filter_renders_reset_button_when_value_is_active() {
    let options = vec![FilterOption::new("rust", "Rust"), FilterOption::new("wasm", "WASM")];
    let with_active = render_element(rsx! {
      Filter { options: options.clone(), value: Some("rust".to_string()) }
    });
    assert!(with_active.contains("Clear filter"));
    assert!(with_active.contains("aria-checked=\"true\""));

    let without_active = render_element(rsx! {
      Filter { options }
    });
    assert!(!without_active.contains("Clear filter"));
  }
}
