//! Swap: a toggle button that switches between two elements, such as a menu icon
//! that becomes a close icon.
use super::density::{density_control_class, density_hit_area_class, use_density};
use super::utils::{classes, merge_classes};
use dioxus::prelude::*;

/// How a `Swap` moves from one layer to the other.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SwapEffect {
  /// Cross-fades the layers.
  #[default]
  Fade,
  /// Turns the layers a quarter turn as they fade.
  Rotate,
  /// Flips the layers like a card.
  Flip,
}

impl SwapEffect {
  /// The layer's transform and opacity when shown and when hidden.
  pub const fn layer_class(self, shown: bool) -> &'static str {
    match (self, shown) {
      (Self::Fade, true) => "opacity-100",
      (Self::Fade, false) => "opacity-0",
      (Self::Rotate, true) => "rotate-0 opacity-100",
      (Self::Rotate, false) => "rotate-90 opacity-0",
      (Self::Flip, true) => "[transform:rotateY(0deg)]",
      (Self::Flip, false) => "[transform:rotateY(180deg)]",
    }
  }
}

const SWAP_BASE_CLASS: &str = "relative inline-grid max-w-full cursor-pointer place-items-center rounded-md wrap-anywhere [perspective:600px] focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] focus-visible:ring-offset-[length:var(--dxui-offset,2px)] focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const SWAP_LAYER_BASE_CLASS: &str = "col-start-1 row-start-1 transition-[opacity,rotate,transform] duration-300 [backface-visibility:hidden] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";

/// Classes for the button that stacks both layers in one cell, with `class` merged over them.
pub fn swap_class(class: &str) -> String {
  merge_classes(classes([Some(SWAP_BASE_CLASS)]), class)
}

/// Classes for a layer: the shared transition, then `effect`'s shown or hidden state.
pub fn swap_layer_class(effect: SwapEffect, shown: bool) -> String {
  classes([Some(SWAP_LAYER_BASE_CLASS), Some(effect.layer_class(shown))])
}

/// A toggle button that shows `on` when `active` and `off` otherwise. A
/// press calls `on_active_change` with the new state; the hidden layer is
/// `aria-hidden`. Name it with `aria-label` when the layers are icons.
#[component]
pub fn Swap(
  #[props(default)] active: bool,
  on: Element,
  off: Element,
  #[props(default)] effect: SwapEffect,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] on_active_change: Option<EventHandler<bool>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
) -> Element {
  // Keep the rounded corners inside the square Touch target.
  let density = use_density();
  let target =
    classes([Some(density_control_class(density)), Some(density_hit_area_class(density))]);
  let class = swap_class(&merge_classes(target, &class));

  rsx! {
    button {
      class,
      r#type: "button",
      disabled,
      "aria-pressed": "{active}",
      "data-state": if active { "on" } else { "off" },
      onclick: move |_| {
        if let Some(handler) = on_active_change {
          handler.call(!active);
        }
      },
      ..attributes,
      span {
        class: swap_layer_class(effect, active),
        "aria-hidden": (!active).then_some("true"),
        {on}
      }
      span {
        class: swap_layer_class(effect, !active),
        "aria-hidden": active.then_some("true"),
        {off}
      }
    }
  }
}
