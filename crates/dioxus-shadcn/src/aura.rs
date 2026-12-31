//! Aura: soft semantic glow backdrop for spotlighting hero cards, badges, and feature panels.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Semantic color tone for the `Aura` glow layers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AuraTone {
  /// Uses the theme's primary and accent tokens (default).
  #[default]
  Primary,
  /// Uses secondary and primary tokens.
  Secondary,
  /// Uses accent and primary tokens.
  Accent,
  /// Uses destructive and primary tokens.
  Destructive,
}

impl AuraTone {
  /// Primary glow blob class using RFC 0051 semantic tokens.
  pub const fn primary_blob_class(self) -> &'static str {
    match self {
      Self::Primary => "bg-primary/40",
      Self::Secondary => "bg-secondary/60",
      Self::Accent => "bg-accent/70",
      Self::Destructive => "bg-destructive/40",
    }
  }

  /// Secondary glow blob class using RFC 0051 semantic tokens.
  pub const fn secondary_blob_class(self) -> &'static str {
    match self {
      Self::Primary => "bg-accent/50",
      Self::Secondary => "bg-primary/25",
      Self::Accent => "bg-primary/45",
      Self::Destructive => "bg-primary/15",
    }
  }
}

/// Spread size of the `Aura` ambient glow.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AuraSize {
  /// Subtle tight glow.
  Sm,
  /// Balanced ambient glow (default).
  #[default]
  Md,
  /// Wide hero-scale glow.
  Lg,
}

impl AuraSize {
  /// Blur paints past the wrapper without adding scrollable space.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Sm => "inset-0 blur-xl",
      Self::Md => "inset-0 blur-2xl",
      Self::Lg => "inset-0 blur-3xl",
    }
  }
}

const AURA_BASE_CLASS: &str = "relative isolate";

/// Classes for the `Aura` wrapper.
pub fn aura_class(class: &str) -> String {
  merge_classes(classes([Some(AURA_BASE_CLASS)]), class)
}

/// Wraps content with a soft, semantic-token ambient glow behind it.
#[component]
pub fn Aura(
  #[props(default)] tone: AuraTone,
  #[props(default)] size: AuraSize,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = aura_class(&class);
  let backdrop_size = size.class();
  let primary_blob = tone.primary_blob_class();
  let secondary_blob = tone.secondary_blob_class();

  rsx! {
    div {
      class,
      "data-aura-tone": match tone {
        AuraTone::Primary => "primary",
        AuraTone::Secondary => "secondary",
        AuraTone::Accent => "accent",
        AuraTone::Destructive => "destructive",
      },
      ..attributes,
      div {
        class: "pointer-events-none absolute {backdrop_size} -z-10 overflow-hidden rounded-3xl",
        "aria-hidden": "true",
        div { class: "absolute -top-1/4 -start-1/4 size-full rounded-full {primary_blob}" }
        div { class: "absolute -bottom-1/4 -end-1/4 size-full rounded-full {secondary_blob}" }
      }
      {children}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn aura_renders_semantic_glow_layers() {
    let html = render_element(rsx! {
      Aura { tone: AuraTone::Accent, size: AuraSize::Lg, class: "my-panel", id: "sample",
        button { "Spotlight" }
      }
    });
    assert!(html.contains("data-aura-tone=\"accent\""));
    assert!(html.contains("bg-accent/"));
    assert!(html.contains("bg-primary/"));
    assert!(html.contains("my-panel"));
    assert!(html.contains("id=\"sample\""));
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("pointer-events-none"));
    assert!(html.contains("blur-3xl"));
    assert!(html.contains("</div><button>Spotlight</button>"));
  }

  #[test]
  fn aura_spreads_by_blur_without_extending_the_backdrop() {
    for size in [AuraSize::Sm, AuraSize::Md, AuraSize::Lg] {
      let html = render_element(rsx! { Aura { size, "Panel" } });
      assert!(html.contains("inset-0"));
      assert!(!html.contains("-inset-"));
    }
  }
}
