//! Button: the main control for actions and form submission.
use crate::density::use_density;
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::density::DensityProvider;

  #[test]
  fn button_takes_its_density_from_the_provider() {
    fn app() -> Element {
      rsx! {
        Button { "Plain" }
        DensityProvider { density: UiDensity::Touch, Button { "Touch" } }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert_eq!(html.matches("min-h-12").count(), 1, "{html}");
    assert_eq!(html.matches("min-h-").count(), 1, "{html}");
  }

  #[test]
  fn button_class_includes_variant_size_density_and_user_class() {
    let actual =
      button_class(ButtonVariant::Destructive, ButtonSize::Lg, UiDensity::Touch, "w-full");

    assert!(actual.contains(BUTTON_BASE_CLASS));
    assert!(actual.contains("bg-destructive text-destructive-foreground hover:bg-[color-mix(in_oklab,var(--destructive)_var(--dxui-fill,100%),transparent)]"));
    assert!(actual.contains("h-12 px-6 text-base"));
    assert!(actual.contains("min-h-12"));
    assert!(actual.ends_with("w-full"));
  }

  #[test]
  fn hover_keeps_theme_contrast_and_accepts_custom_colors() {
    for variant in [ButtonVariant::Primary, ButtonVariant::Secondary, ButtonVariant::Destructive] {
      assert!(variant.class().contains("var(--dxui-fill,100%)"));
      let custom = button_class(
        variant,
        ButtonSize::Md,
        UiDensity::Comfortable,
        "hover:bg-accent shadow-none",
      );
      assert!(custom.contains("hover:bg-accent"));
      assert!(!custom.contains("--dxui-fill"));
      assert!(!custom.contains("shadow-[shadow:"));
    }

    assert!(ButtonVariant::Soft.class().contains("var(--dxui-tint,12%)"));
  }

  #[test]
  fn focus_ring_uses_the_surface_foreground_and_accepts_overrides() {
    let classes =
      |extra| button_class(ButtonVariant::Primary, ButtonSize::Md, UiDensity::Comfortable, extra);
    let base = classes("");
    assert!(base.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
    assert!(base.contains("focus-visible:ring-offset-[length:var(--dxui-offset,2px)]"));
    assert!(base.contains("focus-visible:outline-hidden"));

    let custom = classes("focus-visible:ring-ring focus-visible:ring-offset-2");
    assert!(!custom.contains("--dxui-focus"));
    assert!(!custom.contains("--dxui-offset"));
    assert!(custom.contains("focus-visible:ring-2"));
    assert!(custom.contains("focus-visible:ring-offset-background"));
  }

  #[test]
  fn default_density_keeps_the_size_height() {
    let small = button_class(ButtonVariant::Primary, ButtonSize::Sm, UiDensity::Comfortable, "");
    let medium = button_class(ButtonVariant::Primary, ButtonSize::Md, UiDensity::Comfortable, "");

    assert!(small.contains("h-8") && !small.contains("min-h-10"), "{small}");
    assert!(medium.contains("h-10"), "{medium}");
  }

  #[test]
  fn button_class_preserves_static_tailwind_tokens() {
    let actual = button_class(ButtonVariant::Primary, ButtonSize::Md, UiDensity::Comfortable, "");

    assert!(actual.contains("bg-primary"));
    assert!(
      actual.contains(
        "hover:bg-[color-mix(in_oklab,var(--primary)_var(--dxui-fill,100%),transparent)]"
      )
    );
    assert!(!actual.contains("{}"));
  }

  #[test]
  fn link_text_uses_the_foreground_color() {
    // Theme presets may have a light primary that cannot be text on the page
    // background (RFC 0057), so only the underline takes the primary color.
    let actual = button_class(ButtonVariant::Link, ButtonSize::Md, UiDensity::Comfortable, "");

    assert!(actual.contains("text-foreground decoration-primary"));
    assert!(!actual.contains("text-primary"));
  }

  #[test]
  fn soft_and_dash_variants_keep_foreground_text() {
    let soft = button_class(ButtonVariant::Soft, ButtonSize::Xs, UiDensity::Comfortable, "");
    let dash = button_class(ButtonVariant::Dash, ButtonSize::IconSm, UiDensity::Comfortable, "");
    let icon_lg =
      button_class(ButtonVariant::Outline, ButtonSize::IconLg, UiDensity::Comfortable, "");

    assert!(soft.contains("bg-primary/10 text-foreground"));
    assert!(soft.contains("h-7 px-2.5 text-xs"));
    assert!(dash.contains("border-dashed"));
    assert!(dash.contains("h-8 w-8"));
    assert!(icon_lg.contains("h-12 w-12"));
  }

  #[test]
  fn loading_button_disables_sets_aria_busy_and_renders_spinner() {
    fn app() -> Element {
      rsx! { Button { loading: true, "Saving" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains("disabled"), "{html}");
    assert!(html.contains(r#"aria-busy="true""#), "{html}");
    assert!(html.contains("animate-spin"), "{html}");
    assert!(html.contains("size-4"), "{html}");
  }

  #[test]
  fn compact_density_keeps_xs_height() {
    let xs = button_class(ButtonVariant::Primary, ButtonSize::Xs, UiDensity::Compact, "");
    let sm = button_class(ButtonVariant::Primary, ButtonSize::Sm, UiDensity::Compact, "");

    assert!(xs.contains("h-7") && !xs.contains("min-h-8"), "{xs}");
    assert!(sm.contains("h-8") && sm.contains("min-h-8"), "{sm}");
  }

  #[test]
  fn compact_loading_button_uses_smaller_spinner() {
    fn app() -> Element {
      rsx! { Button { size: ButtonSize::Xs, loading: true, "Syncing" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains("size-3") && !html.contains("size-4"), "{html}");
  }
}
