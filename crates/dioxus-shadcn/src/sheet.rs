//! Sheet: a modal panel attached to an edge of the screen, for settings,
//! secondary forms, and contextual workflows.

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

/// The screen edge a sheet attaches to.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SheetSide {
  /// Spans the top edge, as tall as its content.
  Top,
  /// Full height on the right, three quarters wide up to a small maximum.
  #[default]
  Right,
  /// Spans the bottom edge, as tall as its content.
  Bottom,
  /// Full height on the left, three quarters wide up to a small maximum.
  Left,
}

impl SheetSide {
  /// The position, size, and inner border for this edge.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Top => "inset-x-0 top-0 h-auto border-b",
      Self::Right => "inset-y-0 right-0 h-full w-3/4 border-l sm:max-w-sm",
      Self::Bottom => "inset-x-0 bottom-0 h-auto border-t",
      Self::Left => "inset-y-0 left-0 h-full w-3/4 border-r sm:max-w-sm",
    }
  }

  /// The value for the content's `data-side` attribute.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Top => "top",
      Self::Right => "right",
      Self::Bottom => "bottom",
      Self::Left => "left",
    }
  }

  /// The position, size, and inner border for this edge at an explicit [`SheetSize`].
  pub const fn class_for_size(self, size: SheetSize) -> &'static str {
    match (self, size) {
      (Self::Top, SheetSize::Full) => "inset-x-0 top-0 h-full border-b",
      (Self::Top, _) => "inset-x-0 top-0 h-auto border-b",
      (Self::Bottom, SheetSize::Full) => "inset-x-0 bottom-0 h-full border-t",
      (Self::Bottom, _) => "inset-x-0 bottom-0 h-auto border-t",
      (Self::Right, SheetSize::Sm) => "inset-y-0 right-0 h-full w-3/4 border-l sm:max-w-sm",
      (Self::Right, SheetSize::Md) => "inset-y-0 right-0 h-full w-full border-l sm:max-w-lg",
      (Self::Right, SheetSize::Lg) => "inset-y-0 right-0 h-full w-full border-l sm:max-w-2xl",
      (Self::Right, SheetSize::Xl) => "inset-y-0 right-0 h-full w-full border-l sm:max-w-4xl",
      (Self::Right, SheetSize::Full) => "inset-y-0 right-0 h-full w-full max-w-none border-l",
      (Self::Left, SheetSize::Sm) => "inset-y-0 left-0 h-full w-3/4 border-r sm:max-w-sm",
      (Self::Left, SheetSize::Md) => "inset-y-0 left-0 h-full w-full border-r sm:max-w-lg",
      (Self::Left, SheetSize::Lg) => "inset-y-0 left-0 h-full w-full border-r sm:max-w-2xl",
      (Self::Left, SheetSize::Xl) => "inset-y-0 left-0 h-full w-full border-r sm:max-w-4xl",
      (Self::Left, SheetSize::Full) => "inset-y-0 left-0 h-full w-full max-w-none border-r",
    }
  }
}

/// Width preset for a side [`SheetContent`] (or full-height expansion for top/bottom).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SheetSize {
  /// Compact drawer (`sm:max-w-sm`, default).
  #[default]
  Sm,
  /// Medium drawer (`sm:max-w-lg`).
  Md,
  /// Wide drawer (`sm:max-w-2xl`).
  Lg,
  /// Extra-wide drawer (`sm:max-w-4xl`), suited for configuration and inspector panels.
  Xl,
  /// Full-viewport panel (`max-w-none`), suited for expanded focus workflows.
  Full,
}

impl SheetSize {
  /// The value for the content's `data-size` attribute.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Sm => "sm",
      Self::Md => "md",
      Self::Lg => "lg",
      Self::Xl => "xl",
      Self::Full => "full",
    }
  }
}

const SHEET_MOTION_CLASS: &str = "transition-[opacity,display] transition-discrete duration-[var(--dxui-duration,200ms)] ease-[var(--dxui-ease,ease-out)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none starting:opacity-0 data-[state=closed]:opacity-0 data-[state=closed]:duration-[var(--dxui-duration-fast,135ms)] data-[state=closed]:pointer-events-none";
const SHEET_OVERLAY_BASE_CLASS: &str = "fixed inset-0 z-50 bg-black/50";
// A direct Close shares the first row with the heading in either writing
// direction. Leave nested buttons in their caller's layout. The padding
// keeps controls clear of the 17 px overlay scrollbar in WebKit.
const SHEET_CONTENT_BASE_CLASS: &str = "fixed z-50 max-h-dvh overflow-auto overscroll-contain scroll-py-6 wrap-anywhere content-start gap-x-[8px] gap-y-4 has-[>[data-sheet-close]]:[&>h2]:self-center [:where(&:has(>[data-sheet-close]))]:grid has-[>[data-sheet-close]]:grid-cols-[minmax(0,1fr)_fit-content(40%)] [&>[data-sheet-close]]:[grid-area:1/2] has-[>[data-sheet-close]]:[&>:not(:first-child,[data-sheet-close])]:col-span-full border-[color:var(--dxui-edge,var(--border))] bg-background p-[clamp(20px,5%,1.5rem)] shadow-[shadow:var(--dxui-depth-surface,0_0_transparent),var(--shadow-lg)] focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]";
const SHEET_HEADER_BASE_CLASS: &str = "flex flex-col gap-2 text-start";
const SHEET_FOOTER_BASE_CLASS: &str = "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
const SHEET_TITLE_BASE_CLASS: &str =
  "text-balance text-lg font-semibold leading-tight text-foreground";
