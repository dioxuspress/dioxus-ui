//! Navigation Menu: site navigation with triggers that open content panels,
//! keeping navigation semantics rather than command-menu roles.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};
pub use dioxus_shadcn_primitives::PopoverPrimitiveConfig;

use crate::density::{density_control_class, use_density, with_density};
use crate::element_id::next_element_id;
use crate::root_state::{Controllable, use_controllable, use_root_context};
use crate::safe_url::safe_href;
use crate::script::{Script, component_script};

// Runs for the menu's lifetime and reads items from the DOM on every event.
// Sends the `NavigationMenuItem` value to open, or an empty string to close.
// Keep in sync with `navigation_menu_script` in the CLI `navigation_menu.rs` template.
component_script!(
  navigation_menu_script = r#"
export async function run(dioxus) {
  const scopeId = await dioxus.recv();
  const root = document.querySelector(`[data-dxui-navigation-menu="${scopeId}"]`);
  if (!root) return;
  const itemSelector = "[data-dxui-navigation-item]";
  const triggerSelector = "[data-dxui-navigation-trigger]";
  const contentSelector = "[data-dxui-navigation-content]";
  // A vertical menu is a submenu inside another menu's content (RFC 0063).
  const vertical = root.dataset.orientation === "vertical";
  const openDelay = vertical ? 0 : 200;
  const closeDelay = 300;
  const enabled = (element) => !element.disabled && element.getAttribute("aria-disabled") !== "true";
  const inside = (target) => target instanceof Node && root.contains(target);
  // An element belongs to the menu whose root is its closest menu ancestor, so
  // a nested menu's items are left to its own script.
  const owned = (element) => element.closest("[data-dxui-navigation-menu]") === root;
  const ownedIn = (scope, selector) => Array.from(scope.querySelectorAll(selector)).filter(owned);
  const ownContent = (element) => {
    const content = element.closest(contentSelector);
    return content && owned(content) ? content : null;
  };
  // The closest item this menu owns, skipping a nested menu's items.
  const ownItem = (element) => {
    let item = element.closest(itemSelector);
    while (item && !owned(item)) item = item.parentElement ? item.parentElement.closest(itemSelector) : null;
    return item;
  };
  // A vertical menu's contents sit beside its list and pair with items by value.
  const itemOf = (element) => {
    const item = ownItem(element);
    if (item) return item;
    const content = ownContent(element);
    if (!content) return null;
    return ownedIn(root, itemSelector).find((candidate) => candidate.dataset.value === content.dataset.value) || null;
  };
  const triggerOf = (item) => ownedIn(item, triggerSelector)[0] || null;
  const contentOf = (item) =>
    ownedIn(item, contentSelector)[0] ||
    ownedIn(root, contentSelector).find((content) => !ownItem(content) && content.dataset.value === item.dataset.value) ||
    null;
  const linksOf = (content) => ownedIn(content, "a[href]").filter(enabled);
  // Top-level items are triggers and links outside content.
  const topLevel = () =>
    ownedIn(root, `${triggerSelector}, a[href]`).filter((element) => enabled(element) && !ownContent(element));
  const openItem = () => {
    const content = ownedIn(root, contentSelector).find((element) => !element.hidden);
    return content ? itemOf(content) : null;
  };
  const open = (item) => dioxus.send(item.dataset.value || "");
  const close = () => {
    cancelOpen();
    cancelClose();
    pendingFocus = null;
    dioxus.send("");
  };
  const step = (list, current, key, nextKey, previousKey) => {
    const index = list.indexOf(current);
    if (index < 0) return null;
    if (key === nextKey) return list[(index + 1) % list.length];
    if (key === previousKey) return list[(index - 1 + list.length) % list.length];
    if (key === "Home") return list[0];
    if (key === "End") return list[list.length - 1];
    return null;
  };
  // Enter the first available control, including the start of a nested list.
  let pendingFocus = null;
  const focusFirst = (item) => {
    const controls = contentOf(item)?.querySelectorAll(`a[href], ${triggerSelector}`) ?? [];
    Array.from(controls).find((el) => enabled(el) && !el.closest("[hidden]"))?.focus();
  };
  // In a right-to-left layout, ArrowLeft points at the next item.
  const visualKey = (key) => {
    if (getComputedStyle(root).direction !== "rtl") return key;
    if (key === "ArrowLeft") return "ArrowRight";
    if (key === "ArrowRight") return "ArrowLeft";
    return key;
  };
  // A horizontal menu enters content with ArrowDown and moves along with Left
  // and Right; a vertical one enters with the arrow pointing at its panels and
  // moves with Down and Up.
  const enterKey = vertical ? "ArrowRight" : "ArrowDown";
  const onKeyDown = (event) => {
    if (event.defaultPrevented || event.isComposing || event.keyCode === 229 || !(event.target instanceof Element)) return;
    cancelOpen();
    cancelClose();
    const target = event.target;
    const key = visualKey(event.key);
    const content = ownContent(target);
    let next = null;
    if (content) {
      if (vertical && key === "ArrowLeft") {
        next = triggerOf(itemOf(content));
      } else {
        next = step(linksOf(content), target, event.key, "ArrowDown", "ArrowUp");
      }
    } else if (target.matches(triggerSelector) && owned(target) && key === enterKey) {
      event.preventDefault();
      const item = itemOf(target);
      const itemContent = contentOf(item);
      if (itemContent && !itemContent.hidden) {
        focusFirst(item);
      } else {
        pendingFocus = item;
        open(item);
      }
      return;
    } else if (vertical) {
      next = step(topLevel(), target, event.key, "ArrowDown", "ArrowUp");
    } else {
      next = step(topLevel(), target, key, "ArrowRight", "ArrowLeft");
    }
    if (next) {
      event.preventDefault();
      next.focus();
    }
  };
  let openTimer = 0;
  let pendingOpen = null;
  let closeTimer = 0;
  // A trigger closed by a click stays closed under the pointer until it leaves.
  let clickClosed = null;
  const cancelOpen = () => {
    clearTimeout(openTimer);
    pendingOpen = null;
  };
  const cancelClose = () => {
    clearTimeout(closeTimer);
    closeTimer = 0;
  };
  const onClick = (event) => {
    if (!(event.target instanceof Element) || !inside(event.target)) return;
    const trigger = event.target.closest(triggerSelector);
    if (trigger && owned(trigger) && enabled(trigger)) {
      const item = itemOf(trigger);
      if (item === openItem()) {
        clickClosed = item;
        close();
      } else {
        cancelOpen();
        cancelClose();
        pendingFocus = null;
        open(item);
      }
      return;
    }
    const link = event.target.closest("a");
    if (link && enabled(link) && link.closest(contentSelector)) close();
  };
  // Pointer movement, not pointerover: Chrome also sends pointerover when the
  // layout shifts under a resting cursor, such as when content opens.
  const onPointerMove = (event) => {
    if (event.pointerType !== "mouse") return;
    const target = event.target instanceof Element && inside(event.target) ? event.target : null;
    const closestTrigger = target ? target.closest(triggerSelector) : null;
    const trigger = closestTrigger && owned(closestTrigger) ? closestTrigger : null;
    const current = openItem();
    if (clickClosed && trigger !== triggerOf(clickClosed)) clickClosed = null;
    if (trigger && enabled(trigger)) {
      const item = itemOf(trigger);
      cancelClose();
      if (item === current || item === clickClosed) return cancelOpen();
      if (item === pendingOpen) return;
      cancelOpen();
      pendingOpen = item;
      openTimer = setTimeout(() => {
        pendingOpen = null;
        open(item);
      }, current ? 0 : openDelay);
      return;
    }
    cancelOpen();
    // A link in a nested panel still lies inside the outer disclosure.
    if (current && contentOf(current)?.contains(target)) return cancelClose();
    // A vertical menu keeps its panel; leaving it would leave an empty area.
    if (current && !closeTimer && !vertical) {
      closeTimer = setTimeout(() => {
        closeTimer = 0;
        close();
      }, closeDelay);
    }
  };
  const onDocumentKeyDown = (event) => {
    if (event.key !== "Escape" || event.isComposing || event.keyCode === 229) return;
    const item = openItem();
    if (!item) {
      pendingFocus = null;
      return cancelOpen();
    }
    const focusInside = inside(document.activeElement);
    close();
    if (focusInside) triggerOf(item)?.focus();
  };
  const onOutside = (event) => {
    if (pendingFocus && event.target !== triggerOf(pendingFocus)) pendingFocus = null;
    if (inside(event.target)) return;
    cancelOpen();
    if (!vertical && openItem()) close();
  };
  let finish;
  const ended = new Promise((resolve) => {
    finish = resolve;
  });
  const observer = new MutationObserver(() => {
    if (!root.isConnected) return finish();
    const content = pendingFocus ? contentOf(pendingFocus) : null;
    if (content && !content.hidden) {
      const item = pendingFocus;
      pendingFocus = null;
      focusFirst(item);
    }
  });
  observer.observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["hidden"] });
  root.addEventListener("keydown", onKeyDown);
  root.addEventListener("click", onClick);
  document.addEventListener("pointermove", onPointerMove);
  document.addEventListener("keydown", onDocumentKeyDown);
  document.addEventListener("pointerdown", onOutside, true);
  document.addEventListener("focusin", onOutside);
  await ended;
  observer.disconnect();
  cancelOpen();
  cancelClose();
  document.removeEventListener("pointermove", onPointerMove);
  document.removeEventListener("keydown", onDocumentKeyDown);
  document.removeEventListener("pointerdown", onOutside, true);
  document.removeEventListener("focusin", onOutside);
}
"#
);

