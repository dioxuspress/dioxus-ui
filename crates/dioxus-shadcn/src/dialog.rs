//! Dialog: a modal window with a trigger, overlay, content, title, description, and
//! close button, whose root owns whether it is open.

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

const DIALOG_MOTION_CLASS: &str = "transition-[opacity,display] transition-discrete duration-[var(--dxui-duration,200ms)] ease-[var(--dxui-ease,ease-out)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none starting:opacity-0 data-[state=closed]:opacity-0 data-[state=closed]:duration-[var(--dxui-duration-fast,135ms)] data-[state=closed]:pointer-events-none";
const DIALOG_OVERLAY_BASE_CLASS: &str = "fixed inset-0 z-50 bg-black/50";
// Auto margins keep fixed descendants anchored to the viewport. Only a direct
// close button shares the first row. The remaining rows span the panel.
const DIALOG_CONTENT_BASE_CLASS: &str = "fixed inset-0 m-auto z-50 grid h-fit w-full max-w-lg max-h-[calc(100dvh-16px)] overflow-auto overscroll-contain scroll-py-6 wrap-anywhere gap-x-2 gap-y-4 has-[>[data-dialog-close]]:grid-cols-[minmax(0,1fr)_fit-content(40%)] [&>[data-dialog-close]]:[grid-area:1/2] has-[>[data-dialog-close]]:[&>:not(:first-child,[data-dialog-close])]:col-span-full rounded-[var(--dxui-radius-surface,calc(var(--radius)_-_2px))] border border-[color:var(--dxui-edge,var(--border))] bg-background p-[min(5%,1.5rem)] shadow-[shadow:var(--dxui-depth-surface,0_0_transparent),var(--shadow-lg)] focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]";
const DIALOG_TITLE_BASE_CLASS: &str =
  "self-center text-balance text-lg font-semibold leading-tight text-foreground";
const DIALOG_DESCRIPTION_BASE_CLASS: &str = "text-balance text-sm text-muted-foreground";
const DIALOG_CLOSE_BASE_CLASS: &str = "inline-flex min-h-8 min-w-8 items-center justify-center justify-self-end self-start text-foreground opacity-70 transition-opacity motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:opacity-100 focus-visible:opacity-100 focus-visible:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] disabled:pointer-events-none";

/// Classes for the overlay: the dimmed full-screen backdrop, then `class` merged over it.
pub fn dialog_overlay_class(class: &str) -> String {
  merge_classes(classes([Some(DIALOG_OVERLAY_BASE_CLASS), Some(DIALOG_MOTION_CLASS)]), class)
}

/// Classes for the content: the centered panel, then `class` merged over it.
pub fn dialog_content_class(class: &str) -> String {
  merge_classes(classes([Some(DIALOG_CONTENT_BASE_CLASS), Some(DIALOG_MOTION_CLASS)]), class)
}

fn dialog_title_class(class: &str) -> String {
  merge_classes(classes([Some(DIALOG_TITLE_BASE_CLASS)]), class)
}

fn dialog_description_class(class: &str) -> String {
  merge_classes(classes([Some(DIALOG_DESCRIPTION_BASE_CLASS)]), class)
}

fn dialog_close_class(density: UiDensity, class: &str) -> String {
  let radius =
    if density == UiDensity::Touch { "rounded-[min(var(--radius-sm),2px)]" } else { "rounded-sm" };
  merge_classes(
    classes([Some(DIALOG_CLOSE_BASE_CLASS), Some(radius)]),
    &with_density(density_control_class(density), class),
  )
}

/// What a `Dialog` shares with its parts.
#[derive(Clone, Copy)]
struct DialogContext(OverlayRoot);

fn use_dialog(part: &str) -> OverlayRoot {
  use_root_context::<DialogContext>(part, "Dialog").0
}

/// The root of a dialog: it owns whether the dialog is open. Pass `open` to
/// control it, or `default_open` to start it; `on_open_change` hears every
/// change the user makes either way.
#[component]
pub fn Dialog(
  #[props(default)] open: ReadSignal<Option<bool>>,
  #[props(default)] default_open: bool,
  #[props(default)] on_open_change: Option<EventHandler<bool>>,
  children: Element,
) -> Element {
  let root = use_overlay_root("dialog", open, default_open, on_open_change);
  use_context_provider(|| DialogContext(root));

  rsx! { {children} }
}

/// A button that opens the dialog. Style it with `class`, such as
/// `button_class(..)`.
#[component]
pub fn DialogTrigger(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_dialog("DialogTrigger");
  overlay_trigger(root, "dialog", class, disabled, attributes, children)
}

