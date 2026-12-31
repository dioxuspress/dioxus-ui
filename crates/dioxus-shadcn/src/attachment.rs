//! Attachment: file preview rows and cards with a title, description, and actions, for
//! message or upload interfaces. Upload transport and object URLs stay app-owned.

use crate::density::{density_control_class, density_hit_area_class, use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};

/// Where the file is in its upload; tints the attachment's border and background.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentState {
  /// Not uploading; plain border and background.
  #[default]
  Idle,
  /// Upload in progress.
  Uploading,
  /// Uploaded and being processed.
  Processing,
  /// The upload or processing failed.
  Error,
  /// Uploaded and ready.
  Done,
}

/// How tall the attachment is and how large its text is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentSize {
  /// The standard height.
  #[default]
  Default,
  /// A shorter row.
  Sm,
  /// The shortest row, with extra-small text.
  Xs,
}

/// How the media, content, and actions are arranged.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentOrientation {
  /// In a row, for lists.
  #[default]
  Horizontal,
  /// Stacked, for cards.
  Vertical,
}

/// What the media slot holds, which sets its size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentMediaVariant {
  /// A small square icon.
  #[default]
  Icon,
  /// A larger image thumbnail that fills the slot.
  Image,
}

const ATTACHMENT_BASE_CLASS: &str = "group flex min-w-0 rounded-md border text-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
const ATTACHMENT_HORIZONTAL_CLASS: &str = "items-center gap-3 p-3";
const ATTACHMENT_VERTICAL_CLASS: &str = "flex-col gap-3 p-3";
const ATTACHMENT_SIZE_DEFAULT_CLASS: &str = "min-h-16 text-sm";
const ATTACHMENT_SIZE_SM_CLASS: &str = "min-h-12 text-sm";
const ATTACHMENT_SIZE_XS_CLASS: &str = "min-h-10 text-xs";
const ATTACHMENT_UPLOADING_CLASS: &str = "border-info/30 bg-info/10";
const ATTACHMENT_PROCESSING_CLASS: &str = "border-border bg-muted";
const ATTACHMENT_ERROR_CLASS: &str = "border-destructive/30 bg-destructive/10";
const ATTACHMENT_DONE_CLASS: &str = "border-success/30 bg-success/10";
const ATTACHMENT_GROUP_BASE_CLASS: &str = "flex gap-2 overflow-x-auto";
const ATTACHMENT_MEDIA_BASE_CLASS: &str = "flex shrink-0 items-center justify-center overflow-hidden rounded-md border border-border bg-muted text-muted-foreground";
const ATTACHMENT_MEDIA_ICON_CLASS: &str = "h-10 w-10";
const ATTACHMENT_MEDIA_IMAGE_CLASS: &str =
  "h-14 w-14 [&>img]:h-full [&>img]:w-full [&>img]:object-cover";
const ATTACHMENT_CONTENT_BASE_CLASS: &str = "grid min-w-0 flex-1 gap-1";
const ATTACHMENT_TITLE_BASE_CLASS: &str = "truncate font-medium text-foreground";
const ATTACHMENT_DESCRIPTION_BASE_CLASS: &str = "line-clamp-2 text-xs text-foreground";
const ATTACHMENT_ACTIONS_BASE_CLASS: &str = "flex shrink-0 items-center gap-1";
const ATTACHMENT_BUTTON_CLASS: &str = "inline-flex items-center justify-center rounded-md font-medium transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--foreground))] disabled:pointer-events-none disabled:opacity-50";
const ATTACHMENT_ACTION_CLASS: &str = "h-8 min-w-8 px-2 text-xs text-foreground hover:bg-accent";
const ATTACHMENT_TRIGGER_CLASS: &str = "min-h-10 gap-2 border border-dashed border-input bg-background px-3 py-2 text-sm text-muted-foreground hover:bg-muted";

impl AttachmentState {
  /// The state's border and background classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Idle => "border-border bg-background",
      Self::Uploading => ATTACHMENT_UPLOADING_CLASS,
      Self::Processing => ATTACHMENT_PROCESSING_CLASS,
      Self::Error => ATTACHMENT_ERROR_CLASS,
      Self::Done => ATTACHMENT_DONE_CLASS,
    }
  }

  /// The value for the attachment's `data-state` attribute.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Idle => "idle",
      Self::Uploading => "uploading",
      Self::Processing => "processing",
      Self::Error => "error",
      Self::Done => "done",
    }
  }
}

