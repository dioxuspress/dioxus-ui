//! Accessible composite toolbar: groups action and toggle buttons behind a
//! single roving Tab stop with arrow-key navigation, RTL mirroring, and
//! semantic separators.
use super::density::{density_control_class, density_hit_area_class, use_density};
use super::roving_group::use_roving_group;
use super::utils::{classes, merge_classes};
use dioxus::prelude::*;

/// Axis used for arrow-key navigation in composite widgets.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NavigationOrientation {
  Horizontal,
  Vertical,
  #[default]
  Both,
}

const TOOLBAR_BASE_CLASS: &str = "inline-flex gap-1 rounded-md border border-border bg-card p-1 text-card-foreground shadow-sm";
const TOOLBAR_GROUP_BASE_CLASS: &str = "inline-flex gap-1";
const TOOLBAR_BUTTON_BASE_CLASS: &str = "inline-flex min-h-7 min-w-7 items-center justify-center gap-1.5 rounded-sm px-2 text-xs font-medium transition-colors focus-visible:outline-hidden forced-colors:focus-visible:outline-offset-0 focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50";
const TOOLBAR_SEPARATOR_BASE_CLASS: &str = "shrink-0 border-border";

/// Classes for a [`Toolbar`] container: base styling, flex axis for
/// `orientation`, then `class` merged over them.
pub fn toolbar_class(orientation: NavigationOrientation, class: &str) -> String {
  let orientation_class = match orientation {
    NavigationOrientation::Vertical => "flex-col items-stretch",
    NavigationOrientation::Horizontal | NavigationOrientation::Both => {
      "flex-row flex-wrap items-center"
    }
  };

  merge_classes(classes([Some(TOOLBAR_BASE_CLASS), Some(orientation_class)]), class)
}

/// Classes for a [`ToolbarGroup`] container: base layout, flex axis for
/// `orientation`, then `class` merged over them.
pub fn toolbar_group_class(orientation: NavigationOrientation, class: &str) -> String {
  let orientation_class = match orientation {
    NavigationOrientation::Vertical => "flex-col items-stretch",
    NavigationOrientation::Horizontal | NavigationOrientation::Both => "flex-row items-center",
  };

  merge_classes(classes([Some(TOOLBAR_GROUP_BASE_CLASS), Some(orientation_class)]), class)
}

/// Classes for a [`ToolbarButton`] or [`ToolbarToggle`]: base button styles,
/// pressed highlight when `pressed` is true, then `class` merged over them.
pub fn toolbar_button_class(pressed: bool, class: &str) -> String {
  let state_class = if pressed {
    "bg-accent text-accent-foreground forced-colors:relative forced-colors:before:absolute forced-colors:before:inset-x-1/4 forced-colors:before:bottom-0.5 forced-colors:before:border-b-2"
  } else {
    "bg-transparent text-foreground hover:bg-accent hover:text-accent-foreground"
  };

  merge_classes(classes([Some(TOOLBAR_BUTTON_BASE_CLASS), Some(state_class)]), class)
}

/// Classes for a [`ToolbarSeparator`]: perpendicular divider dimensions and
/// border stroke, then `class` merged over them.
pub fn toolbar_separator_class(orientation: NavigationOrientation, class: &str) -> String {
  let axis_class = match orientation {
    NavigationOrientation::Vertical => "my-1 h-px w-full border-t",
    NavigationOrientation::Horizontal | NavigationOrientation::Both => "mx-0.5 h-4 w-px border-l",
  };

  merge_classes(classes([Some(TOOLBAR_SEPARATOR_BASE_CLASS), Some(axis_class)]), class)
}

fn toolbar_orientation_attribute(orientation: NavigationOrientation) -> &'static str {
  match orientation {
    NavigationOrientation::Vertical => "vertical",
    NavigationOrientation::Horizontal | NavigationOrientation::Both => "horizontal",
  }
}

