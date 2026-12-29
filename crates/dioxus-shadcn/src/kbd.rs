//! Kbd: an inline hint that shows a keyboard key or shortcut.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// How large a key hint renders: its height, padding, and text size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum KbdSize {
  /// Small, for dense menus and tooltips.
  Sm,
  /// Medium, for body text.
  #[default]
  Md,
  /// Large, for headings and prominent hints.
  Lg,
}

impl KbdSize {
  /// The height, padding, and text size for this size.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "min-h-5 px-1 text-[0.6875rem]",
      Self::Md => "min-h-6 px-1.5 text-xs",
      Self::Lg => "min-h-7 px-2 text-sm",
    }
  }
}

const KBD_BASE_CLASS: &str = "inline-flex max-w-full items-center justify-center rounded border border-border bg-muted text-center font-mono font-medium wrap-anywhere text-muted-foreground shadow-sm";

/// Classes for the key: base classes, the size's, then `class` merged over them.
pub fn kbd_class(size: KbdSize, class: &str) -> String {
  merge_classes(classes([Some(KBD_BASE_CLASS), Some(size.class())]), class)
}

#[component]
pub fn Kbd(
  #[props(default)] size: KbdSize,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = kbd_class(size, &class);

  rsx! {
    kbd {
      class,
      {children}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn long_keys_fit_at_each_size_and_allow_custom_wrapping() {
    for size in [KbdSize::Sm, KbdSize::Md, KbdSize::Lg] {
      let key = kbd_class(size, "");
      assert!(key.contains("max-w-full") && key.contains("wrap-anywhere"), "{key}");
      assert!(!size.class().contains("px]"));
      let custom = kbd_class(size, "max-w-none wrap-normal");
      assert!(!custom.contains("max-w-full") && !custom.contains("wrap-anywhere"));
    }
  }

  #[test]
  fn kbd_class_reflects_size() {
    let actual = kbd_class(KbdSize::Lg, "ml-1");

    assert!(actual.contains(KBD_BASE_CLASS));
    assert!(actual.contains("min-h-7 px-2 text-sm"));
    assert!(actual.ends_with("ml-1"));
  }
}