impl AttachmentSize {
  /// The size's minimum height and text size classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Default => ATTACHMENT_SIZE_DEFAULT_CLASS,
      Self::Sm => ATTACHMENT_SIZE_SM_CLASS,
      Self::Xs => ATTACHMENT_SIZE_XS_CLASS,
    }
  }

  /// The value for the attachment's `data-size` attribute.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Default => "default",
      Self::Sm => "sm",
      Self::Xs => "xs",
    }
  }
}

impl AttachmentOrientation {
  /// The orientation's layout classes.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Horizontal => ATTACHMENT_HORIZONTAL_CLASS,
      Self::Vertical => ATTACHMENT_VERTICAL_CLASS,
    }
  }

  /// The value for the attachment's `data-orientation` attribute.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Horizontal => "horizontal",
      Self::Vertical => "vertical",
    }
  }
}

impl AttachmentMediaVariant {
  /// The variant's size classes for the media slot.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Icon => ATTACHMENT_MEDIA_ICON_CLASS,
      Self::Image => ATTACHMENT_MEDIA_IMAGE_CLASS,
    }
  }

  /// The value for the media slot's `data-variant` attribute.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Icon => "icon",
      Self::Image => "image",
    }
  }
}

/// Classes for the attachment: base classes, then orientation, size, and state, with `class`
/// merged over them.
pub fn attachment_class(
  state: AttachmentState,
  size: AttachmentSize,
  orientation: AttachmentOrientation,
  class: &str,
) -> String {
  merge_classes(
    classes([
      Some(ATTACHMENT_BASE_CLASS),
      Some(orientation.class()),
      Some(size.class()),
      Some(state.class()),
    ]),
    class,
  )
}

/// Classes for the row of attachments, which scrolls sideways when it overflows.
pub fn attachment_group_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_GROUP_BASE_CLASS)]), class)
}

/// Classes for the media slot: base classes and the variant's size, with `class` merged over them.
pub fn attachment_media_class(variant: AttachmentMediaVariant, class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_MEDIA_BASE_CLASS), Some(variant.class())]), class)
}

/// Classes for the column that holds the title and description.
pub fn attachment_content_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_CONTENT_BASE_CLASS)]), class)
}

/// Classes for the file name, truncated to one line.
pub fn attachment_title_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_TITLE_BASE_CLASS)]), class)
}

/// Classes for the description, clamped to two lines.
pub fn attachment_description_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_DESCRIPTION_BASE_CLASS)]), class)
}

/// Classes for the row that holds the action buttons.
pub fn attachment_actions_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_ACTIONS_BASE_CLASS)]), class)
}

/// Classes for the small action button, such as remove or retry.
pub fn attachment_action_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_BUTTON_CLASS), Some(ATTACHMENT_ACTION_CLASS)]), class)
}

/// Classes for the dashed button that adds a file.
pub fn attachment_trigger_class(class: &str) -> String {
  merge_classes(classes([Some(ATTACHMENT_BUTTON_CLASS), Some(ATTACHMENT_TRIGGER_CLASS)]), class)
}

#[component]
pub fn Attachment(
  #[props(default)] state: AttachmentState,
  #[props(default)] size: AttachmentSize,
  #[props(default)] orientation: AttachmentOrientation,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = attachment_class(state, size, orientation, &class);

  rsx! {
    div {
      class,
      "data-state": state.attribute(),
      "data-size": size.attribute(),
      "data-orientation": orientation.attribute(),
      {children}
    }
  }
}