fn toolbar_separator_orientation_attribute(orientation: NavigationOrientation) -> &'static str {
  match orientation {
    NavigationOrientation::Vertical => "horizontal",
    NavigationOrientation::Horizontal | NavigationOrientation::Both => "vertical",
  }
}

#[derive(Clone, Copy)]
struct ToolbarContext {
  orientation: NavigationOrientation,
}

/// A composite `role="toolbar"` container exposing a single Tab stop across all
/// [`ToolbarButton`] and [`ToolbarToggle`] descendants. Arrow keys along
/// `orientation` (default `Horizontal`, mirrored in RTL), `Home`, and `End`
/// move focus between enabled controls without pressing them. Pass `aria-label`
/// or `aria-labelledby` via `..attributes` to name the toolbar.
#[component]
pub fn Toolbar(
  #[props(default = NavigationOrientation::Horizontal)] orientation: NavigationOrientation,
  #[props(default = true)] looping: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = toolbar_class(orientation, &class);
  use_context_provider(|| ToolbarContext { orientation });
  let scope_id = use_roving_group(None);
  let roving_orientation = match orientation {
    NavigationOrientation::Horizontal => "horizontal",
    NavigationOrientation::Vertical => "vertical",
    NavigationOrientation::Both => "both",
  };
  let aria_orientation = toolbar_orientation_attribute(orientation);

  rsx! {
    div {
      role: "toolbar",
      class,
      "aria-orientation": aria_orientation,
      "data-orientation": aria_orientation,
      "data-looping": looping.to_string(),
      "data-dxui-roving-group": scope_id,
      "data-dxui-roving-orientation": roving_orientation,
      "data-dxui-roving-loop": looping.to_string(),
      ..attributes,
      {children}
    }
  }
}

/// Groups related toolbar buttons semantically (`role="group"`). Pass an
/// `aria-label` via `..attributes` to describe the subgroup.
#[component]
pub fn ToolbarGroup(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let orientation = try_use_context::<ToolbarContext>()
    .map(|context| context.orientation)
    .unwrap_or(NavigationOrientation::Horizontal);
  let class = toolbar_group_class(orientation, &class);

  rsx! {
    div {
      role: "group",
      class,
      "data-orientation": toolbar_orientation_attribute(orientation),
      ..attributes,
      {children}
    }
  }
}

// The rounded corners of short labels cut into the 44 px Touch target.
fn use_toolbar_button_class(pressed: bool, class: &str) -> String {
  let density = use_density();
  let target = classes([Some(density_control_class(density)), Some(density_hit_area_class(density))]);
  toolbar_button_class(pressed, &merge_classes(target, class))
}

/// A one-shot action button inside a [`Toolbar`]. Action buttons do not carry
/// `aria-pressed`; use [`ToolbarToggle`] for persistent on/off controls.
#[component]
pub fn ToolbarButton(
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = use_toolbar_button_class(false, &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "data-dxui-roving-item": "",
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
      {children}
    }
  }
}

/// A stateful toggle button inside a [`Toolbar`] exposing `aria-pressed` and
/// `data-state="on|off"`.
#[component]
pub fn ToolbarToggle(
  #[props(default)] pressed: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = use_toolbar_button_class(pressed, &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "aria-pressed": pressed.to_string(),
      "data-state": if pressed { "on" } else { "off" },
      "data-dxui-roving-item": "",
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
      {children}
    }
  }
}

/// Visual and semantic separator dividing groups inside a [`Toolbar`].
/// Automatically takes the axis perpendicular to its parent [`Toolbar`].
#[component]
pub fn ToolbarSeparator(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
  let orientation = try_use_context::<ToolbarContext>()
    .map(|context| context.orientation)
    .unwrap_or(NavigationOrientation::Horizontal);
  let class = toolbar_separator_class(orientation, &class);

  rsx! {
    span {
      role: "separator",
      class,
      "aria-orientation": toolbar_separator_orientation_attribute(orientation),
      ..attributes,
    }
  }
}
