//! Native Select: a styled wrapper around the platform `select`, `optgroup`,
//! and `option` elements, for simple forms and native form submission.

use crate::density::{use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Height and text scale of a [`NativeSelect`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NativeSelectSize {
  /// Compact 32-pixel select.
  Sm,
  /// Standard 40-pixel select (default).
  #[default]
  Md,
  /// Spacious 48-pixel select.
  Lg,
}

impl NativeSelectSize {
  /// The size's height, padding, and text classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "h-8 px-2.5 py-1 text-xs",
      Self::Md => "h-10 px-3 py-2 text-sm",
      Self::Lg => "h-12 px-4 py-2.5 text-base",
    }
  }
}

// WebKit suppresses box shadows on the native picker, including Tailwind rings.
const NATIVE_SELECT_CORE_CLASS: &str = "w-full rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border bg-background text-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:transition-none focus-visible:outline-2 forced-colors:focus-visible:outline-offset-2 disabled:cursor-not-allowed disabled:opacity-50";
const NATIVE_SELECT_GROUP_BASE_CLASS: &str = "text-sm font-medium text-foreground";
const NATIVE_SELECT_OPTION_BASE_CLASS: &str = "text-sm text-foreground";

/// Classes for the `select`: base classes, a destructive border and outline when
/// `invalid`, then `class` merged over them.
pub fn native_select_class(invalid: bool, class: &str) -> String {
  native_select_sized_class(NativeSelectSize::Md, invalid, class)
}

/// Classes for a [`NativeSelect`] with an explicit [`NativeSelectSize`] and `invalid` state.
pub fn native_select_sized_class(size: NativeSelectSize, invalid: bool, class: &str) -> String {
  let invalid_class = if invalid {
    "border-destructive focus-visible:outline-destructive"
  } else {
    "border-[color:var(--dxui-track,var(--input))] focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]"
  };

  merge_classes(
    classes([Some(NATIVE_SELECT_CORE_CLASS), Some(size.class()), Some(invalid_class)]),
    class,
  )
}

/// Classes for an `optgroup`, with `class` merged over them.
pub fn native_select_group_class(class: &str) -> String {
  merge_classes(classes([Some(NATIVE_SELECT_GROUP_BASE_CLASS)]), class)
}

/// Classes for an `option`, with `class` merged over them.
pub fn native_select_option_class(class: &str) -> String {
  merge_classes(classes([Some(NATIVE_SELECT_OPTION_BASE_CLASS)]), class)
}

/// A change calls `on_value_change` with the chosen option's `value`; the app
/// marks that option `selected`. Other attributes, such as `id`, `name`, and
/// `required`, are passed to the select.
#[component]
pub fn NativeSelect(
  #[props(default)] size: NativeSelectSize,
  #[props(default)] invalid: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(extends = GlobalAttributes, extends = select)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  // WebKit keeps a native select's height over a `min-height`.
  let density_class = match use_density() {
    UiDensity::Touch => "h-11",
    UiDensity::Compact if size == NativeSelectSize::Md => {
      "h-[var(--dxui-compact-height,calc(var(--spacing)*10))] py-[var(--dxui-compact-inset,calc(var(--spacing)*2))]"
    }
    UiDensity::Compact | UiDensity::Comfortable => "",
  };
  let merged_user = with_density(density_class, &class);
  let class = native_select_sized_class(size, invalid, &merged_user);

  rsx! {
    select {
      class,
      disabled,
      "aria-invalid": invalid.to_string(),
      onchange: move |event: FormEvent| {
        if let Some(handler) = on_value_change {
          handler.call(event.value());
        }
      },
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn NativeSelectGroup(
  #[props(default)] label: String,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = native_select_group_class(&class);

  rsx! {
    optgroup {
      class,
      label,
      {children}
    }
  }
}

#[component]
pub fn NativeSelectOption(
  value: String,
  #[props(default)] disabled: bool,
  #[props(default)] selected: bool,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = native_select_option_class(&class);

  rsx! {
    option {
      class,
      value,
      disabled,
      selected,
      {children}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn native_select_class_respects_focus_overrides() {
    let normal = native_select_class(false, "");
    assert!(normal.contains("focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]"));
    assert!(normal.contains("focus-visible:transition-none"));
    let custom = native_select_class(false, "focus-visible:outline-destructive");
    assert!(custom.contains("focus-visible:outline-2"));
    assert!(custom.ends_with("focus-visible:outline-destructive"));
    assert!(!custom.contains("--dxui-focus"));
  }

  #[test]
  fn native_select_class_reflects_invalid_state() {
    let actual = native_select_class(true, "w-48");

    assert!(actual.contains("focus-visible:outline-2"));
    assert!(actual.contains("forced-colors:focus-visible:outline-offset-2"));
    assert_eq!(actual, native_select_sized_class(NativeSelectSize::Md, true, "w-48"));
    assert!(actual.contains("--dxui-radius-control"));
    assert!(!actual.contains("w-full"));
    assert!(actual.contains("border-destructive focus-visible:outline-destructive"));
    assert!(!actual.contains("--dxui-focus"));
    assert!(actual.ends_with("w-48"));
  }

  #[test]
  fn native_select_sized_class_supports_sizes_and_invalid() {
    let sm = native_select_sized_class(NativeSelectSize::Sm, false, "");
    let lg = native_select_sized_class(NativeSelectSize::Lg, true, "w-56");

    assert!(sm.contains("h-8 px-2.5 py-1 text-xs") && !sm.contains("h-10"), "{sm}");
    assert!(sm.contains("--dxui-track") && sm.contains("--dxui-focus"), "{sm}");
    assert!(lg.contains("h-12 px-4 py-2.5 text-base"), "{lg}");
    assert!(lg.contains("border-destructive") && lg.ends_with("w-56"), "{lg}");
  }

  #[test]
  fn ssr_native_select_applies_size_prop() {
    fn app() -> Element {
      rsx! {
        NativeSelect { size: NativeSelectSize::Sm,
          NativeSelectOption { value: "a", "Alpha" }
        }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains("h-8 px-2.5 py-1 text-xs"), "{html}");
    assert!(!html.contains("h-10"), "{html}");
  }

  #[test]
  fn native_select_option_class_extends_user_class() {
    let actual = native_select_option_class("font-medium");

    assert!(actual.contains(NATIVE_SELECT_OPTION_BASE_CLASS));
    assert!(actual.ends_with("font-medium"));
  }
}
