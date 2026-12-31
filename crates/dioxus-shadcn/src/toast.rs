//! Toast: notification parts and pure queue helpers. The app owns the queue; each
//! `ToastRoot` runs its own dismiss countdown inside a polite live region.

use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  ToastDismissReason, ToastItem, ToastPlacement, ToastQueue, ToastVariant,
  toast_dismiss_reason_attribute, toast_is_expired, toast_placement_attribute, toast_queue_dismiss,
  toast_queue_limit, toast_queue_push, toast_variant_attribute,
};

use crate::default_attribute::default_attribute;
use crate::density::{density_control_class, use_density, with_density};
use crate::dismiss_timer::use_dismiss_timer;

const TOAST_VIEWPORT_BASE_CLASS: &str = "pointer-events-none fixed z-50 flex max-h-dvh w-full flex-col gap-2 overflow-y-auto p-[min(5%,1rem)] sm:max-w-sm";
const TOAST_ROOT_BASE_CLASS: &str = "pointer-events-auto relative grid w-full shrink-0 gap-1 overflow-hidden wrap-anywhere rounded-md border bg-popover p-4 pr-10 text-popover-foreground shadow-lg transition-all motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none data-[state=closed]:opacity-0 data-[state=open]:opacity-100";
const TOAST_TITLE_BASE_CLASS: &str = "text-sm font-semibold leading-none tracking-normal";
const TOAST_DESCRIPTION_BASE_CLASS: &str = "text-sm";
const TOAST_BUTTON_BASE_CLASS: &str = "inline-flex items-center justify-center rounded-md transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-[color:var(--dxui-focus,var(--popover-foreground))] disabled:pointer-events-none disabled:opacity-50";
const TOAST_ACTION_CLASS: &str =
  "h-8 shrink-0 border border-border bg-transparent px-3 text-sm font-medium";
const TOAST_CLOSE_CLASS: &str =
  "absolute right-2 top-2 h-7 w-7 text-muted-foreground hover:text-accent-foreground";

fn toast_viewport_class(placement: ToastPlacement, class: &str) -> String {
  let placement_class = match placement {
    ToastPlacement::TopLeft => "left-0 top-0 sm:left-0",
    ToastPlacement::TopCenter => "left-0 top-0 sm:left-1/2 sm:-translate-x-1/2",
    ToastPlacement::TopRight => "right-0 top-0 sm:right-0",
    ToastPlacement::BottomLeft => "bottom-0 left-0 sm:left-0",
    ToastPlacement::BottomCenter => "bottom-0 left-0 sm:left-1/2 sm:-translate-x-1/2",
    ToastPlacement::BottomRight => "bottom-0 right-0 sm:right-0",
  };

  merge_classes(classes([Some(TOAST_VIEWPORT_BASE_CLASS), Some(placement_class)]), class)
}

fn toast_root_class(variant: ToastVariant, class: &str) -> String {
  let variant_class = match variant {
    ToastVariant::Default => "border-border",
    ToastVariant::Success => "border-success/50",
    ToastVariant::Info => "border-info/50",
    ToastVariant::Warning => "border-warning/50",
    ToastVariant::Error => "border-destructive/50",
    ToastVariant::Loading => "border-border",
  };

  merge_classes(classes([Some(TOAST_ROOT_BASE_CLASS), Some(variant_class)]), class)
}

fn toast_title_class(class: &str) -> String {
  merge_classes(classes([Some(TOAST_TITLE_BASE_CLASS)]), class)
}

fn toast_description_class(variant: ToastVariant, class: &str) -> String {
  let variant_class = match variant {
    ToastVariant::Default | ToastVariant::Loading => "text-muted-foreground",
    ToastVariant::Success => "text-muted-foreground",
    ToastVariant::Info => "text-muted-foreground",
    ToastVariant::Warning => "text-muted-foreground",
    ToastVariant::Error => "text-muted-foreground",
  };

  merge_classes(classes([Some(TOAST_DESCRIPTION_BASE_CLASS), Some(variant_class)]), class)
}

