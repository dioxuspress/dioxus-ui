//! Link: styled anchor links with semantic color variants and underline modes.

use crate::safe_url::safe_href;
use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Visual color variant for `Link`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LinkVariant {
  /// Page foreground with a primary tint on hover.
  #[default]
  Default,
  /// Foreground tinted with the primary brand color.
  Primary,
  /// Foreground tinted with the secondary accent.
  Secondary,
  /// Foreground tinted with the highlight accent.
  Accent,
  /// Neutral foreground color.
  Neutral,
  /// Subdued muted foreground color.
  Muted,
  /// Positive semantic color.
  Success,
  /// Warning semantic color.
  Warning,
  /// Destructive semantic color.
  Destructive,
}

impl LinkVariant {
  /// Tailwind classes for this variant.
  pub const fn class(self) -> &'static str {
    match self {
      // Fill tokens and their paired foregrounds can disappear on the page background.
      Self::Default => {
        "text-foreground hover:text-[color-mix(in_oklab,var(--foreground)_80%,var(--primary))]"
      }
      Self::Primary => {
        "text-[color-mix(in_oklab,var(--foreground)_80%,var(--primary))] hover:text-foreground"
      }
      Self::Secondary => {
        "text-[color-mix(in_oklab,var(--foreground)_80%,var(--secondary))] hover:text-foreground"
      }
      Self::Accent => {
        "text-[color-mix(in_oklab,var(--foreground)_90%,var(--accent))] hover:text-foreground"
      }
      Self::Neutral => {
        "text-[color-mix(in_oklab,var(--foreground),var(--muted-foreground))] hover:text-foreground"
      }
      Self::Muted => "text-muted-foreground hover:text-foreground",
      Self::Success => {
        "text-[color-mix(in_oklab,var(--foreground)_90%,var(--success))] hover:text-foreground"
      }
      Self::Warning => {
        "text-[color-mix(in_oklab,var(--foreground)_90%,var(--warning))] hover:text-foreground"
      }
      Self::Destructive => "text-destructive hover:text-foreground",
    }
  }
}

/// Underline behavior for `Link`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LinkUnderline {
  /// Always underlined.
  #[default]
  Always,
  /// Underlined only on hover or focus-visible.
  Hover,
  /// Never underlined.
  None,
}

impl LinkUnderline {
  /// Tailwind classes for this underline mode.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Always => "underline underline-offset-4",
      Self::Hover => "no-underline hover:underline focus-visible:underline underline-offset-4",
      Self::None => "no-underline",
    }
  }
}

const LINK_BASE_CLASS: &str = "inline-flex max-w-full items-center gap-1 wrap-anywhere font-medium transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:decoration-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foreground rounded-xs";

/// Classes for `Link`: base styles, variant, underline mode, and custom `class`.
pub fn link_class(variant: LinkVariant, underline: LinkUnderline, class: &str) -> String {
  merge_classes(
    classes([Some(LINK_BASE_CLASS), Some(variant.class()), Some(underline.class())]),
    class,
  )
}

/// A styled anchor link that filters unsafe URL schemes.
#[component]
pub fn Link(
  href: String,
  #[props(default)] variant: LinkVariant,
  #[props(default)] underline: LinkUnderline,
  #[props(default)] external: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = link_class(variant, underline, &class);
  let resolved_href = safe_href(href);

  rsx! {
    a {
      class,
      href: resolved_href,
      target: external.then_some("_blank"),
      rel: external.then_some("noopener noreferrer"),
      ..attributes,
      {children}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn link_class_applies_variant_and_underline() {
    let class = link_class(LinkVariant::Primary, LinkUnderline::Hover, "text-sm");
    assert!(class.contains("var(--primary)"));
    assert!(class.contains("hover:underline"));
    assert!(class.contains("focus-visible:underline"));
    assert!(class.ends_with("text-sm"));
  }

  #[test]
  fn link_wraps_and_keeps_keyboard_focus_without_an_underline() {
    let class = link_class(LinkVariant::Secondary, LinkUnderline::None, "");
    for token in ["max-w-full", "wrap-anywhere", "focus-visible:outline-2", "no-underline"] {
      assert!(class.split_whitespace().any(|item| item == token), "{class}");
    }
    assert!(!class.contains(":underline"), "{class}");
    let overrides = "max-w-none wrap-normal text-foreground hover:text-muted-foreground focus-visible:-outline-offset-2";
    let custom = link_class(LinkVariant::Secondary, LinkUnderline::None, overrides);
    assert!(custom.ends_with(overrides), "{custom}");
    for replaced in [
      "max-w-full",
      "wrap-anywhere",
      "color-mix",
      "hover:text-foreground",
      "focus-visible:outline-offset-2",
    ] {
      assert!(!custom.contains(replaced), "{custom}");
    }
  }

  #[test]
  fn link_drops_unsafe_href_and_supports_external() {
    let unsafe_html = render_element(rsx! {
      Link { href: "javascript:alert(1)".to_string(), "Bad" }
    });
    assert!(!unsafe_html.contains("href="));

    let external_html = render_element(rsx! {
      Link { href: "https://dioxuspress.dev".to_string(), external: true, "Docs" }
    });
    assert!(external_html.contains("href=\"https://dioxuspress.dev\""));
    assert!(external_html.contains("target=\"_blank\""));
    assert!(external_html.contains("rel=\"noopener noreferrer\""));
  }
}
