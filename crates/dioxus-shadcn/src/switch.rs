//! Switch: a controlled on/off control with a styled track and thumb.
use crate::density::{density_hit_area_class, use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Track and thumb scale of a [`Switch`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SwitchSize {
  /// Compact 20×36px switch for dense tables and toolbars.
  Sm,
  /// Standard 24×44px switch (default).
  #[default]
  Md,
  /// Prominent 28×52px switch for touch-friendly settings.
  Lg,
}

impl SwitchSize {
  /// The track height and width classes for this size.
  pub const fn track_class(self) -> &'static str {
    match self {
      Self::Sm => "h-5 w-9",
      Self::Md => "h-6 w-11",
      Self::Lg => "h-7 w-13",
    }
  }

  /// The thumb diameter classes for this size.
  pub const fn thumb_class(self) -> &'static str {
    match self {
      Self::Sm => "h-4 w-4",
      Self::Md => "h-5 w-5",
      Self::Lg => "h-6 w-6",
    }
  }

  /// The thumb horizontal translation class when checked.
  pub const fn thumb_checked_translate(self) -> &'static str {
    match self {
      Self::Sm => "translate-x-4 rtl:-translate-x-4",
      Self::Md => "translate-x-5 rtl:-translate-x-5",
      Self::Lg => "translate-x-6 rtl:-translate-x-6",
    }
  }
}

const SWITCH_CORE_CLASS: &str = "inline-flex shrink-0 items-center rounded-full border-[0.125rem] border-transparent transition-[background-color] duration-[var(--dxui-duration,200ms)] ease-[var(--dxui-ease,ease-out)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none disabled:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] focus-visible:ring-offset-[length:var(--dxui-offset,2px)] focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50";
const SWITCH_THUMB_CORE_CLASS: &str = "pointer-events-none block rounded-full forced-colors:[background-color:ButtonText] shadow transition-[translate] duration-[var(--dxui-duration,200ms)] ease-[var(--dxui-ease,ease-out)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none in-[:disabled]:transition-none";

/// Classes for the track: base classes, the primary fill when `checked`, then `class`
/// merged over them.
pub fn switch_class(checked: bool, class: &str) -> String {
  switch_sized_class(checked, SwitchSize::Md, class)
}

/// Classes for the track with an explicit [`SwitchSize`].
pub fn switch_sized_class(checked: bool, size: SwitchSize, class: &str) -> String {
  let checked_class =
    if checked { "bg-primary" } else { "bg-[color:var(--dxui-track,var(--muted-foreground))]" };

  merge_classes(
    classes([Some(SWITCH_CORE_CLASS), Some(size.track_class()), Some(checked_class)]),
    class,
  )
}

/// Classes for the thumb, moved to the end of the track when `checked`.
pub fn switch_thumb_class(checked: bool) -> String {
  switch_thumb_sized_class(checked, SwitchSize::Md)
}

/// Classes for the thumb with an explicit [`SwitchSize`].
pub fn switch_thumb_sized_class(checked: bool, size: SwitchSize) -> String {
  let (fill, travel) = if checked {
    ("bg-[color:var(--dxui-thumb,var(--primary-foreground))]", size.thumb_checked_translate())
  } else {
    ("bg-background", "translate-x-0")
  };

  classes([Some(SWITCH_THUMB_CORE_CLASS), Some(size.thumb_class()), Some(fill), Some(travel)])
}

/// Renders `data-state` for `data-[state=checked]:` style variants.
fn switch_state(checked: bool) -> &'static str {
  if checked { "checked" } else { "unchecked" }
}

/// A controlled switch. A click, Space, Enter, or a click on its `Label` calls
/// `on_checked_change` with the requested state, `!checked`; the app passes it
/// back as `checked`. Other attributes, such as `id` and `aria-label`, are
/// passed to the button.
#[component]
pub fn Switch(
  #[props(default)] checked: bool,
  #[props(default)] size: SwitchSize,
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(default)] on_checked_change: Option<EventHandler<bool>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
) -> Element {
  let merged_user = with_density(density_hit_area_class(use_density()), &class);
  let class = switch_sized_class(checked, size, &merged_user);
  let thumb_class = switch_thumb_sized_class(checked, size);
  let state = switch_state(checked);

  rsx! {
    button {
      r#type: "button",
      role: "switch",
      class,
      disabled,
      "aria-checked": checked.to_string(),
      "data-state": state,
      onclick: move |_| {
        if let Some(handler) = on_checked_change {
          handler.call(!checked);
        }
      },
      ..attributes,
      span {
        class: thumb_class,
        "data-state": state,
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn switch_class_reflects_checked_state() {
    let actual = switch_class(true, "data-demo");

    assert_eq!(actual, switch_sized_class(true, SwitchSize::Md, "data-demo"));
    assert!(actual.contains("bg-primary"));
    assert!(actual.ends_with("data-demo"));
  }

  #[test]
  fn switch_classes_preserve_contrast_and_track_overrides() {
    for size in [SwitchSize::Sm, SwitchSize::Md, SwitchSize::Lg] {
      let track = switch_sized_class(false, size, "");
      assert!(track.contains("focus-visible:outline-hidden"));
      assert!(track.contains("var(--dxui-track,var(--muted-foreground))"));
      let custom = switch_sized_class(false, size, "bg-secondary border-0");
      assert!(!custom.contains("--dxui-track"));
      assert!(!custom.contains("0.125rem"));
      for checked in [false, true] {
        let thumb = switch_thumb_sized_class(checked, size);
        assert!(thumb.contains("forced-colors:[background-color:ButtonText]"));
        if checked {
          assert!(thumb.contains("var(--dxui-thumb,var(--primary-foreground))"));
        }
      }
    }
  }

  #[test]
  fn switch_thumb_class_reflects_checked_state() {
    assert_eq!(switch_thumb_class(true), switch_thumb_sized_class(true, SwitchSize::Md));
    assert!(switch_thumb_class(true).contains("translate-x-5"));
    assert!(switch_thumb_class(false).contains("translate-x-0"));
  }

  #[test]
  fn switch_sized_helpers_apply_track_and_thumb_scales() {
    let sm_track = switch_sized_class(true, SwitchSize::Sm, "");
    let sm_thumb = switch_thumb_sized_class(true, SwitchSize::Sm);
    let lg_track = switch_sized_class(false, SwitchSize::Lg, "");
    let lg_thumb = switch_thumb_sized_class(true, SwitchSize::Lg);

    assert!(sm_track.contains("h-5 w-9"));
    assert!(sm_thumb.contains("h-4 w-4") && sm_thumb.contains("translate-x-4"));
    assert!(lg_track.contains("h-7 w-13"));
    assert!(lg_thumb.contains("h-6 w-6") && lg_thumb.contains("translate-x-6"));
  }

  #[test]
  fn switch_state_names_checked_state() {
    assert_eq!(switch_state(true), "checked");
    assert_eq!(switch_state(false), "unchecked");
  }
}