const SHEET_DESCRIPTION_BASE_CLASS: &str = "text-balance text-sm text-muted-foreground";
const SHEET_CLOSE_BASE_CLASS: &str = "inline-flex min-h-8 min-w-8 items-center justify-center justify-self-end self-start text-foreground opacity-70 transition-opacity duration-[var(--dxui-duration-fast,135ms)] motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:opacity-100 focus-visible:opacity-100 focus-visible:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] disabled:pointer-events-none";

/// Classes for the backdrop behind the sheet: base classes with `class` merged over
/// them.
pub fn sheet_overlay_class(class: &str) -> String {
  merge_classes(classes([Some(SHEET_OVERLAY_BASE_CLASS), Some(SHEET_MOTION_CLASS)]), class)
}

/// Classes for the panel: base classes, the side's position and size, then `class`
/// merged over them.
pub fn sheet_content_class(side: SheetSide, class: &str) -> String {
  merge_classes(
    classes([Some(SHEET_CONTENT_BASE_CLASS), Some(SHEET_MOTION_CLASS), Some(side.class())]),
    class,
  )
}

/// Classes for the panel with an explicit [`SheetSize`]: base classes, the
/// side's sized geometry, then `class` merged over them.
pub fn sheet_content_sized_class(side: SheetSide, size: SheetSize, class: &str) -> String {
  merge_classes(
    classes([
      Some(SHEET_CONTENT_BASE_CLASS),
      Some(SHEET_MOTION_CLASS),
      Some(side.class_for_size(size)),
    ]),
    class,
  )
}

fn sheet_header_class(class: &str) -> String {
  merge_classes(classes([Some(SHEET_HEADER_BASE_CLASS)]), class)
}

fn sheet_footer_class(class: &str) -> String {
  merge_classes(classes([Some(SHEET_FOOTER_BASE_CLASS)]), class)
}

fn sheet_title_class(class: &str) -> String {
  merge_classes(classes([Some(SHEET_TITLE_BASE_CLASS)]), class)
}

fn sheet_description_class(class: &str) -> String {
  merge_classes(classes([Some(SHEET_DESCRIPTION_BASE_CLASS)]), class)
}

fn sheet_close_class(density: UiDensity, class: &str) -> String {
  let radius =
    if density == UiDensity::Touch { "rounded-[min(var(--radius-sm),2px)]" } else { "rounded-sm" };
  merge_classes(
    classes([Some(SHEET_CLOSE_BASE_CLASS), Some(radius)]),
    &with_density(density_control_class(density), class),
  )
}

/// What a `Sheet` shares with its parts.
#[derive(Clone, Copy)]
struct SheetContext(OverlayRoot);

fn use_sheet(part: &str) -> OverlayRoot {
  use_root_context::<SheetContext>(part, "Sheet").0
}

/// The root of a sheet: it owns whether it is open. Pass `open` to control
/// it, or `default_open` to start it; `on_open_change` hears every change the
/// user makes either way.
#[component]
pub fn Sheet(
  #[props(default)] open: ReadSignal<Option<bool>>,
  #[props(default)] default_open: bool,
  #[props(default)] on_open_change: Option<EventHandler<bool>>,
  children: Element,
) -> Element {
  let root = use_overlay_root("sheet", open, default_open, on_open_change);
  use_context_provider(|| SheetContext(root));

  rsx! { {children} }
}

/// A button that opens a sheet. Style it with `class`, such as
/// `button_class(..)`.
#[component]
pub fn SheetTrigger(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_sheet("SheetTrigger");
  overlay_trigger(root, "dialog", class, disabled, attributes, children)
}