/// How a navigation menu lays out its triggers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NavigationMenuOrientation {
  /// Triggers in a row, with contents below them.
  #[default]
  Horizontal,
  /// A submenu inside another menu's content: triggers in a column, with
  /// their contents beside the list (RFC 0063).
  Vertical,
}

impl NavigationMenuOrientation {
  /// The `data-orientation` value: `horizontal` or `vertical`.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Horizontal => "horizontal",
      Self::Vertical => "vertical",
    }
  }
}

// The parts read a vertical menu's orientation through the
// `navigation-menu` group.
const NAVIGATION_MENU_BASE_CLASS: &str = "group/navigation-menu relative z-10 flex w-full min-w-0 max-w-full flex-1 flex-wrap items-center justify-center wrap-anywhere data-[orientation=horizontal]:[container:nav/inline-size] [contain-intrinsic-inline-size:28rem] data-[orientation=vertical]:items-start data-[orientation=vertical]:justify-start data-[orientation=vertical]:gap-4";
const NAVIGATION_MENU_LIST_BASE_CLASS: &str = "group flex min-w-0 max-w-full flex-1 list-none flex-wrap items-start justify-center gap-1 group-data-[orientation=vertical]/navigation-menu:flex-none group-data-[orientation=vertical]/navigation-menu:flex-col group-data-[orientation=vertical]/navigation-menu:items-stretch";
const NAVIGATION_MENU_ITEM_BASE_CLASS: &str = "min-w-0 max-w-full";
const NAVIGATION_MENU_TRIGGER_BASE_CLASS: &str = "inline-flex min-h-10 max-w-full items-center justify-center rounded-md px-[min(5cqi,1rem)] py-2 text-sm font-medium text-foreground transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent focus:bg-accent focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground disabled:pointer-events-none disabled:opacity-50 group-data-[orientation=vertical]/navigation-menu:w-full group-data-[orientation=vertical]/navigation-menu:justify-start";
const NAVIGATION_MENU_CONTENT_BASE_CLASS: &str = "inset-x-0 top-full mx-auto mt-1.5 w-max min-w-0 max-w-full rounded-md border border-border bg-popover p-[min(4cqi,1rem)] text-popover-foreground shadow-md @md/nav:absolute group-data-[orientation=vertical]/navigation-menu:static group-data-[orientation=vertical]/navigation-menu:mt-0 group-data-[orientation=vertical]/navigation-menu:border-0 group-data-[orientation=vertical]/navigation-menu:p-0 group-data-[orientation=vertical]/navigation-menu:shadow-none";
const NAVIGATION_MENU_LINK_BASE_CLASS: &str = "block max-w-full select-none rounded-md p-[min(5cqi,0.75rem)] text-sm leading-snug text-foreground no-underline transition-colors motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none hover:bg-accent focus:bg-accent focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground data-[active=true]:bg-accent data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50";
const NAVIGATION_MENU_VIEWPORT_BASE_CLASS: &str = "absolute start-0 top-full flex h-[var(--navigation-menu-viewport-height)] w-full max-w-full justify-center overflow-hidden rounded-md border border-border bg-popover text-popover-foreground shadow md:w-[var(--navigation-menu-viewport-width)]";
const NAVIGATION_MENU_INDICATOR_BASE_CLASS: &str =
  "top-full z-10 flex h-2 items-end justify-center overflow-hidden";

