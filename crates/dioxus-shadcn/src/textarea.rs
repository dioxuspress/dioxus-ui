//! Textarea: a styled multi-line text field.

use crate::density::{use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Minimum height and text scale of a [`Textarea`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextareaSize {
  /// Compact 64-pixel minimum height.
  Sm,
  /// Standard 96-pixel minimum height (default).
  #[default]
  Md,
  /// Spacious 128-pixel minimum height.
  Lg,
}

impl TextareaSize {
  /// The size's minimum height, padding, and text classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "min-h-16 px-2.5 py-1.5 text-xs",
      Self::Md => "min-h-24 px-3 py-2 text-sm",
      Self::Lg => "min-h-32 px-4 py-3 text-base",
    }
  }
}

/// Surface and border style of a [`Textarea`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextareaVariant {
  /// Standard bordered background field (default).
  #[default]
  Default,
  /// Borderless field that reveals its border and surface on focus.
  Ghost,
  /// Subtle muted fill that brightens to background on focus.
  Soft,
}

const TEXTAREA_CORE_CLASS: &str = "flex w-full rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50";

const fn textarea_surface_class(variant: TextareaVariant, invalid: bool) -> &'static str {
  if invalid {
    match variant {
      TextareaVariant::Default => "bg-background border-destructive focus-visible:ring-destructive",
      TextareaVariant::Ghost => {
        "bg-transparent hover:bg-muted/40 focus-visible:bg-background border-destructive focus-visible:ring-destructive"
      }
      TextareaVariant::Soft => {
        "bg-muted/60 focus-visible:bg-background border-destructive focus-visible:ring-destructive"
      }
    }
  } else {
    match variant {
      TextareaVariant::Default => {
        "bg-background border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"
      }
      TextareaVariant::Ghost => {
        "bg-transparent hover:bg-muted/40 focus-visible:bg-background border-transparent focus-visible:border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"
      }
      TextareaVariant::Soft => {
        "bg-muted/60 focus-visible:bg-background border-transparent focus-visible:border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"
      }
    }
  }
}

/// Classes for the textarea: base classes, the destructive border and ring when
/// `invalid` or the plain ones otherwise, then `class` merged over them.
pub fn textarea_class(invalid: bool, class: &str) -> String {
  textarea_styled_class(TextareaSize::Md, TextareaVariant::Default, invalid, class)
}

/// Classes for a [`Textarea`] with explicit `size`, `variant`, and `invalid` state.
pub fn textarea_styled_class(
  size: TextareaSize,
  variant: TextareaVariant,
  invalid: bool,
  class: &str,
) -> String {
  merge_classes(
    classes([
      Some(TEXTAREA_CORE_CLASS),
      Some(size.class()),
      Some(textarea_surface_class(variant, invalid)),
    ]),
    class,
  )
}

