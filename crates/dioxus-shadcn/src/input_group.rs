//! Input group: lays out addons, a control, and actions around a native input inside
//! one bordered field.

use crate::density::{density_control_class, use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Which side of the control an `InputGroupAddon` sits on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputGroupAddonPosition {
  /// Before the control, with a border on its end side.
  #[default]
  Start,
  /// After the control, with a border on its start side.
  End,
}

const INPUT_GROUP_BASE_CLASS: &str = "flex min-h-10 w-full items-center overflow-hidden rounded-md border bg-background text-sm transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-within:outline-hidden focus-within:ring-2 data-[disabled=true]:opacity-50";
const INPUT_GROUP_NORMAL_CLASS: &str =
  "border-input focus-within:ring-[color:var(--dxui-focus,var(--foreground))]";
const INPUT_GROUP_INVALID_CLASS: &str = "border-destructive focus-within:ring-destructive";
const INPUT_GROUP_DISABLED_CLASS: &str = "cursor-not-allowed";
const INPUT_GROUP_ADDON_BASE_CLASS: &str =
  "flex shrink-0 self-stretch items-center gap-2 bg-muted px-3 text-sm text-muted-foreground";
const INPUT_GROUP_ADDON_START_CLASS: &str = "border-e border-input";
const INPUT_GROUP_ADDON_END_CLASS: &str = "border-s border-input";
const INPUT_GROUP_CONTROL_BASE_CLASS: &str = "flex min-w-0 flex-1 items-center [&>input]:border-0 [&>input]:bg-transparent [&>input]:shadow-none [&>input]:focus-visible:ring-0";
const INPUT_GROUP_ACTION_BASE_CLASS: &str = "inline-flex shrink-0 self-stretch items-center justify-center px-3 text-sm font-medium text-muted-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent focus-visible:transition-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] disabled:pointer-events-none disabled:opacity-50";

impl InputGroupAddonPosition {
  /// The border that separates the addon from the control on this side.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Start => INPUT_GROUP_ADDON_START_CLASS,
      Self::End => INPUT_GROUP_ADDON_END_CLASS,
    }
  }

  /// The `data-position` value: `start` or `end`.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Start => "start",
      Self::End => "end",
    }
  }
}

/// Classes for the group: base classes, the invalid or normal border and focus ring,
/// the disabled cursor, then `class` merged over them.
pub fn input_group_class(invalid: bool, disabled: bool, class: &str) -> String {
  merge_classes(
    classes([
      Some(INPUT_GROUP_BASE_CLASS),
      Some(if invalid { INPUT_GROUP_INVALID_CLASS } else { INPUT_GROUP_NORMAL_CLASS }),
      disabled.then_some(INPUT_GROUP_DISABLED_CLASS),
    ]),
    class,
  )
}

/// Classes for an addon: muted base classes, the position's border, then `class`
/// merged over them.
pub fn input_group_addon_class(position: InputGroupAddonPosition, class: &str) -> String {
  merge_classes(classes([Some(INPUT_GROUP_ADDON_BASE_CLASS), Some(position.class())]), class)
}

/// Classes for the control slot: it fills the space and strips the input's own
/// border, background, and ring, then `class` merged over them.
pub fn input_group_control_class(class: &str) -> String {
  merge_classes(classes([Some(INPUT_GROUP_CONTROL_BASE_CLASS)]), class)
}

/// Classes for an action button inside the group, then `class` merged over them.
pub fn input_group_action_class(class: &str) -> String {
  merge_classes(classes([Some(INPUT_GROUP_ACTION_BASE_CLASS)]), class)
}

#[component]
pub fn InputGroup(
  #[props(default)] invalid: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  // Larger corners clip a 44 px action at the edge of the group.
  let touch =
    if use_density() == UiDensity::Touch { "rounded-[min(var(--radius-md),4px)]" } else { "" };
  let class = input_group_class(invalid, disabled, &with_density(touch, &class));

  rsx! {
    div {
      class,
      "data-disabled": disabled.to_string(),
      "data-invalid": invalid.to_string(),
      {children}
    }
  }
}