/// Classes for the root, including its vertical layout, with `class` merged over
/// them.
pub fn navigation_menu_class(class: &str) -> String {
  merge_classes(classes([Some(NAVIGATION_MENU_BASE_CLASS)]), class)
}

fn navigation_menu_list_class(class: &str) -> String {
  merge_classes(classes([Some(NAVIGATION_MENU_LIST_BASE_CLASS)]), class)
}

fn navigation_menu_item_class(class: &str) -> String {
  merge_classes(classes([Some(NAVIGATION_MENU_ITEM_BASE_CLASS)]), class)
}

/// Classes for a trigger: base classes, the accent background when `open`,
/// then `class` merged over them.
pub fn navigation_menu_trigger_class(open: bool, class: &str) -> String {
  let state_class = if open { "bg-accent" } else { "bg-background" };

  merge_classes(classes([Some(NAVIGATION_MENU_TRIGGER_BASE_CLASS), Some(state_class)]), class)
}

fn navigation_menu_content_class(class: &str) -> String {
  merge_classes(classes([Some(NAVIGATION_MENU_CONTENT_BASE_CLASS)]), class)
}

/// Classes for a link: base classes, the accent background when `active`,
/// then `class` merged over them.
pub fn navigation_menu_link_class(active: bool, class: &str) -> String {
  let state_class = if active { "bg-accent" } else { "" };

  merge_classes(classes([Some(NAVIGATION_MENU_LINK_BASE_CLASS), Some(state_class)]), class)
}

