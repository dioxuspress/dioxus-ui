//! Drawer: a bottom modal for task flows on phones. It reuses the dialog
//! primitive's defaults with bottom-first sizing.

use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  DialogPrimitiveConfig, DismissBehavior, FocusReturn, FocusStrategy, PortalTarget,
};

use crate::default_attribute::default_attribute;
use crate::density::{density_control_class, use_density, with_density};
use crate::dialog_labels::{DialogLabelPart, use_dialog_label_part, use_dialog_labels};
use crate::layer::use_layer;
use crate::modal_focus::use_modal_focus_scope_with_escape;
use crate::overlay_root::{OverlayRoot, overlay_trigger, use_overlay_root};
use crate::root_state::use_root_context;

const DRAWER_MOTION_CLASS: &str = "transition-[opacity,display] transition-discrete duration-[var(--dxui-duration,200ms)] ease-[var(--dxui-ease,ease-out)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none starting:opacity-0 data-[state=closed]:opacity-0 data-[state=closed]:duration-[var(--dxui-duration-fast,135ms)] data-[state=closed]:pointer-events-none";
const DRAWER_OVERLAY_BASE_CLASS: &str = "fixed inset-0 z-50 bg-black/50";
// Only a direct Close shares the title row. A nested Close stays in its
// footer. Keep controls clear of WebKit's overlay scrollbar on narrow screens.
const DRAWER_CONTENT_BASE_CLASS: &str = "fixed inset-x-0 bottom-0 z-50 grid max-h-[85dvh] grid-cols-1 auto-rows-max overflow-auto overscroll-contain scroll-py-6 wrap-anywhere gap-x-[8px] gap-y-4 has-[>[data-drawer-close]]:[&>h2]:self-center has-[>[data-drawer-close]]:grid-cols-[minmax(0,1fr)_fit-content(40%)] [&>[data-drawer-close]]:[grid-area:1/2] [&>[data-drawer-close]]:self-start has-[>[data-drawer-close]]:[&>:not(:first-child,[data-drawer-close])]:col-span-full rounded-t-[var(--dxui-radius-surface,calc(var(--radius)_-_2px))] border border-[color:var(--dxui-edge,var(--border))] bg-background p-[clamp(20px,5%,1.5rem)] shadow-[shadow:var(--dxui-depth-surface,0_0_transparent),var(--shadow-lg)] focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]";
const DRAWER_HEADER_BASE_CLASS: &str = "flex flex-col gap-2 text-center";
const DRAWER_FOOTER_BASE_CLASS: &str = "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
const DRAWER_TITLE_BASE_CLASS: &str =
  "text-balance text-lg font-semibold leading-tight text-foreground";
const DRAWER_DESCRIPTION_BASE_CLASS: &str = "text-balance text-sm text-muted-foreground";
const DRAWER_CLOSE_BASE_CLASS: &str = "inline-flex min-h-8 min-w-8 items-center justify-center justify-self-end text-foreground hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] disabled:pointer-events-none disabled:opacity-50";

/// Classes for the dimmed backdrop behind the drawer, with `class` merged over
/// them.
pub fn drawer_overlay_class(class: &str) -> String {
  merge_classes(classes([Some(DRAWER_OVERLAY_BASE_CLASS), Some(DRAWER_MOTION_CLASS)]), class)
}

/// Classes for the panel fixed to the bottom of the screen, with `class` merged
/// over them.
pub fn drawer_content_class(class: &str) -> String {
  merge_classes(classes([Some(DRAWER_CONTENT_BASE_CLASS), Some(DRAWER_MOTION_CLASS)]), class)
}

fn drawer_header_class(class: &str) -> String {
  merge_classes(classes([Some(DRAWER_HEADER_BASE_CLASS)]), class)
}

fn drawer_footer_class(class: &str) -> String {
  merge_classes(classes([Some(DRAWER_FOOTER_BASE_CLASS)]), class)
}

