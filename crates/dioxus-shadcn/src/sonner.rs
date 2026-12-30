//! Sonner: toast notifications that dismiss themselves after a countdown, which
//! pauses on hover and focus, plus pure helpers for the toast queue.

use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  ToastDismissReason as SonnerDismissReason, ToastItem as SonnerItem,
  ToastPlacement as SonnerPlacement, ToastQueue as SonnerQueue, ToastVariant as SonnerVariant,
  toast_dismiss_reason_attribute as sonner_dismiss_reason_attribute,
  toast_is_expired as sonner_is_expired, toast_queue_dismiss as sonner_queue_dismiss,
  toast_queue_push as sonner_queue_push,
};
use dioxus_shadcn_primitives::{
  toast_placement_attribute as sonner_placement_attribute,
  toast_variant_attribute as sonner_variant_attribute,
};

use crate::default_attribute::default_attribute;
use crate::density::{density_control_class, density_hit_area_class, use_density};
use crate::dismiss_timer::use_dismiss_timer;

const SONNER_VIEWPORT_BASE_CLASS: &str = "pointer-events-none fixed z-50 flex max-h-dvh w-full flex-col gap-2 overflow-y-auto overscroll-contain p-[min(5%,1rem)] sm:max-w-sm";
const SONNER_TOAST_BASE_CLASS: &str = "pointer-events-auto relative flex w-full shrink-0 flex-wrap items-start gap-3 rounded-md border p-[min(5%,1rem)] shadow-lg transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
const SONNER_ICON_BASE_CLASS: &str = "mt-0.5 h-2.5 w-2.5 rounded-full";
const SONNER_CONTENT_BASE_CLASS: &str =
  "grid min-w-0 grow basis-[min(9rem,70%)] gap-1 wrap-anywhere";
const SONNER_TITLE_BASE_CLASS: &str = "text-sm font-semibold leading-none tracking-normal";
const SONNER_DESCRIPTION_BASE_CLASS: &str = "text-sm";
const SONNER_BUTTON_BASE_CLASS: &str = "inline-flex items-center justify-center rounded-md transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--popover-foreground))] disabled:pointer-events-none disabled:opacity-50";
const SONNER_ACTION_CLASS: &str = "max-w-full border border-border bg-transparent px-3 py-[calc(0.375rem-1px)] text-sm wrap-anywhere font-medium";
const SONNER_CLOSE_CLASS: &str = "h-7 w-7 text-muted-foreground hover:text-accent-foreground";

fn sonner_viewport_class(placement: SonnerPlacement, class: &str) -> String {
  let placement_class = match placement {
    SonnerPlacement::TopLeft => "left-0 top-0 sm:left-0",
    SonnerPlacement::TopCenter => "left-0 top-0 sm:left-1/2 sm:-translate-x-1/2",
    SonnerPlacement::TopRight => "right-0 top-0 sm:right-0",
    SonnerPlacement::BottomLeft => "bottom-0 left-0 sm:left-0",
    SonnerPlacement::BottomCenter => "bottom-0 left-0 sm:left-1/2 sm:-translate-x-1/2",
    SonnerPlacement::BottomRight => "bottom-0 right-0 sm:right-0",
  };

  merge_classes(classes([Some(SONNER_VIEWPORT_BASE_CLASS), Some(placement_class)]), class)
}

fn sonner_toast_class(variant: SonnerVariant, class: &str) -> String {
  let variant_class = match variant {
    SonnerVariant::Default => "border-border bg-popover text-popover-foreground",
    SonnerVariant::Success => "border-success/50 bg-popover text-popover-foreground",
    SonnerVariant::Info => "border-info/50 bg-popover text-popover-foreground",
    SonnerVariant::Warning => "border-warning/50 bg-popover text-popover-foreground",
    SonnerVariant::Error => "border-destructive/50 bg-popover text-popover-foreground",
    SonnerVariant::Loading => "border-border bg-popover text-popover-foreground",
  };

  merge_classes(classes([Some(SONNER_TOAST_BASE_CLASS), Some(variant_class)]), class)
}

fn sonner_icon_class(variant: SonnerVariant, class: &str) -> String {
  let variant_class = match variant {
    SonnerVariant::Default => "bg-muted-foreground",
    SonnerVariant::Success => "bg-success",
    SonnerVariant::Info => "bg-info",
    SonnerVariant::Warning => "bg-warning",
    SonnerVariant::Error => "bg-destructive",
    SonnerVariant::Loading => {
      "bg-muted-foreground animate-pulse motion-reduce:animate-none in-[[data-dxui-motion=off]]:animate-none"
    }
  };

  merge_classes(classes([Some(SONNER_ICON_BASE_CLASS), Some(variant_class)]), class)
}