fn navigation_menu_viewport_class(class: &str) -> String {
  merge_classes(classes([Some(NAVIGATION_MENU_VIEWPORT_BASE_CLASS)]), class)
}

fn navigation_menu_indicator_class(open: bool, class: &str) -> String {
  let state_class = if open { "opacity-100" } else { "opacity-0" };

  merge_classes(classes([Some(NAVIGATION_MENU_INDICATOR_BASE_CLASS), Some(state_class)]), class)
}

/// What a `NavigationMenu` shares with its parts: the `value` of the open
/// item, or the empty string while none is open.
#[derive(Clone, Copy)]
struct NavigationMenuContext(Controllable<String>);

/// The value of the `NavigationMenuItem` a part sits in.
#[derive(Clone)]
struct NavigationMenuItemContext(String);

fn use_navigation_menu(part: &str) -> Controllable<String> {
  use_root_context::<NavigationMenuContext>(part, "NavigationMenu").0
}

/// The root of a navigation menu: it owns which item's content is open, by
/// the item's `value`, or the empty string while none is. Pass `value` to
/// control it, or `default_value` to start it; `on_value_change` hears every
/// change the user makes either way.
#[component]
pub fn NavigationMenu(
  #[props(default)] orientation: NavigationMenuOrientation,
  #[props(default)] value: ReadSignal<Option<String>>,
  #[props(default)] default_value: String,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = navigation_menu_class(&class);
  let open = use_controllable(move || value.cloned(), move || default_value, on_value_change);
  use_context_provider(|| NavigationMenuContext(open));
  let scope_id = use_hook(|| format!("dxui-navigation-menu-{}", next_element_id()));
  let effect_scope_id = scope_id.clone();

  use_effect(move || {
    let script = navigation_menu_script::start();
    // A send error means the page already finished the script; nothing to track.
    let _ = script.send(effect_scope_id.as_str());
    spawn(async move {
      while let Ok(value) = script.recv::<String>().await {
        open.set(value);
      }
    });
  });

  rsx! {
    nav {
      class,
      "data-orientation": orientation.as_str(),
      "data-dxui-navigation-menu": scope_id,
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn NavigationMenuList(#[props(default)] class: String, children: Element) -> Element {
  let class = navigation_menu_list_class(&class);

  rsx! {
    ul {
      class,
      {children}
    }
  }
}

/// `value` names the item in the `NavigationMenu`'s value; without one it
/// gets a generated name.
#[component]
pub fn NavigationMenuItem(
  #[props(default)] value: String,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  use_navigation_menu("NavigationMenuItem");
  let class = navigation_menu_item_class(&class);
  let id = use_hook(next_element_id);
  let value = if value.is_empty() { format!("item-{id}") } else { value };
  use_context_provider(|| NavigationMenuItemContext(value.clone()));

  rsx! {
    li {
      class,
      "data-dxui-navigation-item": "",
      "data-value": value,
      {children}
    }
  }
}

#[component]
pub fn NavigationMenuTrigger(
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let menu = use_navigation_menu("NavigationMenuTrigger");
  let item =
    use_root_context::<NavigationMenuItemContext>("NavigationMenuTrigger", "NavigationMenuItem");
  let open = menu.get() == item.0;
  let class = navigation_menu_trigger_class(
    open,
    &with_density(density_control_class(use_density()), &class),
  );

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "aria-expanded": open.to_string(),
      "data-state": if open { "open" } else { "closed" },
      "data-dxui-navigation-trigger": "",
      {children}
    }
  }
}

/// In a vertical menu, place contents beside the list and give each its
/// item's `value`; in a horizontal menu, place each inside its item. It shows
/// while its item is the open one.
#[component]
pub fn NavigationMenuContent(
  #[props(default)] value: Option<String>,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let menu = use_navigation_menu("NavigationMenuContent");
  let item = try_use_context::<NavigationMenuItemContext>().map(|item| item.0);
  let open = value.clone().or(item).is_some_and(|value| menu.get() == value);
  let class = navigation_menu_content_class(&class);

  rsx! {
    div {
      class,
      hidden: !open,
      "data-value": value,
      "data-state": if open { "open" } else { "closed" },
      "data-dxui-navigation-content": "",
      {children}
    }
  }
}

#[component]
pub fn NavigationMenuLink(
  #[props(default = String::from("#"))] href: String,
  #[props(default)] active: bool,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let class =
    navigation_menu_link_class(active, &with_density(density_control_class(use_density()), &class));

  rsx! {
    a {
      // A disabled link is not followed, as in Menu and Pagination.
      href: (!disabled).then_some(href).and_then(safe_href),
      role: disabled.then_some("link"),
      class,
      "aria-current": if active { "page" } else { "false" },
      "aria-disabled": disabled.to_string(),
      "data-active": active.to_string(),
      "data-disabled": disabled.to_string(),
      {children}
    }
  }
}

/// Shows while any item is open.
#[component]
pub fn NavigationMenuViewport(#[props(default)] class: String, children: Element) -> Element {
  let open = !use_navigation_menu("NavigationMenuViewport").get().is_empty();
  let class = navigation_menu_viewport_class(&class);

  rsx! {
    div {
      class,
      hidden: !open,
      "data-state": if open { "open" } else { "closed" },
      {children}
    }
  }
}

/// Shows while any item is open.
#[component]
pub fn NavigationMenuIndicator(#[props(default)] class: String) -> Element {
  let open = !use_navigation_menu("NavigationMenuIndicator").get().is_empty();
  let class = navigation_menu_indicator_class(open, &class);

  rsx! {
    div {
      class,
      hidden: !open,
      "data-state": if open { "open" } else { "closed" },
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn navigation_menu_trigger_class_reflects_open_state() {
    let actual = navigation_menu_trigger_class(true, "min-w-24");

    assert!(actual.contains(NAVIGATION_MENU_TRIGGER_BASE_CLASS));
    assert!(actual.contains("bg-accent"));
    assert!(actual.ends_with("min-w-24"));
  }

  #[test]
  fn navigation_menu_link_class_reflects_active_state() {
    let actual = navigation_menu_link_class(true, "font-semibold");

    assert!(actual.contains(NAVIGATION_MENU_LINK_BASE_CLASS));
    assert!(actual.contains("bg-accent"));
    assert!(actual.ends_with("font-semibold"));
  }

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  #[test]
  fn ssr_vertical_submenu_pairs_contents_by_value() {
    fn app() -> Element {
      rsx! {
        NavigationMenu { orientation: NavigationMenuOrientation::Vertical, default_value: "web",
          NavigationMenuList {
            NavigationMenuItem { value: "web", NavigationMenuTrigger { "Web" } }
            NavigationMenuItem { value: "mobile", NavigationMenuTrigger { "Mobile" } }
          }
          NavigationMenuContent { value: "web", NavigationMenuLink { "Dioxus" } }
          NavigationMenuContent { value: "mobile", NavigationMenuLink { "Tauri" } }
        }
      }
    }
    let html = render(app);

    assert!(html.contains("data-orientation=\"vertical\""));
    assert!(html.contains("data-value=\"web\" data-state=\"open\" data-dxui-navigation-content"));
    assert!(
      html.contains("data-value=\"mobile\" data-state=\"closed\" data-dxui-navigation-content")
    );
    assert_eq!(html.matches(r#"aria-expanded="true""#).count(), 1);
    assert!(
      navigation_menu_content_class("")
        .contains("group-data-[orientation=vertical]/navigation-menu:static")
    );
    assert_eq!(NavigationMenuOrientation::default().as_str(), "horizontal");
  }

  #[test]
  fn ssr_horizontal_menu_opens_the_item_its_value_names() {
    fn app() -> Element {
      rsx! {
        NavigationMenu { value: "docs",
          NavigationMenuList {
            NavigationMenuItem { value: "docs",
              NavigationMenuTrigger { "Docs" }
              NavigationMenuContent { "Guides" }
            }
            NavigationMenuItem {
              NavigationMenuTrigger { "Blog" }
              NavigationMenuContent { "Posts" }
            }
          }
          NavigationMenuIndicator {}
          NavigationMenuViewport {}
        }
      }
    }
    let html = render(app);

    assert_eq!(html.matches(r#"aria-expanded="true""#).count(), 1, "{html}");
    assert_eq!(html.matches(r#"data-state="open""#).count(), 4, "{html}");
    assert!(html.contains(r#"data-value="item-"#), "{html}");
  }

  #[test]
  fn ssr_navigation_parts_outside_their_root_render_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        NavigationMenuContent { value: "docs", "Guides" }
        NavigationMenu {
          NavigationMenuTrigger { "Docs" }
        }
      }
    }
    let html = render(app);

    assert!(html.contains("before"));
    assert!(!html.contains("Guides") && !html.contains("Docs"), "{html}");
  }

  #[test]
  fn navigation_menu_primitive_config_is_reexported() {
    let config = PopoverPrimitiveConfig::controlled(true);

    assert!(config.open);
  }
}