/// Backdrop that closes the dialog on click when `dismiss.outside_pointer` is
/// set.
#[component]
pub fn DialogOverlay(
  #[props(default)] class: String,
  #[props(default = DismissBehavior::dialog_default())] dismiss: DismissBehavior,
) -> Element {
  let root = use_dialog("DialogOverlay");
  let class = dialog_overlay_class(&class);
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

/// Modal content that takes focus on open, keeps Tab inside, restores focus on
/// close, and closes on Escape when `dismiss.escape_key` is set.
#[component]
pub fn DialogContent(
  #[props(default)] class: String,
  #[props(default = DismissBehavior::dialog_default())] dismiss: DismissBehavior,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_dialog("DialogContent");
  let class = dialog_content_class(&class);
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
pub fn DialogTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = dialog_title_class(&class);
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
pub fn DialogDescription(#[props(default)] class: String, children: Element) -> Element {
  let class = dialog_description_class(&class);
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
pub fn DialogClose(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  children: Element,
) -> Element {
  let root = use_dialog("DialogClose");
  let class = dialog_close_class(use_density(), &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "data-dialog-close": "",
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
  fn ssr_dialog_links_the_trigger_to_the_content() {
    fn app() -> Element {
      rsx! {
        Dialog { default_open: true,
          DialogTrigger { class: "btn", "Open" }
          DialogOverlay {}
          DialogContent {
            DialogTitle { "Rename" }
            DialogClose { "Close" }
          }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(
      r#"type="button" id="dxui-dialog-0-trigger" class="btn" aria-haspopup="dialog" aria-expanded="true" aria-controls="dxui-dialog-0-content" data-state="open""#
    ), "{html}");
    assert!(html.contains(r#"role="dialog" id="dxui-dialog-0-content""#), "{html}");
    assert!(!html.contains(" hidden"), "{html}");
    assert!(!html.contains(" inert"), "{html}");
  }

  #[test]
  fn ssr_controlled_open_wins_over_the_default() {
    fn app() -> Element {
      rsx! {
        Dialog { open: false, default_open: true,
          DialogTrigger { "Open" }
          DialogOverlay {}
          DialogContent { "Body" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"aria-expanded="false""#), "{html}");
    assert!(html.contains(r#"role="dialog" id="dxui-dialog-0-content" class=""#));
    assert_eq!(html.matches(" hidden").count(), 2, "{html}");
    assert_eq!(html.matches(" inert").count(), 2, "{html}");
  }

  #[test]
  fn ssr_dialog_part_outside_its_root_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        DialogContent { "Body" }
      }
    }
    let html = render(app);

    assert!(html.contains("before"));
    assert!(!html.contains("Body"), "{html}");
  }

  #[test]
  fn dialog_content_class_appends_user_class() {
    let actual = dialog_content_class("max-w-xl");

    assert!(!actual.contains("max-w-lg"));
    assert!(actual.contains("inset-0 m-auto"));
    assert!(actual.contains(DIALOG_MOTION_CLASS));
    assert!(actual.ends_with("max-w-xl"));
  }

  #[test]
  fn close_keeps_keyboard_focus_visible_and_accepts_custom_headers() {
    let close = dialog_close_class(UiDensity::Comfortable, "");
    for token in [
      "min-h-8",
      "min-w-8",
      "focus-visible:opacity-100",
      "focus-visible:transition-none",
      "focus-visible:outline-hidden",
      "focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]",
    ] {
      assert!(close.split_whitespace().any(|class| class == token), "{close}");
    }
    let custom =
      dialog_close_class(UiDensity::Touch, "static min-h-11 min-w-11 focus-visible:ring-inset");
    assert!(!custom.contains("min-h-8") && !custom.contains("min-w-8"));
    assert!(custom.ends_with("static min-h-11 min-w-11 focus-visible:ring-inset"));
  }

  #[test]
  fn dialog_scrolls_without_repositioning_nested_fixed_layers() {
    let panel = dialog_content_class("");
    assert!(panel.contains("max-h-[calc(100dvh-16px)]"));
    assert!(panel.contains("overflow-auto"));
    assert!(panel.contains("focus-visible:-outline-offset-4"));
    assert!(!panel.contains("translate"));
    let custom = dialog_content_class("max-h-full overflow-hidden");
    assert!(!custom.contains("100dvh") && !custom.contains("overflow-auto"));
  }

  #[test]
  fn dialog_primitive_config_is_reexported() {
    let config = DialogPrimitiveConfig::controlled(true);

    assert!(config.open);
  }
}