#[component]
pub fn SheetOverlay(
  #[props(default)] class: String,
  #[props(default = DismissBehavior::dialog_default())] dismiss: DismissBehavior,
) -> Element {
  let root = use_sheet("SheetOverlay");
  let class = sheet_overlay_class(&class);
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
pub fn SheetContent(
  #[props(default)] side: SheetSide,
  #[props(default)] size: SheetSize,
  #[props(default)] class: String,
  #[props(default = DismissBehavior::dialog_default())] dismiss: DismissBehavior,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let root = use_sheet("SheetContent");
  let class = if size == SheetSize::Sm {
    sheet_content_class(side, &class)
  } else {
    sheet_content_sized_class(side, size, &class)
  };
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
      "data-side": side.attribute(),
      "data-size": size.attribute(),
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
pub fn SheetHeader(#[props(default)] class: String, children: Element) -> Element {
  let class = sheet_header_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn SheetFooter(#[props(default)] class: String, children: Element) -> Element {
  let class = sheet_footer_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn SheetTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = sheet_title_class(&class);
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
pub fn SheetDescription(#[props(default)] class: String, children: Element) -> Element {
  let class = sheet_description_class(&class);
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
pub fn SheetClose(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  children: Element,
) -> Element {
  let root = use_sheet("SheetClose");
  let class = sheet_close_class(use_density(), &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "data-sheet-close": "",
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
        Sheet { default_open: true,
          SheetTrigger { "Open" }
          SheetContent { "Body" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"id="dxui-sheet-0-trigger""#), "{html}");
    assert!(html.contains(r#"aria-expanded="true" aria-controls="dxui-sheet-0-content""#));
    assert!(html.contains(r#"role="dialog" id="dxui-sheet-0-content""#), "{html}");
    assert!(!html.contains(" hidden"), "{html}");
  }

  #[test]
  fn ssr_part_outside_its_root_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        SheetContent { "Body" }
      }
    }
    let html = render(app);

    assert!(html.contains("before"));
    assert!(!html.contains("Body"), "{html}");
  }

  #[test]
  fn sheet_content_class_includes_side_and_user_class() {
    let actual = sheet_content_class(SheetSide::Left, "w-80");

    assert!(actual.contains(SHEET_CONTENT_BASE_CLASS));
    assert!(actual.contains(SHEET_MOTION_CLASS));
    assert!(!actual.contains("w-3/4"));
    assert!(actual.contains("inset-y-0 left-0 h-full border-r"));
    assert!(actual.ends_with("w-80"));
  }

  #[test]
  fn close_keeps_focus_visible_and_respects_overrides() {
    fn app() -> Element {
      rsx! {
        Sheet { default_open: true,
          SheetContent {
            SheetTitle { "Filters" }
            SheetClose { "Close" }
            SheetFooter {
              SheetClose { class: "min-h-11 min-w-11", disabled: true, "Cancel" }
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
    assert!(close.contains("focus-visible:opacity-100"));
    assert!(close.contains("focus-visible:ring-[color:var(--dxui-focus,var(--foreground))]"));
    let cancel = buttons.next().unwrap();
    assert!(cancel.contains(" disabled") && cancel.contains("min-h-11 min-w-11"));
    assert!(!cancel.contains("min-h-8") && !cancel.contains("min-w-8"));
  }

  #[test]
  fn all_sides_scroll_inside_the_viewport_and_keep_the_panel_outline_inside() {
    for side in [SheetSide::Top, SheetSide::Bottom, SheetSide::Left, SheetSide::Right] {
      let panel = sheet_content_class(side, "");
      assert!(panel.contains("max-h-dvh") && panel.contains("overflow-auto"));
      assert!(panel.contains("focus-visible:-outline-offset-4"));
      let custom = sheet_content_sized_class(side, SheetSize::Full, "max-h-full overflow-hidden");
      assert!(!custom.contains("max-h-dvh") && !custom.contains("overflow-auto"));
    }
  }

  #[test]
  fn sheet_side_attribute_matches_side() {
    assert_eq!(SheetSide::Top.attribute(), "top");
    assert_eq!(SheetSide::Right.attribute(), "right");
    assert_eq!(SheetSide::Bottom.attribute(), "bottom");
    assert_eq!(SheetSide::Left.attribute(), "left");
  }

  #[test]
  fn sheet_uses_dialog_primitive_defaults() {
    let config = DialogPrimitiveConfig::controlled(true);

    assert!(config.open);
    assert!(config.dismiss.escape_key);
    assert!(!config.dismiss.outside_pointer);
    assert_eq!(config.focus_return, FocusReturn::Trigger);
  }

  #[test]
  fn sheet_content_sized_class_applies_size_presets() {
    let xl = sheet_content_sized_class(SheetSide::Right, SheetSize::Xl, "");
    let full = sheet_content_sized_class(SheetSide::Right, SheetSize::Full, "p-0");
    let top_full = sheet_content_sized_class(SheetSide::Top, SheetSize::Full, "");

    assert!(xl.contains("sm:max-w-4xl"));
    assert!(!xl.contains("sm:max-w-sm"));
    assert!(full.contains("max-w-none"));
    assert!(full.ends_with("p-0"));
    assert!(top_full.contains("h-full"));
    assert_eq!(SheetSize::Xl.attribute(), "xl");
    assert_eq!(SheetSize::Full.attribute(), "full");
  }
}