fn drawer_title_class(class: &str) -> String {
  merge_classes(classes([Some(DRAWER_TITLE_BASE_CLASS)]), class)
}

fn drawer_description_class(class: &str) -> String {
  merge_classes(classes([Some(DRAWER_DESCRIPTION_BASE_CLASS)]), class)
}

fn drawer_close_class(density: UiDensity, class: &str) -> String {
  let radius =
    if density == UiDensity::Touch { "rounded-[min(var(--radius-sm),2px)]" } else { "rounded-sm" };
  merge_classes(
    classes([Some(DRAWER_CLOSE_BASE_CLASS), Some(radius)]),
    &with_density(density_control_class(density), class),
  )
}

/// What a `Drawer` shares with its parts.
#[derive(Clone, Copy)]
struct DrawerContext(OverlayRoot);

fn use_drawer(part: &str) -> OverlayRoot {
  use_root_context::<DrawerContext>(part, "Drawer").0
}

/// The root of a drawer: it owns whether it is open. Pass `open` to control
/// it, or `default_open` to start it; `on_open_change` hears every change the
/// user makes either way.
#[component]
pub fn Drawer(
  #[props(default)] open: ReadSignal<Option<bool>>,
  #[props(default)] default_open: bool,
  #[props(default)] on_open_change: Option<EventHandler<bool>>,
  children: Element,
) -> Element {
  let root = use_overlay_root("drawer", open, default_open, on_open_change);
  use_context_provider(|| DrawerContext(root));

  rsx! { {children} }
}

/// A button that opens a drawer. Style it with `class`, such as
/// `button_class(..)`.
#[component]
pub fn DrawerTrigger(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_drawer("DrawerTrigger");
  overlay_trigger(root, "dialog", class, disabled, attributes, children)
}

#[component]
pub fn DrawerOverlay(
  #[props(default)] class: String,
  #[props(default = DismissBehavior::dialog_default())] dismiss: DismissBehavior,
) -> Element {
  let root = use_drawer("DrawerOverlay");
  let class = drawer_overlay_class(&class);
  let open = root.is_open();

  rsx! {
    div {
      class,
      hidden: !open,
      inert: (!open).then_some("true"),
      "data-state": if open { "open" } else { "closed" },
      onclick: move |_| {
        if dismiss.outside_pointer {
          root.set_open.call(false);
        }
      },
    }
  }
}

