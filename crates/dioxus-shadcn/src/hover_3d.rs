//! Hover3D: interactive 3D perspective tilt card that responds to pointer zones without JS eval.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};
use std::rc::Rc;

/// Tilt intensity preset for `Hover3D`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Hover3dIntensity {
  /// Gentle 5-degree tilt.
  Subtle,
  /// Balanced 10-degree tilt (default).
  #[default]
  Default,
  /// Pronounced 15-degree tilt.
  Strong,
}

impl Hover3dIntensity {
  /// Maximum tilt angle in degrees for this intensity.
  pub const fn max_degrees(self) -> i8 {
    match self {
      Self::Subtle => 5,
      Self::Default => 10,
      Self::Strong => 15,
    }
  }
}

const HOVER_3D_BASE_CLASS: &str =
  "group relative inline-block max-w-full select-none wrap-anywhere";
const HOVER_3D_SURFACE_BASE_CLASS: &str = "relative overflow-hidden rounded-xl transform-[var(--dxui-tilt)] transition-transform duration-200 ease-out motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none motion-reduce:transform-none in-[[data-dxui-motion=off]]:transform-none";

/// Classes for the outer `Hover3D` wrapper.
pub fn hover_3d_class(class: &str) -> String {
  merge_classes(classes([Some(HOVER_3D_BASE_CLASS)]), class)
}

/// Classes for the tilted inner `Hover3D` surface.
pub fn hover_3d_surface_class(class: &str) -> String {
  merge_classes(classes([Some(HOVER_3D_SURFACE_BASE_CLASS)]), class)
}

/// Computes the CSS `transform` value for a `(rx_factor, ry_factor)` grid cell in `[-1, 0, 1]`.
pub fn hover_3d_transform(
  rx_factor: i8,
  ry_factor: i8,
  intensity: Hover3dIntensity,
  perspective_px: u32,
) -> String {
  if rx_factor == 0 && ry_factor == 0 {
    return format!("perspective({perspective_px}px) rotateX(0deg) rotateY(0deg) scale3d(1, 1, 1)");
  }
  let deg = intensity.max_degrees();
  let rx = i16::from(rx_factor) * i16::from(deg);
  let ry = i16::from(ry_factor) * i16::from(deg);
  format!(
    "perspective({perspective_px}px) rotateX({rx}deg) rotateY({ry}deg) scale3d(1.02, 1.02, 1.02)"
  )
}

fn zone(offset: f64, length: f64) -> i8 {
  if length <= 0.0 {
    0
  } else if offset < length / 3.0 {
    -1
  } else if offset < length * 2.0 / 3.0 {
    0
  } else {
    1
  }
}

/// Wraps card or showcase content in a 3D perspective container that tilts toward the hovered zone.
#[component]
pub fn Hover3D(
  #[props(default)] intensity: Hover3dIntensity,
  #[props(default = 900)] perspective: u32,
  #[props(default = true)] shine: bool,
  #[props(default)] class: String,
  #[props(default)] surface_class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let mut tilt = use_signal(|| (0i8, 0i8));
  let (rx_factor, ry_factor) = tilt();
  let wrapper_class = hover_3d_class(&class);
  let inner_class = hover_3d_surface_class(&surface_class);
  let transform = hover_3d_transform(rx_factor, ry_factor, intensity, perspective);
  let active = rx_factor != 0 || ry_factor != 0;

  let mut mounted = use_signal(|| None::<Rc<MountedData>>);
  let mut pending = use_signal(|| None);
  let mut reset = move || {
    pending.set(None);
    tilt.set((0, 0));
  };

  rsx! {
    div {
      class: wrapper_class,
      "data-hover-3d-active": active.to_string(),
      onmounted: move |event| mounted.set(Some(event.data())),
      onpointerleave: move |_| reset(),
      onpointercancel: move |_| reset(),
      onpointermove: move |event| {
        if event.pointer_type() == "touch" {
          return;
        }
        let Some(wrapper) = mounted.peek().clone() else { return };
        // Measure the stable wrapper, never a transformed child. Native WebViews
        // may receive more moves while the measurement is in flight.
        if pending.write().replace(event.client_coordinates()).is_some() {
          return;
        }
        spawn(async move {
          let rect = wrapper.get_client_rect().await;
          let (Ok(rect), Some(point)) = (rect, pending.write().take()) else { return };
          let next = (
            -zone(point.y - rect.origin.y, rect.size.height),
            zone(point.x - rect.origin.x, rect.size.width),
          );
          if *tilt.peek() != next {
            tilt.set(next);
          }
        });
      },
      ..attributes,
      div {
        class: inner_class,
        style: "--dxui-tilt: {transform};",
        {children}
        if shine {
          div {
            class: if active {
              "pointer-events-none absolute inset-0 bg-linear-to-tr from-transparent via-background/10 to-background/25 opacity-100 transition-opacity duration-200 motion-reduce:hidden in-[[data-dxui-motion=off]]:hidden"
            } else {
              "pointer-events-none absolute inset-0 opacity-0 transition-opacity duration-200 motion-reduce:hidden in-[[data-dxui-motion=off]]:hidden"
            },
            "aria-hidden": "true",
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn hover_3d_transform_calculates_angles() {
    assert_eq!(
      hover_3d_transform(1, -1, Hover3dIntensity::Default, 900),
      "perspective(900px) rotateX(10deg) rotateY(-10deg) scale3d(1.02, 1.02, 1.02)"
    );
    assert_eq!(
      hover_3d_transform(0, 0, Hover3dIntensity::Strong, 800),
      "perspective(800px) rotateX(0deg) rotateY(0deg) scale3d(1, 1, 1)"
    );
  }

  #[test]
  fn hover_3d_bounds_wide_content_unless_overridden() {
    let html = render_element(rsx! {
      Hover3D { class: "w-72", "PerspectivePerspectivePerspective" }
    });
    for token in ["w-72", "max-w-full", "wrap-anywhere"] {
      assert!(html.contains(token), "{html}");
    }
    let custom = hover_3d_class("max-w-none wrap-normal");
    assert!(!custom.contains("max-w-full") && !custom.contains("wrap-anywhere"), "{custom}");
  }

  #[test]
  fn hover_3d_keeps_the_child_on_top() {
    let html = render_element(rsx! {
      Hover3D { class: "w-64",
        div { "Card content" }
      }
    });
    assert!(html.contains("data-hover-3d-active=\"false\""));
    assert!(!html.contains("z-10"));
    assert!(html.contains("Card content"));
  }

  #[test]
  fn tilt_uses_thirds_and_clamps_edges() {
    assert_eq!(zone(-1.0, 90.0), -1);
    assert_eq!(zone(30.0, 90.0), 0);
    assert_eq!(zone(60.0, 90.0), 1);
    assert_eq!(zone(100.0, 90.0), 1);
    assert_eq!(zone(0.0, 0.0), 0);
  }
}