fn sonner_content_class(class: &str) -> String {
  merge_classes(classes([Some(SONNER_CONTENT_BASE_CLASS)]), class)
}

fn sonner_title_class(class: &str) -> String {
  merge_classes(classes([Some(SONNER_TITLE_BASE_CLASS)]), class)
}

fn sonner_description_class(variant: SonnerVariant, class: &str) -> String {
  let variant_class = match variant {
    SonnerVariant::Default | SonnerVariant::Loading => "text-muted-foreground",
    SonnerVariant::Success => "text-muted-foreground",
    SonnerVariant::Info => "text-muted-foreground",
    SonnerVariant::Warning => "text-muted-foreground",
    SonnerVariant::Error => "text-muted-foreground",
  };

  merge_classes(classes([Some(SONNER_DESCRIPTION_BASE_CLASS), Some(variant_class)]), class)
}

fn sonner_button_class(part: &str, density: UiDensity, disabled: bool, class: &str) -> String {
  merge_classes(
    classes([
      Some(SONNER_BUTTON_BASE_CLASS),
      Some(part),
      Some(density_control_class(density)),
      // Center the square so a border cannot reduce it to the padding box.
      Some(density_hit_area_class(density)),
      disabled.then_some("pointer-events-none opacity-50"),
    ]),
    class,
  )
}

fn sonner_live_attribute(variant: SonnerVariant) -> &'static str {
  match variant {
    SonnerVariant::Error | SonnerVariant::Warning => "assertive",
    SonnerVariant::Default
    | SonnerVariant::Success
    | SonnerVariant::Info
    | SonnerVariant::Loading => "polite",
  }
}

/// Persistent live region; render it once and add toasts inside it so
/// assistive technology announces them.
#[component]
pub fn SonnerViewport(
  #[props(default)] placement: SonnerPlacement,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = sonner_viewport_class(placement, &class);
  let label = default_attribute(&attributes, "aria-label", "Notifications");

  rsx! {
    div {
      role: "region",
      class,
      "aria-label": label,
      "aria-live": "polite",
      "data-placement": sonner_placement_attribute(placement),
      ..attributes,
      {children}
    }
  }
}

/// Calls `on_dismiss(Timeout)` after `duration_ms` of open time, pausing while
/// the pointer is over the toast or focus is inside it. `0` disables the timer.
#[component]
pub fn SonnerToast(
  #[props(default)] variant: SonnerVariant,
  #[props(default = true)] open: bool,
  #[props(default)] class: String,
  #[props(default = 5000)] duration_ms: u64,
  #[props(default)] on_dismiss: Option<EventHandler<SonnerDismissReason>>,
  children: Element,
) -> Element {
  let class = sonner_toast_class(variant, &class);
  let dismiss_timer =
    use_dismiss_timer(open, duration_ms, on_dismiss, SonnerDismissReason::Timeout);

  rsx! {
    div {
      role: "status",
      class,
      hidden: !open,
      "aria-live": sonner_live_attribute(variant),
      "data-state": if open { "open" } else { "closed" },
      "data-variant": sonner_variant_attribute(variant),
      "data-dxui-dismiss-timer": dismiss_timer,
      {children}
    }
  }
}

#[component]
pub fn SonnerIcon(
  #[props(default)] variant: SonnerVariant,
  #[props(default)] class: String,
) -> Element {
  let class = sonner_icon_class(variant, &class);

  rsx! {
    span {
      class,
      "aria-hidden": "true",
    }
  }
}

#[component]
pub fn SonnerContent(#[props(default)] class: String, children: Element) -> Element {
  let class = sonner_content_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn SonnerTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = sonner_title_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn SonnerDescription(
  #[props(default)] variant: SonnerVariant,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = sonner_description_class(variant, &class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn SonnerAction(
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(default)] on_dismiss: Option<EventHandler<SonnerDismissReason>>,
  children: Element,
) -> Element {
  let class = sonner_button_class(SONNER_ACTION_CLASS, use_density(), disabled, &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
        if let Some(handler) = on_dismiss {
          handler.call(SonnerDismissReason::Action);
        }
      },
      {children}
    }
  }
}