#[component]
pub fn AttachmentGroup(#[props(default)] class: String, children: Element) -> Element {
  let class = attachment_group_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn AttachmentMedia(
  #[props(default)] variant: AttachmentMediaVariant,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = attachment_media_class(variant, &class);

  rsx! {
    div {
      class,
      "data-variant": variant.attribute(),
      {children}
    }
  }
}

#[component]
pub fn AttachmentContent(#[props(default)] class: String, children: Element) -> Element {
  let class = attachment_content_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn AttachmentTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = attachment_title_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn AttachmentDescription(#[props(default)] class: String, children: Element) -> Element {
  let class = attachment_description_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn AttachmentActions(#[props(default)] class: String, children: Element) -> Element {
  let class = attachment_actions_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn AttachmentAction(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  // Rounded corners can cut into the 44 px Touch target. Keep the hit box inside the row.
  let touch = if use_density() == UiDensity::Touch {
    "relative min-h-11 min-w-11 after:absolute after:inset-0"
  } else {
    ""
  };
  let class = attachment_action_class(&with_density(touch, &class));

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn AttachmentTrigger(
  #[props(default)] class: String,
  #[props(default)] disabled: bool,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let density = use_density();
  // A centered target includes the trigger's border at the rounded corners.
  let touch =
    classes([Some(density_control_class(density)), Some(density_hit_area_class(density))]);
  let class = attachment_trigger_class(&merge_classes(touch, &class));

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      ..attributes,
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
  fn text_on_tinted_rows_uses_foreground_unless_overridden() {
    for classes in [attachment_description_class, attachment_action_class] {
      assert!(classes("").split_whitespace().any(|part| part == "text-foreground"));
      let custom = classes("text-primary");
      assert!(custom.contains("text-primary"));
      assert!(!custom.contains("text-foreground"));
    }
  }

  #[test]
  fn touch_action_covers_its_rounded_corners_without_growing_the_row() {
    fn app() -> Element {
      rsx! {
        AttachmentAction { "Remove" }
        crate::DensityProvider { density: crate::UiDensity::Touch,
          AttachmentAction { "移除" }
          AttachmentAction { class: "min-w-16 after:hidden", "Clear" }
        }
      }
    }
    let html = render(app);
    let buttons: Vec<_> = html.split("<button ").skip(1).collect();
    assert_eq!(buttons.len(), 3);
    assert!(!buttons[0].contains("after:"));
    for part in ["min-h-11", "min-w-11", "relative", "after:absolute", "after:inset-0"] {
      assert!(buttons[1].contains(part), "missing {part}");
    }
    assert!(buttons[2].contains("min-w-16") && buttons[2].contains("after:hidden"));
    assert!(!buttons[2].contains("min-w-11"));
  }

  #[test]
  fn ssr_action_and_trigger_render_passed_attributes() {
    fn app() -> Element {
      rsx! {
        AttachmentAction { "aria-label": "Remove report.pdf", "Remove" }
        AttachmentTrigger { id: "attach", "Attach" }
      }
    }
    let html = render(app);

    assert!(html.contains(r#"aria-label="Remove report.pdf""#));
    assert!(html.contains(r#"id="attach""#));
  }

  #[test]
  fn attachment_class_reflects_state_size_and_orientation() {
    let actual = attachment_class(
      AttachmentState::Error,
      AttachmentSize::Sm,
      AttachmentOrientation::Vertical,
      "max-w-sm",
    );

    assert!(actual.contains(ATTACHMENT_BASE_CLASS));
    assert!(actual.contains(ATTACHMENT_ERROR_CLASS));
    assert!(actual.contains(ATTACHMENT_SIZE_SM_CLASS));
    assert!(actual.contains(ATTACHMENT_VERTICAL_CLASS));
    assert!(actual.ends_with("max-w-sm"));
  }

  #[test]
  fn attachment_media_class_reflects_variant() {
    let actual = attachment_media_class(AttachmentMediaVariant::Image, "rounded-none");

    assert_eq!(
      actual,
      "flex shrink-0 items-center justify-center overflow-hidden border border-border bg-muted text-muted-foreground h-14 w-14 [&>img]:h-full [&>img]:w-full [&>img]:object-cover rounded-none"
    );
    assert!(actual.contains(ATTACHMENT_MEDIA_IMAGE_CLASS));
    assert!(actual.ends_with("rounded-none"));
  }

  #[test]
  fn maps_attachment_attributes() {
    assert_eq!(AttachmentState::Uploading.attribute(), "uploading");
    assert_eq!(AttachmentSize::Xs.attribute(), "xs");
    assert_eq!(AttachmentOrientation::Horizontal.attribute(), "horizontal");
    assert_eq!(AttachmentMediaVariant::Icon.attribute(), "icon");
  }

  #[test]
  fn action_and_trigger_keep_focus_styles_and_respect_overrides() {
    for classes in [attachment_action_class, attachment_trigger_class] {
      let default = classes("");
      assert!(default.contains("focus-visible:outline-hidden"));
      assert!(default.contains("focus-visible:ring-2"));
      assert!(default.contains("var(--dxui-focus,var(--foreground))"));
      let custom = classes("focus-visible:ring-ring w-full");
      assert!(custom.contains("focus-visible:ring-ring") && custom.ends_with("w-full"));
      assert!(!custom.contains("--dxui-focus"));
    }
    assert!(attachment_action_class("").contains("h-8"));
    assert!(attachment_trigger_class("").contains("min-h-10"));
  }
}
