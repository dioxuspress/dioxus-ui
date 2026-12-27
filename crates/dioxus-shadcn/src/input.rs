//! Input: a styled single-line text field with an invalid state.
use crate::density::{density_control_class, use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Height and text scale of an [`Input`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputSize {
  /// Compact 32-pixel input.
  Sm,
  /// Standard 40-pixel input (default).
  #[default]
  Md,
  /// Spacious 48-pixel input.
  Lg,
}

impl InputSize {
  /// The size's height, padding, and text classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "h-8 px-2.5 py-1 text-xs",
      Self::Md => "h-10 px-3 py-2 text-sm",
      Self::Lg => "h-12 px-4 py-2.5 text-base",
    }
  }
}

/// Surface and border style of an [`Input`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputVariant {
  /// Standard bordered background field (default).
  #[default]
  Default,
  /// Borderless field that reveals its border and surface on focus.
  Ghost,
  /// Subtle muted fill that brightens to background on focus.
  Soft,
}

const INPUT_BASE_CLASS: &str = "flex h-10 w-full rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border bg-background px-3 py-2 text-sm transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50";
const INPUT_CORE_CLASS: &str = "flex w-full rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50";

const fn input_surface_class(variant: InputVariant, invalid: bool) -> &'static str {
  if invalid {
    match variant {
      InputVariant::Default => "bg-background border-destructive focus-visible:ring-destructive",
      InputVariant::Ghost => {
        "bg-transparent hover:bg-muted/40 focus-visible:bg-background border-destructive focus-visible:ring-destructive"
      }
      InputVariant::Soft => {
        "bg-muted/60 focus-visible:bg-background border-destructive focus-visible:ring-destructive"
      }
    }
  } else {
    match variant {
      InputVariant::Default => {
        "bg-background border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--ring))]"
      }
      InputVariant::Ghost => {
        "bg-transparent hover:bg-muted/40 focus-visible:bg-background border-transparent focus-visible:border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--ring))]"
      }
      InputVariant::Soft => {
        "bg-muted/60 focus-visible:bg-background border-transparent focus-visible:border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--ring))]"
      }
    }
  }
}

/// Classes for the field: base classes, a destructive border and ring when `invalid`,
/// then `class` merged over them.
pub fn input_class(invalid: bool, class: &str) -> String {
  let invalid_class = if invalid {
    "border-destructive focus-visible:ring-destructive"
  } else {
    "border-[color:var(--dxui-track,var(--input))] focus-visible:ring-[color:var(--dxui-focus,var(--ring))]"
  };

  merge_classes(classes([Some(INPUT_BASE_CLASS), Some(invalid_class)]), class)
}

/// Classes for an [`Input`] with explicit `size`, `variant`, and `invalid` state.
pub fn input_styled_class(
  size: InputSize,
  variant: InputVariant,
  invalid: bool,
  class: &str,
) -> String {
  merge_classes(
    classes([
      Some(INPUT_CORE_CLASS),
      Some(size.class()),
      Some(input_surface_class(variant, invalid)),
    ]),
    class,
  )
}

/// A controlled input. Each `input` event calls `on_value_change` with the new
/// text; the app passes it back as `value`. Optional keyboard, focus, and IME
/// composition callbacks (`onkeydown`, `onkeyup`, `onfocus`, `onblur`,
/// `oncompositionstart`, `oncompositionend`) forward directly to the underlying
/// `<input>`, and `data-composing="true"` is set while an IME composition is
/// active. Other attributes, such as `id`, `name`, and `aria-describedby`, are
/// passed to the input.
#[component]
pub fn Input(
  #[props(default)] value: String,
  #[props(default)] placeholder: String,
  #[props(default)] size: InputSize,
  #[props(default)] variant: InputVariant,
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
  #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
  let mut composing = use_signal(|| false);
  let density_class = match (use_density(), size) {
    (UiDensity::Compact, InputSize::Md) => {
      "h-[var(--dxui-compact-height,calc(var(--spacing)*10))] py-[var(--dxui-compact-inset,calc(var(--spacing)*2))]"
    }
    (density, _) => density_control_class(density),
  };
  let merged_user = with_density(density_class, &class);
  let class = if size == InputSize::Md && variant == InputVariant::Default {
    input_class(invalid, &merged_user)
  } else {
    input_styled_class(size, variant, invalid, &merged_user)
  };

  rsx! {
    input {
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
  use crate::density::DensityProvider;

  #[test]
  fn touch_raises_the_input_to_a_touch_target_and_the_app_class_wins() {
    fn app() -> Element {
      rsx! {
        DensityProvider { density: UiDensity::Touch,
          Input { "aria-label": "Name" }
          Input { "aria-label": "Code", class: "min-h-8" }
        }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert_eq!(html.matches("min-h-11").count(), 1, "{html}");
    assert!(html.contains("min-h-8"));
  }

  #[test]
  fn input_class_adds_invalid_state() {
    let actual = input_class(true, "w-64");

    assert_eq!(
      actual,
      "flex h-10 rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] border bg-background px-3 py-2 text-sm transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50 border-destructive focus-visible:ring-destructive w-64"
    );
    assert!(actual.contains("border-destructive focus-visible:ring-destructive"));
    assert!(actual.ends_with("w-64"));
  }

  #[test]
  fn input_styled_class_supports_sizes_and_variants() {
    let sm_soft = input_styled_class(InputSize::Sm, InputVariant::Soft, false, "");
    let lg_ghost = input_styled_class(InputSize::Lg, InputVariant::Ghost, true, "w-72");

    assert!(sm_soft.contains("h-8 px-2.5 py-1 text-xs"));
    assert!(sm_soft.contains("bg-muted/60"));
    assert!(lg_ghost.contains("h-12 px-4 py-2.5 text-base"));
    assert!(lg_ghost.contains("bg-transparent"));
    assert!(lg_ghost.contains("border-destructive"));
    assert!(lg_ghost.ends_with("w-72"));
  }
}