#[component]
pub fn SonnerClose(
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] on_dismiss: Option<EventHandler<SonnerDismissReason>>,
  children: Element,
) -> Element {
  let class = sonner_button_class(SONNER_CLOSE_CLASS, use_density(), disabled, &class);

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "aria-label": "Close notification",
      onclick: move |_| {
        if let Some(handler) = on_dismiss {
          handler.call(SonnerDismissReason::Close);
        }
      },
      {children}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sonner_toast_class_reflects_variant() {
    let actual = sonner_toast_class(SonnerVariant::Success, "shadow-none");

    assert!(!actual.contains("shadow-lg"));
    assert!(actual.contains("border-success/50 bg-popover text-popover-foreground"));
    assert!(actual.ends_with("shadow-none"));
  }

  #[test]
  fn notifications_can_scroll_as_a_stack_without_shrinking_the_toasts() {
    let viewport = sonner_viewport_class(SonnerPlacement::BottomRight, "");
    assert!(viewport.contains("overflow-y-auto"));
    let toast = sonner_toast_class(SonnerVariant::Error, "");
    assert!(toast.contains("shrink-0") && toast.contains("flex-wrap"));
    assert!(!toast.contains("overflow-hidden"));
    assert!(sonner_content_class("").contains("wrap-anywhere"));
    let custom = sonner_content_class("flex-1");
    assert_eq!(custom, "grid min-w-0 gap-1 wrap-anywhere flex-1");
  }

  #[test]
  fn centered_stacks_are_anchored_and_let_clicks_through_the_gaps() {
    for placement in [SonnerPlacement::TopCenter, SonnerPlacement::BottomCenter] {
      let viewport = sonner_viewport_class(placement, "");
      assert!(viewport.contains("pointer-events-none"));
      assert!(viewport.split_whitespace().any(|token| token == "left-0"));
      assert!(viewport.contains("sm:left-1/2 sm:-translate-x-1/2"));
      let custom = sonner_viewport_class(placement, "pointer-events-auto left-1/2");
      assert!(!custom.contains("pointer-events-none") && !custom.contains("left-0"));
    }
    assert!(sonner_toast_class(SonnerVariant::Info, "").contains("pointer-events-auto"));
  }

  #[test]
  fn notification_buttons_keep_focus_styles_and_respect_overrides() {
    fn app() -> Element {
      let custom = "focus-visible:ring-ring min-w-12 after:hidden";
      rsx! {
        SonnerAction { "Retry" }
        SonnerClose { "×" }
        crate::DensityProvider { density: crate::UiDensity::Touch,
          SonnerAction { disabled: true, class: custom, "Retry" }
          SonnerClose { disabled: true, class: custom, "×" }
        }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let buttons: Vec<_> = html.split("<button").skip(1).collect();
    assert_eq!(buttons.len(), 4);
    for (index, button) in buttons.iter().enumerate() {
      assert!(button.contains(r#"type="button""#));
      assert!(button.contains("focus-visible:outline-hidden"));
      assert!(button.contains("focus-visible:ring-2"));
      assert_eq!(button.contains("var(--dxui-focus,var(--popover-foreground))"), index < 2);
      assert_eq!(button.contains("focus-visible:ring-ring"), index >= 2);
      assert_eq!(button.contains(" disabled="), index >= 2);
      assert_eq!(button.contains("min-w-12"), index >= 2);
      assert!(!button.contains("min-w-11"));
    }
  }

  #[test]
  fn notification_actions_can_wrap_or_use_the_callers_dimensions() {
    let action_class = |disabled, class| {
      sonner_button_class(SONNER_ACTION_CLASS, UiDensity::Comfortable, disabled, class)
    };
    let action = action_class(false, "");
    assert!(action.contains("wrap-anywhere"));
    let short = action_class(false, "h-6 py-0");
    assert!(!short.contains("min-h-") && short.ends_with("h-6 py-0"));
    let custom = action_class(true, "min-h-11 px-2");
    assert!(custom.contains("pointer-events-none"));
    assert!(!custom.contains("min-h-8") && !custom.contains("px-3"));
    let toast = sonner_toast_class(SonnerVariant::Default, "grid p-0");
    assert!(!toast.split_whitespace().any(|token| token == "flex" || token.starts_with("p-[")));
    assert!(toast.ends_with("grid p-0"));
  }

  #[test]
  fn sonner_icon_and_description_reflect_variant() {
    let icon = sonner_icon_class(SonnerVariant::Loading, "");
    let description = sonner_description_class(SonnerVariant::Error, "");

    assert!(icon.contains("bg-muted-foreground animate-pulse"));
    assert!(description.contains("text-muted-foreground"));
  }

  #[test]
  fn sonner_viewport_allows_custom_aria_label() {
    fn app() -> Element {
      rsx! { SonnerViewport { "aria-label": "Deployment notifications" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains(r#"aria-label="Deployment notifications""#));
    assert!(!html.contains(r#"aria-label="Notifications""#));
  }

  #[test]
  fn sonner_primitives_are_reexported() {
    let queue =
      SonnerQueue::new(1).push(SonnerItem::new("one", "One")).push(SonnerItem::new("two", "Two"));

    assert_eq!(queue.items[0].id, "two");
    assert_eq!(sonner_variant_attribute(SonnerVariant::Info), "info");
    assert!(sonner_is_expired(5000, 5000));
  }
}