fn toast_button_class(part: &str, disabled: bool, class: &str) -> String {
  merge_classes(
    classes([
      Some(TOAST_BUTTON_BASE_CLASS),
      Some(part),
      disabled.then_some("pointer-events-none opacity-50"),
    ]),
    class,
  )
}

fn toast_live_attribute(variant: ToastVariant) -> &'static str {
  match variant {
    ToastVariant::Error | ToastVariant::Warning => "assertive",
    ToastVariant::Default | ToastVariant::Success | ToastVariant::Info | ToastVariant::Loading => {
      "polite"
    }
  }
}

/// Persistent live region; render it once and add toasts inside it so
/// assistive technology announces them.
#[component]
pub fn ToastViewport(
  #[props(default)] placement: ToastPlacement,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = toast_viewport_class(placement, &class);
  let label = default_attribute(&attributes, "aria-label", "Notifications");

  rsx! {
    div {
      role: "region",
      class,
      "aria-label": label,
      "aria-live": "polite",
      "data-placement": toast_placement_attribute(placement),
      ..attributes,
      {children}
    }
  }
}

/// Calls `on_dismiss(Timeout)` after `duration_ms` of open time, pausing while
/// the pointer is over the toast or focus is inside it. `0` disables the timer.
#[component]
pub fn ToastRoot(
  #[props(default)] variant: ToastVariant,
  #[props(default = true)] open: bool,
  #[props(default)] class: String,
  #[props(default = 5000)] duration_ms: u64,
  #[props(default)] on_dismiss: Option<EventHandler<ToastDismissReason>>,
  children: Element,
) -> Element {
  // Leave space for the 44 px Touch close button, its inset and the focus ring.
  let padding = if use_density() == UiDensity::Touch { "pr-14" } else { "" };
  let class = toast_root_class(variant, &with_density(padding, &class));
  let dismiss_timer = use_dismiss_timer(open, duration_ms, on_dismiss, ToastDismissReason::Timeout);

  rsx! {
    div {
      role: "status",
      class,
      hidden: !open,
      "aria-live": toast_live_attribute(variant),
      "data-state": if open { "open" } else { "closed" },
      "data-variant": toast_variant_attribute(variant),
      "data-dxui-dismiss-timer": dismiss_timer,
      {children}
    }
  }
}

#[component]
pub fn ToastTitle(#[props(default)] class: String, children: Element) -> Element {
  let class = toast_title_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn ToastDescription(
  #[props(default)] variant: ToastVariant,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class = toast_description_class(variant, &class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn ToastAction(
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(default)] on_dismiss: Option<EventHandler<ToastDismissReason>>,
  children: Element,
) -> Element {
  let class = with_density(density_control_class(use_density()), &class);
  let class = toast_button_class(TOAST_ACTION_CLASS, disabled, &class);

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
          handler.call(ToastDismissReason::Action);
        }
      },
      {children}
    }
  }
}

