//! Button: the main control for actions and form submission.
use super::density::use_density;
use super::utils::{UiDensity, classes, merge_classes};
use dioxus::prelude::*;

/// The look of a `Button`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonVariant {
  /// The primary fill, for the main action.
  #[default]
  Primary,
  /// The secondary fill, for other actions.
  Secondary,
  /// The destructive fill, for actions that delete or cannot be undone.
  Destructive,
  /// A border on the background.
  Outline,
  /// No fill until hovered.
  Ghost,
  /// Looks like a link, underlined on hover.
  Link,
  /// A subtle primary-tinted surface with foreground text.
  Soft,
  /// A dashed border on the background, for additive or draft actions.
  Dash,
}

impl ButtonVariant {
  /// The variant's color and hover classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Primary => {
        "bg-primary text-primary-foreground hover:bg-[color-mix(in_oklab,var(--primary)_var(--dxui-fill,100%),transparent)]"
      }
      Self::Secondary => {
        "bg-secondary text-secondary-foreground hover:bg-[color-mix(in_oklab,var(--secondary)_var(--dxui-fill,100%),transparent)]"
      }
      Self::Destructive => {
        "bg-destructive text-destructive-foreground hover:bg-[color-mix(in_oklab,var(--destructive)_var(--dxui-fill,100%),transparent)]"
      }
      Self::Outline => {
        "border border-[color:var(--dxui-edge,var(--input))] bg-background hover:bg-accent"
      }
      Self::Ghost => "bg-transparent hover:bg-accent",
      Self::Link => {
        "bg-transparent text-foreground decoration-primary underline-offset-4 hover:underline"
      }
      Self::Soft => {
        "bg-primary/10 text-foreground hover:bg-[color-mix(in_oklab,var(--primary)_var(--dxui-tint,12%),transparent)]"
      }
      Self::Dash => {
        "border border-dashed border-[color:var(--dxui-edge,var(--input))] bg-background text-foreground hover:bg-accent"
      }
    }
  }
}

/// The height and padding of a `Button`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonSize {
  /// Extra small: 28 pixels high.
  Xs,
  /// Small: 32 pixels high.
  Sm,
  /// Medium: 40 pixels high.
  #[default]
  Md,
  /// Large: 48 pixels high.
  Lg,
  /// A 40 pixel square, for a button that holds only an icon.
  Icon,
  /// A 32 pixel square, for a compact icon-only button.
  IconSm,
  /// A 48 pixel square, for a large icon-only button.
  IconLg,
}

impl ButtonSize {
  /// The size's height, padding, and text size classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Xs => "h-7 px-2.5 text-xs",
      Self::Sm => "h-8 px-3 text-sm",
      Self::Md => "h-10 px-4 text-sm",
      Self::Lg => "h-12 px-6 text-base",
      Self::Icon => "h-10 w-10",
      Self::IconSm => "h-8 w-8",
      Self::IconLg => "h-12 w-12",
    }
  }
}

const BUTTON_BASE_CLASS: &str = "inline-flex items-center justify-center rounded-[var(--dxui-radius-control,calc(var(--radius)_-_2px))] font-medium transition-[background-color,color,border-color,box-shadow] duration-[var(--dxui-duration-fast,135ms)] ease-[var(--dxui-ease,ease-out)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:transition-none disabled:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] focus-visible:ring-offset-[length:var(--dxui-offset,2px)] focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const BUTTON_DEPTH_CLASS: &str = "shadow-[shadow:var(--dxui-depth-action,0_0_transparent)] not-disabled:hover:[--dxui-depth-action:var(--dxui-depth-hover,inset_0_0_0_1px_color-mix(in_oklab,currentColor_35%,transparent))] not-disabled:active:[--dxui-depth-action:var(--dxui-depth-pressed)] forced-colors:not-disabled:not-focus-visible:hover:outline-1";
const BUTTON_SPINNER_CLASS: &str = "me-2 inline-block size-4 shrink-0 animate-spin motion-reduce:animate-none in-[[data-dxui-motion=off]]:animate-none rounded-full border-2 border-current border-t-transparent";
const BUTTON_COMPACT_SPINNER_CLASS: &str = "me-1.5 inline-block size-3 shrink-0 animate-spin motion-reduce:animate-none in-[[data-dxui-motion=off]]:animate-none rounded-full border-2 border-current border-t-transparent";

/// Classes for the button: base classes, the variant's, the size's, a minimum
/// height for `density` (and a minimum width at Touch), then `class` merged over them.
/// At the default `Comfortable` the size alone sets the height, so `Sm` stays
/// 32 pixels high; at `Compact`, `Xs` keeps its 28 pixel height (`h-7`).
pub fn button_class(
  variant: ButtonVariant,
  size: ButtonSize,
  density: UiDensity,
  class: &str,
) -> String {
  let size_class = match (density, size) {
    (UiDensity::Compact, ButtonSize::Md) => {
      "h-[var(--dxui-compact-height,calc(var(--spacing)*10))] px-4 text-sm"
    }
    (UiDensity::Compact, ButtonSize::Icon) => {
      "h-[var(--dxui-compact-height,calc(var(--spacing)*10))] w-[var(--dxui-compact-height,calc(var(--spacing)*10))]"
    }
    _ => size.class(),
  };
  let density_class = match density {
    UiDensity::Compact if size == ButtonSize::Xs => None,
    UiDensity::Compact => Some("min-h-8"),
    UiDensity::Comfortable => None,
    // A 44 px wide rounded button loses the corners of the Touch target.
    UiDensity::Touch => Some("min-h-12 min-w-[var(--dxui-touch-width,calc(var(--spacing)*11))]"),
  };

  let depth = match variant {
    ButtonVariant::Primary
    | ButtonVariant::Secondary
    | ButtonVariant::Destructive
    | ButtonVariant::Outline => Some(BUTTON_DEPTH_CLASS),
    ButtonVariant::Link | ButtonVariant::Ghost | ButtonVariant::Soft | ButtonVariant::Dash => None,
  };
  merge_classes(
    classes([
      Some(BUTTON_BASE_CLASS),
      Some(variant.class()),
      Some(size_class),
      density_class,
      depth,
    ]),
    class,
  )
}

/// Takes its density from the nearest `DensityProvider` (RFC 0078). Calls
/// `onclick` on a click, Enter, or Space. Setting `loading` disables the
/// button, adds `aria-busy="true"`, and renders a leading spinner. Other
/// attributes, such as `type`, `name`, and `aria-label`, are passed to the
/// button, which keeps the native `submit` type inside a form unless `r#type`
/// says otherwise.
#[component]
pub fn Button(
  #[props(default)] variant: ButtonVariant,
  #[props(default)] size: ButtonSize,
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(default)] loading: bool,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = button_class(variant, size, use_density(), &class);
  let is_disabled = disabled || loading;
  let spinner_class = match size {
    ButtonSize::Xs | ButtonSize::IconSm => BUTTON_COMPACT_SPINNER_CLASS,
    _ => BUTTON_SPINNER_CLASS,
  };

  rsx! {
    button {
      class,
      disabled: is_disabled,
      "aria-busy": loading.then_some("true"),
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
      if loading {
        span {
          class: spinner_class,
          "aria-hidden": "true",
        }
      }
      {children}
    }
  }
}
