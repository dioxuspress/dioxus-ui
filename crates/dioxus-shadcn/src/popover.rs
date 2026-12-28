//! Popover: a non-modal panel anchored to a trigger, with header, title, and
//! description parts.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  DismissBehavior, OverlayAlign, OverlaySide, PopoverPrimitiveConfig,
};

use crate::anchored_overlay::{AnchoredPlacement, use_anchored_overlay};
use crate::default_attribute::default_attribute;
use crate::dialog_labels::{DialogLabelPart, use_dialog_label_part, use_dialog_labels};
use crate::overlay_root::{OverlayRoot, overlay_trigger, use_overlay_root};
use crate::root_state::use_root_context;

const POPOVER_CONTENT_BASE_CLASS: &str = "z-50 w-72 max-w-[calc(100vw-16px)] max-h-[calc(100dvh-16px)] overflow-auto wrap-anywhere rounded-[var(--dxui-radius-surface,calc(var(--radius)_-_2px))] border border-[color:var(--dxui-edge,var(--border))] bg-popover p-4 text-popover-foreground shadow-[shadow:var(--dxui-depth-surface,0_0_transparent),var(--shadow-md)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--ring))]";
const POPOVER_HEADER_BASE_CLASS: &str = "grid gap-1";
const POPOVER_TITLE_BASE_CLASS: &str = "font-medium leading-none text-foreground";
const POPOVER_DESCRIPTION_BASE_CLASS: &str = "text-sm text-muted-foreground";

/// Classes for the panel: base classes with `class` merged over them.
pub fn popover_content_class(class: &str) -> String {
  merge_classes(classes([Some(POPOVER_CONTENT_BASE_CLASS)]), class)
}

fn popover_header_class(class: &str) -> String {
  merge_classes(classes([Some(POPOVER_HEADER_BASE_CLASS)]), class)
}

fn popover_title_class(class: &str) -> String {
  merge_classes(classes([Some(POPOVER_TITLE_BASE_CLASS)]), class)
}

fn popover_description_class(class: &str) -> String {
  merge_classes(classes([Some(POPOVER_DESCRIPTION_BASE_CLASS)]), class)
}

/// What a `Popover` shares with its parts.
#[derive(Clone, Copy)]
struct PopoverContext(OverlayRoot);

fn use_popover(part: &str) -> OverlayRoot {
  use_root_context::<PopoverContext>(part, "Popover").0
}

/// The root of a popover: it owns whether it is open. Pass `open` to control
/// it, or `default_open` to start it; `on_open_change` hears every change the
/// user makes either way.
#[component]
pub fn Popover(
  #[props(default)] open: ReadSignal<Option<bool>>,
  #[props(default)] default_open: bool,
  #[props(default)] on_open_change: Option<EventHandler<bool>>,
  children: Element,
) -> Element {
  let root = use_overlay_root("popover", open, default_open, on_open_change);
  use_context_provider(|| PopoverContext(root));

  rsx! { {children} }
}

/// A button that toggles the popover and anchors its content. Style it with
/// `class`, such as `button_class(..)`.
#[component]
pub fn PopoverTrigger(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_popover("PopoverTrigger");
  overlay_trigger(root, "dialog", class, disabled, attributes, children)
}