#[component]
pub fn ToastClose(
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  #[props(default)] on_dismiss: Option<EventHandler<ToastDismissReason>>,
  children: Element,
) -> Element {
  // Keep the rounded icon's entire hit area inside its own box.
  let touch = if use_density() == UiDensity::Touch {
    "min-h-11 min-w-11 after:absolute after:inset-0"
  } else {
    ""
  };
  let class = toast_button_class(TOAST_CLOSE_CLASS, disabled, &with_density(touch, &class));

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "aria-label": "Close notification",
      onclick: move |_| {
        if let Some(handler) = on_dismiss {
          handler.call(ToastDismissReason::Close);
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
  fn toast_viewport_class_reflects_placement() {
    let actual = toast_viewport_class(ToastPlacement::TopCenter, "max-w-md");

    assert!(actual.contains(TOAST_VIEWPORT_BASE_CLASS));
    assert!(actual.contains("left-0 top-0 sm:left-1/2 sm:-translate-x-1/2"));
    assert!(actual.ends_with("max-w-md"));
    let bottom = toast_viewport_class(ToastPlacement::BottomCenter, "");
    assert!(bottom.contains("bottom-0 left-0 sm:left-1/2 sm:-translate-x-1/2"));
  }

  #[test]
  fn toast_root_and_description_classes_reflect_variant() {
    let root = toast_root_class(ToastVariant::Error, "border-2");
    let description = toast_description_class(ToastVariant::Error, "");

    assert_eq!(
      root,
      "pointer-events-auto relative grid w-full shrink-0 gap-1 overflow-hidden wrap-anywhere rounded-md bg-popover p-4 pr-10 text-popover-foreground shadow-lg transition-all motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none data-[state=closed]:opacity-0 data-[state=open]:opacity-100 border-destructive/50 border-2"
    );
    assert!(root.contains("border-destructive/50"));
    assert!(description.contains("text-muted-foreground"));
  }

  #[test]
  fn action_and_close_keep_focus_overrides_and_disabled_state() {
    fn app() -> Element {
      let custom = "focus-visible:ring-ring";
      rsx! {
        ToastAction { "Undo" }
        ToastClose { "×" }
        ToastAction { disabled: true, class: custom, "Undo" }
        ToastClose { disabled: true, class: custom, "×" }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let buttons: Vec<_> = html.split("<button").skip(1).collect();
    assert_eq!(buttons.len(), 4);
    for (index, button) in buttons.iter().enumerate() {
      assert!(button.contains(r#"type="button""#));
      assert!(button.contains("focus-visible:ring-2"));
      assert!(button.contains("focus-visible:outline-hidden"));
      assert_eq!(button.contains("var(--dxui-focus,var(--popover-foreground))"), index < 2);
      assert_eq!(button.contains("focus-visible:ring-ring"), index >= 2);
      assert_eq!(button.contains(" disabled="), index >= 2);
    }
  }

  #[test]
  fn touch_reserves_the_close_target_and_respects_overrides() {
    fn app() -> Element {
      rsx! {
        ToastViewport {
          ToastRoot { ToastClose { "×" } }
          crate::DensityProvider { density: crate::UiDensity::Touch,
            ToastRoot { ToastClose { "×" } }
            ToastRoot { class: "pr-16", ToastClose { class: "min-w-12 after:hidden", "×" } }
          }
        }
      }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let mut regions = html.split(r#"role="status""#);
    assert!(regions.next().unwrap().contains("pointer-events-none"));
    let roots: Vec<_> = regions.collect();
    assert_eq!(roots.len(), 3);
    assert!(roots[0].contains("pr-10") && !roots[0].contains("after:"));
    for part in
      ["pointer-events-auto", "pr-14", "min-h-11", "min-w-11", "after:absolute", "after:inset-0"]
    {
      assert!(roots[1].contains(part), "missing {part}");
    }
    assert!(!roots[1].contains("pr-10"));
    assert!(roots[2].contains("pr-16") && !roots[2].contains("pr-14"));
    assert!(roots[2].contains("min-w-12") && !roots[2].contains("min-w-11"));
    assert!(roots[2].contains("after:hidden"));
  }

  #[test]
  fn toast_viewport_allows_custom_aria_label() {
    fn app() -> Element {
      rsx! { ToastViewport { "aria-label": "Status notifications" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains(r#"aria-label="Status notifications""#));
    assert!(!html.contains(r#"aria-label="Notifications""#));
  }

  #[test]
  fn toast_primitives_are_reexported() {
    let queue =
      ToastQueue::new(1).push(ToastItem::new("one", "One")).push(ToastItem::new("two", "Two"));

    assert_eq!(queue.items[0].id, "two");
    assert_eq!(toast_variant_attribute(ToastVariant::Success), "success");
    assert!(toast_is_expired(5000, 5000));
  }
}