#[component]
pub fn InputGroupAddon(
  #[props(default)] position: InputGroupAddonPosition,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = input_group_addon_class(position, &class);

  rsx! {
    div {
      class,
      "data-position": position.attribute(),
      {children}
    }
  }
}

#[component]
pub fn InputGroupControl(#[props(default)] class: String, children: Element) -> Element {
  let class = input_group_control_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn InputGroupAction(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = input_group_action_class(&with_density(density_control_class(use_density()), &class));

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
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

#[cfg(test)]
mod tests {
  use super::*;

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  #[test]
  fn ssr_action_renders_passed_attributes() {
    fn app() -> Element {
      rsx! { InputGroupAction { "aria-label": "Clear search", "x" } }
    }
    let html = render(app);

    assert!(html.contains(r#"type="button""#));
    assert!(html.contains(r#"aria-label="Clear search""#));
  }

  #[test]
  fn input_group_class_reflects_invalid_and_disabled_state() {
    let actual = input_group_class(true, true, "max-w-sm");

    assert!(actual.contains(INPUT_GROUP_BASE_CLASS));
    assert!(actual.contains(INPUT_GROUP_INVALID_CLASS));
    assert!(actual.contains(INPUT_GROUP_DISABLED_CLASS));
    assert!(actual.ends_with("max-w-sm"));
  }

  #[test]
  fn input_group_keeps_focus_in_forced_colors() {
    for invalid in [false, true] {
      let actual = input_group_class(invalid, false, "");
      assert!(actual.contains("focus-within:outline-hidden"));
      assert!(actual.contains("focus-within:ring-2"));
      assert!(actual.contains(if invalid {
        "focus-within:ring-destructive"
      } else {
        "focus-within:ring-[color:var(--dxui-focus,var(--foreground))]"
      }));
    }
  }

  #[test]
  fn touch_limits_the_group_radius_unless_overridden() {
    fn app() -> Element {
      rsx! {
        InputGroup { "Default" }
        crate::density::DensityProvider { density: dioxus_shadcn_core::UiDensity::Touch,
          InputGroup { "Touch" }
          InputGroup { class: "rounded-none", "Square" }
        }
      }
    }
    let html = render(app);
    assert_eq!(html.matches("rounded-md").count(), 1);
    assert_eq!(html.matches("rounded-[min(var(--radius-md),4px)]").count(), 1);
    assert_eq!(html.matches("rounded-none").count(), 1);
  }

  #[test]
  fn input_group_respects_motion_preferences() {
    for class in [input_group_class(false, false, ""), input_group_action_class("")] {
      assert!(class.contains("motion-reduce:transition-none"));
      assert!(class.contains("in-[[data-dxui-motion=off]]:transition-none"));
    }
  }

  #[test]
  fn input_group_addon_class_reflects_position() {
    assert_eq!(InputGroupAddonPosition::Start.class(), "border-e border-input");
    let actual = input_group_addon_class(InputGroupAddonPosition::End, "text-xs");

    assert_eq!(
      actual,
      "flex shrink-0 self-stretch items-center gap-2 bg-muted px-3 text-muted-foreground border-s border-input text-xs"
    );
    assert!(actual.contains(INPUT_GROUP_ADDON_END_CLASS));
    assert!(actual.ends_with("text-xs"));
  }

  #[test]
  fn input_group_action_keeps_focus_inside_the_button() {
    let actual = input_group_action_class("");
    assert!(actual.contains("self-stretch"));
    assert!(actual.contains("focus-visible:outline-2"));
    assert!(actual.contains("focus-visible:-outline-offset-2"));
    assert!(actual.contains("focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]"));

    let custom =
      input_group_action_class("h-8 self-center text-primary focus-visible:outline-transparent");
    assert!(!custom.contains("self-stretch"));
    assert!(!custom.contains("text-muted-foreground"));
    assert!(!custom.contains("var(--dxui-focus"));
    assert!(custom.contains("focus-visible:outline-2"));
    assert!(custom.ends_with("h-8 self-center text-primary focus-visible:outline-transparent"));
  }
}
