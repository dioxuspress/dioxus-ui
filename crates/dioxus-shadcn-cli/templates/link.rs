//! Link: styled anchor links with semantic color variants and underline modes.

use super::safe_url::safe_href;
use super::utils::{classes, merge_classes};
use dioxus::prelude::*;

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
