use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_shadcn_primitives::{DismissBehavior, OverlayAlign, OverlaySide};

use crate::element_id::next_element_id;
use crate::layer::use_layer;
use crate::script::{Script, component_script};

// Places anchored content with the flip and shift rules of
// `compute_overlay_placement`, done in the page to avoid a round trip per
// layout change, updates placement while open when a virtual `anchor_rect`
// moves, and reports Escape and outside interactions to Rust.
// Keep in sync with `anchored_overlay_script` in the CLI `anchored_overlay.rs` template.
component_script!(
  anchored_overlay_script = r#"
export async function run(dioxus) {
  const [scopeId, anchorId, preferredSide, align, initialOffset, point, initialRect] = await dioxus.recv();
  const content = document.querySelector(`[data-dxui-anchored="${scopeId}"]`);
  if (!content) return;
  const popover = content.hasAttribute("data-dxui-popover");
  const hoverCard = content.hasAttribute("data-dxui-hover-card");
  const tooltip = content.getAttribute("role") === "tooltip";
  const hover = hoverCard || tooltip;
  let anchor = anchorId ? document.getElementById(anchorId) : null;
  if ((popover || hover) && anchorId && !anchor) {
    anchor = document.querySelector(`[data-dxui-anchor="${anchorId}"]`);
  }
  let offset = initialOffset;
  let currentPoint = point;
  let currentRect = initialRect;
  // Without an anchor element, a virtual viewport rect (`[left, top, width,
  // height]`, such as a text selection box) or a viewport point acts as the anchor.
  const anchorRect = () =>
    anchor
      ? anchor.getBoundingClientRect()
      : currentRect
        ? {
            left: currentRect[0],
            top: currentRect[1],
            right: currentRect[0] + currentRect[2],
            bottom: currentRect[1] + currentRect[3],
            width: currentRect[2],
            height: currentRect[3],
          }
        : currentPoint
          ? {
              left: currentPoint[0],
              top: currentPoint[1],
              right: currentPoint[0],
              bottom: currentPoint[1],
              width: 0,
              height: 0,
            }
          : null;
  const combobox = content.hasAttribute("data-dxui-combobox");
  const pointMenu = point !== null && content.getAttribute("role") === "menu";
  const padding = 8;
  const opposite = { top: "bottom", bottom: "top", left: "right", right: "left" };
  // A submenu (RFC 0067) asks for the right side, meaning its trigger's inline
  // end, so it opens to the left in right-to-left layouts.
  const mirrored =
    content.hasAttribute("data-dxui-submenu") && anchor !== null && getComputedStyle(anchor).direction === "rtl";
  const preferred = mirrored ? opposite[preferredSide] || preferredSide : preferredSide;
  const vertical = (side) => side === "top" || side === "bottom";
  const cross = (start, anchorSize, size) =>
    align === "start" ? start : align === "end" ? start + anchorSize - size : start + (anchorSize - size) / 2;
  const clamp = (value, size, viewportSize) =>
    Math.min(Math.max(value, padding), Math.max(padding, viewportSize - padding - size));
  const place = () => {
    if (!(preferred in opposite)) return;
    // Content opens in normal flow and can push a sibling anchor aside, so it
    // leaves the flow before the anchor is measured.
    Object.assign(content.style, { position: "fixed", margin: "0" });
    const rect = anchorRect();
    if (!rect) return;
    // The anchor width (a minimum width for lists) can change the content's
    // size, so apply it before measuring the content.
    content.style.setProperty("--dxui-anchor-width", `${rect.width}px`);
    const viewportWidth = document.documentElement.clientWidth;
    const viewportHeight = document.documentElement.clientHeight;
    const space = {
      top: rect.top - padding,
      bottom: viewportHeight - padding - rect.bottom,
      left: rect.left - padding,
      right: viewportWidth - padding - rect.right,
    };
    // A shifted horizontal tooltip can cover its own trigger on narrow screens.
    let side = preferred;
    if (tooltip && !vertical(side) && Math.max(space.left, space.right) < content.offsetWidth + Math.max(offset, 0)) {
      side = space.top >= space.bottom ? "top" : "bottom";
    }
    // A positive point offset can reserve space for a button. A new
    // context click on the same open menu can drop that offset.
    if ((combobox || hover || (pointMenu && offset > 0)) && vertical(side)) {
      const available = Math.max(space.top, space.bottom) - Math.max(offset, 0);
      content.style.setProperty("--dxui-available-height", `${Math.max(0, Math.floor(available))}px`);
    } else if (tooltip || pointMenu) content.style.removeProperty("--dxui-available-height");
    const width = content.offsetWidth;
    const height = content.offsetHeight;
    const required = (vertical(side) ? height : width) + Math.max(offset, 0);
    if (space[side] < required && space[opposite[side]] >= space[side]) side = opposite[side];
    let x;
    let y;
    if (vertical(side)) {
      x = clamp(cross(rect.left, rect.width, width), width, viewportWidth);
      y = clamp(side === "top" ? rect.top - height - offset : rect.bottom + offset, height, viewportHeight);
    } else {
      x = clamp(side === "left" ? rect.left - width - offset : rect.right + offset, width, viewportWidth);
      y = clamp(cross(rect.top, rect.height, height), height, viewportHeight);
    }
    Object.assign(content.style, { left: `${Math.round(x)}px`, top: `${Math.round(y)}px` });
    content.dataset.side = side;
  };
  const inside = (target) => content.contains(target) || (anchor !== null && anchor.contains(target));
  const mac = /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent || "");
  const isContextClick = (event) => event.button === 2 || (mac && event.button === 0 && event.ctrlKey);
  // A browser may blur a hidden field to the body. Remember whether the
  // last interaction was inside, including presses on non-focusing buttons.
  let returnFocus = content.contains(document.activeElement);
  const restoreFocus = () => {
    const active = document.activeElement;
    if ((!popover && !hover) || !returnFocus || !anchor?.isConnected) return;
    if (active !== document.body && !content.contains(active) && !active?.contains(content)) return;
    // Both hover triggers open on focus. Ignore just the return trip.
    if (hover) anchor.setAttribute("data-dxui-restoring", "");
    anchor.focus();
    if (hover) anchor.removeAttribute("data-dxui-restoring");
  };
  const onPointerDown = (event) => {
    returnFocus = popover && content.contains(event.target);
    if (currentPoint !== null && isContextClick(event)) {
      // A focusable ancestor can take focus before contextmenu repositions the panel.
      if (event.target.closest?.('[data-dxui-context-trigger][data-state="open"]')) event.preventDefault();
      return;
    }
    if (!inside(event.target)) dioxus.send("pointer-outside");
  };
  const onContextMenu = (event) => {
    if (currentPoint !== null && !inside(event.target) && !event.defaultPrevented) {
      dioxus.send("pointer-outside");
    }
  };
  const onPointOverlayOpen = (event) => {
    if (currentPoint !== null && event.detail !== scopeId) dioxus.send("pointer-outside");
  };
  // Tabbing back to a menu button leaves its menu. A pointer press on
  // the same button must still reach the trigger's own toggle handler.
  let tabFromMenu = false;
  const onFocusIn = (event) => {
    // WebKit can focus a surrounding tab panel before delivering a button's click.
    if (popover && returnFocus && event.target.contains(content) && content.matches(":active")) return;
    returnFocus = content.contains(event.target);
    if (!inside(event.target) || (tabFromMenu && event.target === anchor)) dioxus.send("focus-outside");
    tabFromMenu = false;
  };
  const onKeyDown = (event) => {
    if (event.key === "Tab" && !event.defaultPrevented && content.getAttribute("role") === "menu" && content.contains(event.target)) {
      tabFromMenu = true;
      requestAnimationFrame(() => { tabFromMenu = false; });
    }
    if (event.key === "Escape" && !event.isComposing && event.keyCode !== 229) {
      if ((popover || hover) && event.defaultPrevented) return;
      returnFocus ||= content.contains(event.target);
      dioxus.send("escape");
    }
  };
  // A list can already accept keys before its first placement.
  document.addEventListener("keydown", onKeyDown);
  // A second press can dismiss a point menu before the first placement.
  if (currentPoint !== null) document.addEventListener("pointerdown", onPointerDown, true);
  // Tab can leave a keyboard-opened card before the first placement.
  if (hoverCard) document.addEventListener("focusin", onFocusIn);
  await new Promise((resolve) => requestAnimationFrame(resolve));
  if (!content.isConnected || content.hidden) {
    document.removeEventListener("keydown", onKeyDown);
    document.removeEventListener("pointerdown", onPointerDown, true);
    if (hoverCard) document.removeEventListener("focusin", onFocusIn);
    restoreFocus();
    return;
  }
  place();
  if (currentPoint !== null) {
    document.dispatchEvent(new CustomEvent("dxui:point-overlay-open", { detail: scopeId }));
  }
  // Filtering or editing can change the panel height without a viewport event.
  // Placement can itself resize the panel, so write on the next frame.
  let frame;
  const resize = combobox || popover || hover ? new ResizeObserver(() => {
    frame = requestAnimationFrame(place);
  }) : null;
  resize?.observe(content);
  window.addEventListener("resize", place);
  window.addEventListener("scroll", place, true);
  if (currentPoint === null) document.addEventListener("pointerdown", onPointerDown, true);
  document.addEventListener("contextmenu", onContextMenu);
  document.addEventListener("dxui:point-overlay-open", onPointOverlayOpen);
  if (!hoverCard) document.addEventListener("focusin", onFocusIn);
  let running = true;
  (async () => {
    while (running) {
      const next = await dioxus.recv();
      if (!running || !Array.isArray(next)) break;
      if (next.length === 3) {
        currentPoint = next;
        offset = next[2];
        currentRect = null;
        place();
      } else if (next.length === 4) {
        currentRect = next;
        place();
      }
    }
  })();
  await new Promise((resolve) => {
    const observer = new MutationObserver((records) => {
      if (!records.some((record) => record.type === "attributes" || record.removedNodes.length > 0)) {
        return;
      }
      if (!content.isConnected || content.hidden) {
        observer.disconnect();
        resolve();
      }
    });
    observer.observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["hidden"] });
  });
  running = false;
  resize?.disconnect();
  if (frame !== undefined) cancelAnimationFrame(frame);
  window.removeEventListener("resize", place);
  window.removeEventListener("scroll", place, true);
  document.removeEventListener("pointerdown", onPointerDown, true);
  document.removeEventListener("contextmenu", onContextMenu);
  document.removeEventListener("dxui:point-overlay-open", onPointOverlayOpen);
  document.removeEventListener("focusin", onFocusIn);
  document.removeEventListener("keydown", onKeyDown);
  Object.assign(content.style, { position: "", margin: "", left: "", top: "" });
  content.style.removeProperty("--dxui-anchor-width");
  content.style.removeProperty("--dxui-available-height");
  restoreFocus();
}
"#
);