/// Non-modal content, placed next to the `PopoverTrigger` (or the virtual
/// viewport rectangle `anchor_rect`, `(left, top, width, height)`) with fixed
/// positioning, flipping and shifting to stay in the viewport. Escape and
/// outside interactions close it per `dismiss`.
#[component]
pub fn PopoverContent(
  #[props(default)] class: String,
  #[props(default = OverlaySide::Bottom)] side: OverlaySide,
  #[props(default)] align: OverlayAlign,
  #[props(default = 4)] side_offset: i32,
  #[props(default)] anchor_rect: Option<(f64, f64, f64, f64)>,
  #[props(default = DismissBehavior::popover_default())] dismiss: DismissBehavior,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_popover("PopoverContent");
  let class = popover_content_class(&class);
  let open = root.is_open();
  let id = default_attribute(&attributes, "id", root.content_id());
  let (labelledby, describedby) = use_dialog_labels().content_attributes(&attributes);
  let anchored = use_anchored_overlay(
    open,
    AnchoredPlacement {
      anchor_id: if anchor_rect.is_some() { None } else { Some(root.trigger_id()) },
      anchor_point: None,
      anchor_rect,
      side,
      align,
      side_offset,
    },
    dismiss,
    Some(root.set_open),
  );

  rsx! {
    div {
      role: "dialog",
      id,
      class,
      "aria-labelledby": labelledby,
      "aria-describedby": describedby,
      hidden: !open,
      "data-state": if open { "open" } else { "closed" },
      "data-dxui-popover": "",
      "data-dxui-anchored": anchored,
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn PopoverHeader(#[props(default)] class: String, children: Element) -> Element {
  let class = popover_header_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn PopoverTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = popover_title_class(&class);
  let id = use_dialog_label_part(DialogLabelPart::Title);

  rsx! {
    h3 {
      class,
      id,
      {children}
    }
  }
}

#[component]
pub fn PopoverDescription(#[props(default)] class: String, children: Element) -> Element {
  let class = popover_description_class(&class);
  let id = use_dialog_label_part(DialogLabelPart::Description);

  rsx! {
    p {
      class,
      id,
      {children}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  #[test]
  fn ssr_popover_anchors_its_content_to_the_trigger() {
    fn app() -> Element {
      rsx! {
        Popover { default_open: true,
          PopoverTrigger { "Share" }
          PopoverContent { PopoverTitle { "Share link" } }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"id="dxui-popover-0-trigger""#), "{html}");
    assert!(html.contains(r#"aria-expanded="true" aria-controls="dxui-popover-0-content""#));
    assert!(html.contains(r#"role="dialog" id="dxui-popover-0-content""#), "{html}");
    assert!(!html.contains(" hidden"), "{html}");
  }

  #[test]
  fn ssr_popover_keeps_the_anchor_key_with_custom_ids() {
    fn app() -> Element {
      rsx! {
        Popover {
          PopoverTrigger { id: "edit", "aria-controls": "editor", "Edit" }
          PopoverContent { id: "editor", "aria-label": "Edit" }
        }
      }
    }
    let html = render(app);
    assert!(html.contains(r#"id="edit""#), "{html}");
    assert!(html.contains(r#"data-dxui-anchor="dxui-popover-0-trigger""#), "{html}");
    assert!(html.contains(r#"id="editor""#), "{html}");
    assert!(html.contains(r#"aria-controls="editor""#), "{html}");
    assert_eq!(html.matches("aria-controls=").count(), 1, "{html}");
  }

  #[test]
  fn ssr_popover_part_outside_its_root_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        PopoverContent { "Body" }
      }
    }
    let html = render(app);

    assert!(html.contains("before"));
    assert!(!html.contains("Body"), "{html}");
  }

  #[test]
  fn popover_content_bounds_allow_user_overrides() {
    let panel = popover_content_class("w-80");
    assert!(panel.contains("max-w-[calc(100vw-16px)]"));
    assert!(panel.contains("max-h-[calc(100dvh-16px)]"));
    assert!(panel.contains("overflow-auto wrap-anywhere"));
    assert!(!panel.contains("w-72"));
    assert!(panel.ends_with("w-80"));

    let custom = popover_content_class("max-w-none max-h-80 overflow-visible");
    assert!(!custom.contains("calc(100"));
    assert!(!custom.contains("overflow-auto"));
    assert!(custom.ends_with("max-w-none max-h-80 overflow-visible"));
  }

  #[test]
  fn popover_primitive_config_is_reexported() {
    let config = PopoverPrimitiveConfig::controlled(true);

    assert!(config.open);
    assert_eq!(config.side, OverlaySide::Bottom);
    assert_eq!(config.align, OverlayAlign::Center);
  }

  #[test]
  fn ssr_popover_supports_virtual_anchor_rect_without_trigger() {
    fn app() -> Element {
      rsx! {
        Popover { default_open: true,
          PopoverContent {
            anchor_rect: Some((120.0, 240.0, 80.0, 20.0)),
            "aria-label": "Selection actions",
            "Highlight"
          }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"role="dialog""#), "{html}");
    assert!(html.contains(r#"data-state="open""#), "{html}");
    assert!(html.contains("Highlight"), "{html}");
    assert!(!html.contains(" hidden"), "{html}");
  }
}