/// A controlled textarea. Each `input` event calls `on_value_change` with the new
/// text; the app passes it back as `value`. Optional keyboard, focus, and IME
/// composition callbacks (`onkeydown`, `onkeyup`, `onfocus`, `onblur`,
/// `oncompositionstart`, `oncompositionend`) forward directly to the underlying
/// `<textarea>`, and `data-composing="true"` is set while an IME composition is
/// active. Other attributes, such as `id`, `name`, and `aria-describedby`, are
/// passed to the textarea.
#[component]
pub fn Textarea(
  #[props(default)] value: String,
  #[props(default)] placeholder: String,
  #[props(default)] size: TextareaSize,
  #[props(default)] variant: TextareaVariant,
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(default)] invalid: bool,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
  #[props(default)] onkeyup: Option<EventHandler<KeyboardEvent>>,
  #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
  #[props(default)] onblur: Option<EventHandler<FocusEvent>>,
  #[props(default)] oncompositionstart: Option<EventHandler<CompositionEvent>>,
  #[props(default)] oncompositionend: Option<EventHandler<CompositionEvent>>,
  #[props(extends = GlobalAttributes, extends = textarea)] attributes: Vec<Attribute>,
) -> Element {
  let mut composing = use_signal(|| false);
  // All sizes already exceed the Touch floor. A second min-height would replace theirs.
  let merged_user =
    if use_density() == UiDensity::Touch { with_density("min-w-11", &class) } else { class };
  let class = textarea_styled_class(size, variant, invalid, &merged_user);

  rsx! {
    textarea {
      class,
      value,
      placeholder,
      disabled,
      "aria-invalid": invalid.to_string(),
      "data-composing": composing().then_some("true"),
      oninput: move |event: FormEvent| {
        if let Some(handler) = on_value_change {
          handler.call(event.value());
        }
      },
      onkeydown: move |event: KeyboardEvent| {
        if let Some(handler) = onkeydown {
          handler.call(event);
        }
      },
      onkeyup: move |event: KeyboardEvent| {
        if let Some(handler) = onkeyup {
          handler.call(event);
        }
      },
      onfocus: move |event: FocusEvent| {
        if let Some(handler) = onfocus {
          handler.call(event);
        }
      },
      onblur: move |event: FocusEvent| {
        if let Some(handler) = onblur {
          handler.call(event);
        }
      },
      oncompositionstart: move |event: CompositionEvent| {
        composing.set(true);
        if let Some(handler) = oncompositionstart {
          handler.call(event);
        }
      },
      oncompositionend: move |event: CompositionEvent| {
        composing.set(false);
        if let Some(handler) = oncompositionend {
          handler.call(event);
        }
      },
      ..attributes,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn touch_preserves_multiline_sizes_and_user_overrides() {
    use crate::DensityProvider;

    fn app() -> Element {
      rsx! {
        DensityProvider { density: UiDensity::Touch,
          Textarea { size: TextareaSize::Sm }
          Textarea {}
          Textarea { size: TextareaSize::Lg }
          Textarea { class: "min-h-11" }
        }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(html.matches("min-w-11").count(), 4, "{html}");
    for class in ["min-h-16", "min-h-24", "min-h-32", "min-h-11"] {
      assert_eq!(html.matches(class).count(), 1, "{html}");
    }
  }

  #[test]
  fn textarea_focus_respects_state_and_color_overrides() {
    for variant in [TextareaVariant::Default, TextareaVariant::Soft, TextareaVariant::Ghost] {
      let field = |invalid, class| textarea_styled_class(TextareaSize::Md, variant, invalid, class);
      let normal = field(false, "");
      assert!(normal.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
      let invalid = field(true, "");
      assert!(invalid.contains("focus-visible:ring-destructive"));
      assert!(!invalid.contains("--dxui-focus"));
      let custom = field(false, "focus-visible:ring-primary");
      assert!(custom.contains("focus-visible:ring-primary"));
      assert!(custom.contains("focus-visible:ring-2"));
      assert!(!custom.contains("--dxui-focus"));
    }
  }

  #[test]
  fn textarea_class_adds_invalid_state() {
    let actual = textarea_class(true, "resize-none");

    assert!(actual.contains("focus-visible:outline-hidden"));
    assert_eq!(
      actual,
      textarea_styled_class(TextareaSize::Md, TextareaVariant::Default, true, "resize-none")
    );
    assert!(actual.contains("min-h-24 px-3 py-2 text-sm"));
    assert!(actual.contains("border-destructive focus-visible:ring-destructive"));
    assert!(actual.ends_with("resize-none"));
  }

  #[test]
  fn textarea_styled_class_supports_sizes_and_variants() {
    let sm_soft = textarea_styled_class(TextareaSize::Sm, TextareaVariant::Soft, false, "");
    let lg_ghost = textarea_styled_class(TextareaSize::Lg, TextareaVariant::Ghost, true, "w-72");

    assert!(sm_soft.contains("min-h-16 px-2.5 py-1.5 text-xs"));
    assert!(sm_soft.contains("bg-muted/60"));
    assert!(lg_ghost.contains("min-h-32 px-4 py-3 text-base"));
    assert!(lg_ghost.contains("bg-transparent"));
    assert!(lg_ghost.contains("border-destructive"));
    assert!(lg_ghost.ends_with("w-72"));
  }
}