/// Where anchored content goes relative to the element with id `anchor_id`, a
/// virtual viewport rectangle `anchor_rect` (`(left, top, width, height)`), or
/// the viewport point `anchor_point` when there is no anchor element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AnchoredPlacement {
  pub anchor_id: Option<String>,
  pub anchor_point: Option<(f64, f64)>,
  pub anchor_rect: Option<(f64, f64, f64, f64)>,
  pub side: OverlaySide,
  pub align: OverlayAlign,
  pub side_offset: i32,
}

fn side_name(side: OverlaySide) -> &'static str {
  match side {
    OverlaySide::Top => "top",
    OverlaySide::Right => "right",
    OverlaySide::Bottom => "bottom",
    OverlaySide::Left => "left",
    OverlaySide::Inline => "inline",
  }
}

fn align_name(align: OverlayAlign) -> &'static str {
  match align {
    OverlayAlign::Start => "start",
    OverlayAlign::Center => "center",
    OverlayAlign::End => "end",
  }
}

/// Whether a message from `anchored_overlay_script` should close the overlay.
fn dismisses(dismiss: &DismissBehavior, message: &str) -> bool {
  match message {
    "escape" => dismiss.escape_key,
    "pointer-outside" => dismiss.outside_pointer,
    "focus-outside" => dismiss.focus_outside,
    _ => false,
  }
}