#[component]
pub fn DrawerContent(
  #[props(default)] class: String,
  #[props(default = DismissBehavior::dialog_default())] dismiss: DismissBehavior,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_drawer("DrawerContent");
  let class = drawer_content_class(&class);
  let open = root.is_open();
  let id = default_attribute(&attributes, "id", root.content_id());
  let (labelledby, describedby) = use_dialog_labels().content_attributes(&attributes);
  let layer = use_layer(open);
  let escape_layer = layer.clone();
  let on_escape = use_callback(move |()| {
    if root.is_open() && dismiss.escape_key && escape_layer.is_top() {
      root.set_open.call(false);
    }
  });
  let focus_scope =
    use_modal_focus_scope_with_escape(open, true, dismiss.escape_key.then_some(on_escape));

  rsx! {
    div {
      role: "dialog",
      id,
      class,
      "aria-labelledby": labelledby,
      "aria-describedby": describedby,
      hidden: !open,
      inert: (!open).then_some("true"),
      "aria-hidden": (!open).then_some("true"),
      tabindex: "-1",
      "aria-modal": "true",
      "data-side": "bottom",
      "data-state": if open { "open" } else { "closed" },
      "data-dxui-focus-scope": focus_scope,
      onkeydown: move |event| {
        // An overlay opened inside, such as a popover, takes its Escape first.
        if event.key() == Key::Escape && !event.is_composing() && dismiss.escape_key && root.is_open() && layer.is_top() {
          root.set_open.call(false);
        }
      },
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn DrawerHeader(#[props(default)] class: String, children: Element) -> Element {
  let class = drawer_header_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn DrawerFooter(#[props(default)] class: String, children: Element) -> Element {
  let class = drawer_footer_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn DrawerTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = drawer_title_class(&class);
  let id = use_dialog_label_part(DialogLabelPart::Title);

  rsx! {
    h2 {
      class,
      id,
      {children}
    }
  }
}

#[component]
pub fn DrawerDescription(#[props(default)] class: String, children: Element) -> Element {
  let class = drawer_description_class(&class);
  let id = use_dialog_label_part(DialogLabelPart::Description);

  rsx! {
    p {
      class,
      id,
      {children}
    }
  }
}

#[component]
pub fn DrawerClose(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  children: Element,
) -> Element {
  let root = use_drawer("DrawerClose");
  let class = drawer_close_class(use_density(), &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "data-drawer-close": "",
      onclick: move |_| root.set_open.call(false),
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
  fn ssr_root_links_the_trigger_to_the_content() {
    fn app() -> Element {
      rsx! {
        Drawer { default_open: true,
          DrawerTrigger { "Open" }
          DrawerContent { "Body" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"id="dxui-drawer-0-trigger""#), "{html}");
    assert!(html.contains(r#"aria-expanded="true" aria-controls="dxui-drawer-0-content""#));
    assert!(html.contains(r#"role="dialog" id="dxui-drawer-0-content""#), "{html}");
    assert!(!html.contains(" hidden"), "{html}");
  }

  #[test]
  fn ssr_part_outside_its_root_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        DrawerContent { "Body" }
      }
    }
    let html = render(app);

    assert!(html.contains("before"));
    assert!(!html.contains("Body"), "{html}");
  }

  #[test]
  fn drawer_content_class_appends_user_class() {
    let actual = drawer_content_class("flex overflow-hidden max-h-[70vh]");

    assert!(actual.contains(DRAWER_MOTION_CLASS));
    assert!(!actual.split_whitespace().any(|class| class == "grid"));
    assert!(!actual.contains("max-h-[85dvh]") && !actual.contains("overflow-auto"));
    assert!(actual.contains("bottom-0"));
    assert!(actual.ends_with("max-h-[70vh]"));
  }

  #[test]
  fn drawer_scrolls_inside_the_viewport_and_shows_panel_focus() {
    let panel = drawer_content_class("");
    assert!(panel.contains("max-h-[85dvh]") && panel.contains("overflow-auto"));
    assert!(panel.contains("focus-visible:-outline-offset-4"));
  }

  #[test]
  fn close_respects_footer_placement_density_and_overrides() {
    fn app() -> Element {
      rsx! {
        Drawer { default_open: true,
          DrawerContent {
            DrawerTitle { "Actions" }
            DrawerClose { "Close" }
            DrawerFooter {
              crate::DensityProvider { density: crate::UiDensity::Touch,
                DrawerClose { "Cancel" }
                DrawerClose { class: "min-w-8", disabled: true, "Disabled" }
              }
            }
          }
        }
      }
    }
    let html = render(app);
    let mut buttons = html.split("<button").skip(1);
    let close = buttons.next().unwrap();
    assert!(close.contains("min-h-8") && close.contains("min-w-8"), "{close}");
    assert!(close.contains("focus-visible:outline-hidden"));
    assert!(close.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
    let cancel = buttons.next().unwrap();
    assert!(!cancel.contains("absolute") && cancel.contains("min-h-11 min-w-11"));
    let custom = buttons.next().unwrap();
    assert!(custom.contains(" disabled") && custom.contains("min-w-8"));
    assert!(!custom.contains("min-w-11"));
  }

  #[test]
  fn drawer_uses_dialog_primitive_defaults() {
    let config = DialogPrimitiveConfig::controlled(true);

    assert!(config.open);
    assert!(config.dismiss.escape_key);
    assert!(!config.dismiss.outside_pointer);
    assert_eq!(config.focus_return, FocusReturn::Trigger);
  }
}