/// Positions content next to its anchor and requests close on the dismissal
/// paths enabled in `dismiss`, each time `open` turns true. While open, updates
/// to `placement.anchor_rect` reposition the overlay live without restarting
/// listeners.
///
/// Returns the value for the content's `data-dxui-anchored` attribute.
pub(crate) fn use_anchored_overlay(
  open: bool,
  placement: AnchoredPlacement,
  dismiss: DismissBehavior,
  on_open_change: Option<EventHandler<bool>>,
) -> String {
  let scope_id = use_hook(|| format!("dxui-anchored-{}", next_element_id()));
  let was_open = use_hook(|| Rc::new(Cell::new(false)));
  let channel = use_hook(|| Rc::new(RefCell::new(None::<Rc<Script>>)));
  let sent_point = use_hook(|| Rc::new(RefCell::new(None::<(f64, f64, i32)>)));
  let sent_rect = use_hook(|| Rc::new(RefCell::new(None::<(f64, f64, f64, f64)>)));
  // Counted among the open overlays, so a dialog under it leaves Escape to
  // it; menus and submenus share Escape through their own scripts.
  use_layer(open);
  let effect_scope_id = scope_id.clone();

  use_effect(use_reactive(
    (&open, &placement, &dismiss, &on_open_change),
    move |(open, placement, dismiss, on_open_change)| {
      if !open {
        was_open.set(false);
        *channel.borrow_mut() = None;
        *sent_point.borrow_mut() = None;
        *sent_rect.borrow_mut() = None;
        return;
      }
      let point = placement.anchor_point.map(|(x, y)| (x, y, placement.side_offset));
      if was_open.replace(true) {
        let Some(script) = channel.borrow().clone() else { return };
        if let Some(rect) = placement.anchor_rect {
          if Some(rect) != *sent_rect.borrow() {
            let _ = script.send(rect);
            *sent_rect.borrow_mut() = Some(rect);
          }
        } else if let Some(point) = point.filter(|p| Some(*p) != *sent_point.borrow()) {
          let _ = script.send(point);
          *sent_point.borrow_mut() = Some(point);
        }
        return;
      }
      let script = Rc::new(anchored_overlay_script::start());
      // A send error means the page already finished the script; nothing to place.
      let _ = script.send((
        effect_scope_id.as_str(),
        placement.anchor_id.as_deref(),
        side_name(placement.side),
        align_name(placement.align),
        placement.side_offset,
        placement.anchor_point,
        placement.anchor_rect,
      ));
      *channel.borrow_mut() = Some(script.clone());
      *sent_point.borrow_mut() = point;
      *sent_rect.borrow_mut() = placement.anchor_rect;
      spawn(async move {
        while let Ok(message) = script.recv::<String>().await {
          if let Some(handler) = on_open_change.filter(|_| dismisses(&dismiss, &message)) {
            handler.call(false);
          }
        }
      });
    },
  ));

  scope_id
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn anchored_messages_follow_dismiss_behavior() {
    let popover = DismissBehavior::popover_default();
    let tooltip = DismissBehavior::tooltip_default();

    assert!(dismisses(&popover, "escape"));
    assert!(dismisses(&popover, "pointer-outside"));
    assert!(dismisses(&popover, "focus-outside"));
    let keep_focus = DismissBehavior { focus_outside: false, ..popover };
    assert!(!dismisses(&keep_focus, "focus-outside"));
    assert!(dismisses(&keep_focus, "pointer-outside"));
    assert!(dismisses(&tooltip, "escape"));
    assert!(!dismisses(&tooltip, "pointer-outside"));
    assert!(!dismisses(&popover, "unknown"));
  }

  #[test]
  fn anchored_script_supports_virtual_rect_and_point_live_updates_and_observer_filter() {
    let source = include_str!("anchored_overlay.rs");
    assert!(source.contains("initialRect"));
    assert!(source.contains("currentPoint = next"));
    assert!(source.contains("currentRect = next"));
    assert!(source.contains(r#"record.type === "attributes" || record.removedNodes.length > 0"#));
    assert!(source.contains("y = clamp(side === \"top\""));
    assert!(source.contains("x = clamp(side === \"left\""));
    assert!(source.contains("isContextClick(event)"));
    assert!(source.contains("!event.defaultPrevented"));
    assert!(source.contains("dxui:point-overlay-open"));
    assert!(source.contains(r#"document.removeEventListener("contextmenu", onContextMenu)"#));
    assert!(
      source
        .contains(r#"document.removeEventListener("dxui:point-overlay-open", onPointOverlayOpen)"#)
    );
  }
}
