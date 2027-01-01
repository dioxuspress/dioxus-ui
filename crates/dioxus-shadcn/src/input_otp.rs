//! Input OTP: visual slots for a one-time code, backed by a native input for
//! forms, mobile keyboards, and assistive technology.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  OtpSlotState, otp_apply_paste, otp_apply_paste_filtered, otp_clamp_value, otp_delete_char,
  otp_insert_char, otp_insert_char_filtered, otp_is_complete, otp_next_index, otp_previous_index,
  otp_slots, otp_slots_with_disabled,
};

use crate::density::{density_control_class, use_density, with_density};
use crate::element_id::next_element_id;
use crate::root_state::{Controllable, use_controllable, use_root_context};
use crate::script::{Script, component_script};
// Keep in sync with `input_otp_filter_script` in the CLI `input_otp.rs` template.
// Runs for the input's lifetime. Its listener on the input itself runs before
// the delegated Dioxus handler, so it can drop rejected characters from the
// native value first. Without it the input would keep characters the app
// never saw, and Backspace would remove those instead of the last digit.
component_script!(
  input_otp_filter_script = r#"
export async function run(dioxus) {
  const scopeId = await dioxus.recv();
  const input = document.querySelector(`[data-dxui-otp-input="${scopeId}"]`);
  if (!input) return;
  const root = input.closest("[data-dxui-otp]");
  const syncSelection = () => {
    if (!root) return;
    // Native offsets count UTF-16 units. Slots count Rust chars.
    const { selectionStart, selectionEnd, value } = input;
    const focused = input.matches(":focus:enabled");
    const count = (offset) => Array.from(value.slice(0, offset)).length;
    const start = focused ? count(selectionStart) : 0;
    const collapsed = selectionStart === selectionEnd;
    const end = focused && !collapsed ? count(selectionEnd) : start;
    const caret = focused && collapsed ? Math.min(start, Number(input.dataset.length) - 1) : -1;
    for (const slot of root.querySelectorAll("[data-dxui-otp-slot]")) {
      if (slot.closest("[data-dxui-otp]") !== root) continue;
      const index = Number(slot.dataset.index);
      if (start <= index && index < end) slot.dataset.otpSelected = "true";
      else delete slot.dataset.otpSelected;
      if (index === caret) {
        // At capacity the last slot represents both sides of its character.
        slot.dataset.otpCaret = index < start ? "end" : selectionStart < value.length ? "start" : "empty";
      } else delete slot.dataset.otpCaret;
    }
  };
  // Mirrors `InputOtpInputMode::allows`.
  const allowed = { numeric: /[0-9]/, text: /[\p{Alphabetic}\p{N}]/u };
  const onInput = () => {
    const pattern = allowed[input.inputMode] || allowed.text;
    const length = Number(input.dataset.length) || 0;
    const { value, selectionStart, selectionEnd, selectionDirection } = input;
    // Reassigning the value moves the caret to the end. Track the retained
    // UTF-16 offsets while counting code points against the slot limit.
    let next = "";
    let kept = 0, offset = 0;
    let start = 0, end = 0;
    for (const ch of value) {
      if (kept >= length) break;
      offset += ch.length;
      if (!pattern.test(ch)) continue;
      next += ch;
      kept++;
      if (offset <= selectionStart) start = next.length;
      if (offset <= selectionEnd) end = next.length;
    }
    if (next !== value) {
      input.value = next;
      if (selectionStart !== null) input.setSelectionRange(start, end, selectionDirection);
    }
    syncSelection();
  };
  let finish;
  const ended = new Promise((resolve) => {
    finish = resolve;
  });
  const observer = new MutationObserver(() => {
    if (!input.isConnected) finish();
  });
  observer.observe(document.documentElement, { subtree: true, childList: true });
  input.addEventListener("input", onInput);
  // A label can also send a single click. Only place the caret for a
  // direct press, after the browser has focused the input and selected text.
  let press;
  input.addEventListener("pointerdown", (event) => {
    press = event.isPrimary && event.button === 0 ? event : null;
  });
  const cancelPress = () => { press = null; };
  input.addEventListener("pointercancel", cancelPress);
  input.addEventListener("contextmenu", cancelPress);
  input.addEventListener("blur", cancelPress);
  input.addEventListener("pointerup", (event) => {
    if (!press) return;
    // Allow slight mouse drift. Touch scrolling already cancels the press.
    const drag = press.pointerType === "mouse" &&
      Math.hypot(press.clientX - event.clientX, press.clientY - event.clientY) > 4;
    if (drag || press.pointerId !== event.pointerId) cancelPress();
  });
  input.addEventListener("click", (event) => {
    const down = press;
    cancelPress();
    if (!root || !down || event.detail !== 1 || event.shiftKey || event.altKey ||
        event.ctrlKey || event.metaKey || !input.matches(":focus:enabled") ||
        input.selectionStart !== input.selectionEnd) return;
    const { clientX: x, clientY: y } = down;
    let distance = Infinity, boundary;
    for (const slot of root.querySelectorAll("[data-dxui-otp-slot]")) {
      if (slot.closest("[data-dxui-otp]") !== root) continue;
      const box = slot.getBoundingClientRect();
      if (!box.width || !box.height) continue;
      const dx = Math.max(box.left - x, 0, x - box.right);
      const dy = Math.max(box.top - y, 0, y - box.bottom);
      const gap = dx * dx + dy * dy;
      if (gap >= distance) continue;
      distance = gap;
      // WebKit rounds pointer coordinates down to whole CSS pixels.
      const side = Math.floor(x) - Math.floor(box.left + box.width / 2);
      const after = getComputedStyle(slot).direction === "rtl" ? side <= 0 : side >= 0;
      boundary = Number(slot.dataset.index) + Number(after);
      if (gap === 0) break;
    }
    if (boundary === undefined) return;
    const offset = Array.from(input.value).slice(0, boundary).join("").length;
    input.setSelectionRange(offset, offset);
    syncSelection();
  });
  // WebKit can finish selecting on Tab after focus without another event.
  input.addEventListener("focus", () => requestAnimationFrame(syncSelection));
  input.addEventListener("selectionchange", syncSelection);
  input.addEventListener("blur", syncSelection);
  syncSelection();
  await ended;
  observer.disconnect();
}
"#
);

/// Which characters a code accepts, and which keyboard phones show.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputOtpInputMode {
  /// Digits only, with a numeric keyboard.
  #[default]
  Numeric,
  /// Letters and digits.
  Text,
}

// The transparent native input cannot show its own focus. Leave a gap beyond the slot rings.
const INPUT_OTP_BASE_CLASS: &str = "relative flex items-center gap-2 rounded-[min(var(--radius-md),8px)] focus-within:outline-2 focus-within:outline-offset-4 focus-within:outline-[color:var(--dxui-focus,var(--foreground))]";
const INPUT_OTP_DISABLED_CLASS: &str = "opacity-50";
const INPUT_OTP_GROUP_BASE_CLASS: &str = "flex items-center gap-1";
// Animate only the border. Interpolating the reversed colors hides the digit mid-transition.
const INPUT_OTP_SLOT_BASE_CLASS: &str = "relative flex h-10 w-10 items-center justify-center rounded-md border text-sm font-medium transition-[border-color] data-[otp-selected=true]:bg-foreground data-[otp-selected=true]:text-background forced-colors:data-[otp-selected=true]:forced-color-adjust-none forced-colors:data-[otp-selected=true]:[background-color:Highlight] forced-colors:data-[otp-selected=true]:[color:HighlightText] after:absolute after:h-[1.125em] after:border-current data-[otp-caret=start]:after:border-s-2 data-[otp-caret=start]:after:start-[max(0px,50%-0.65em)] data-[otp-caret=end]:after:border-e-2 data-[otp-caret=end]:after:end-[max(0px,50%-0.65em)] data-[otp-caret=empty]:after:border-s-2";
const INPUT_OTP_SLOT_ACTIVE_CLASS: &str = "border-ring ring-2 ring-ring";
const INPUT_OTP_SLOT_INVALID_CLASS: &str = "border-destructive ring-2 ring-destructive";
const INPUT_OTP_SLOT_DISABLED_CLASS: &str = "cursor-not-allowed bg-muted text-muted-foreground";
const INPUT_OTP_SEPARATOR_BASE_CLASS: &str = "flex items-center px-1 text-muted-foreground";
// Zero opacity can suppress the iOS edit menu. Hide only the paint
// duplicated by the slots and the group's focus outline.
const INPUT_OTP_HIDDEN_INPUT_BASE_CLASS: &str = "absolute inset-0 h-full w-full cursor-text appearance-none bg-transparent text-transparent caret-transparent outline-none selection:bg-transparent selection:text-transparent forced-color-adjust-none disabled:cursor-not-allowed";

impl InputOtpInputMode {
  /// The input's `inputmode` value: `numeric` or `text`.
  pub const fn attribute(self) -> &'static str {
    match self {
      Self::Numeric => "numeric",
      Self::Text => "text",
    }
  }

  /// Numeric codes keep ASCII digits; text codes keep letters and digits.
  pub fn allows(self, ch: char) -> bool {
    match self {
      Self::Numeric => ch.is_ascii_digit(),
      Self::Text => ch.is_alphanumeric(),
    }
  }
}

/// Keeps the characters `input_mode` allows, up to `length` of them, so typed
/// or pasted text such as `"123-456"` becomes a code.
pub fn input_otp_sanitize(value: &str, length: usize, input_mode: InputOtpInputMode) -> String {
  value.chars().filter(|ch| input_mode.allows(*ch)).take(length).collect()
}

/// Classes for the root: base classes, dimmed when `disabled`, then `class`
/// merged over them.
pub fn input_otp_class(disabled: bool, class: &str) -> String {
  merge_classes(
    classes([Some(INPUT_OTP_BASE_CLASS), disabled.then_some(INPUT_OTP_DISABLED_CLASS)]),
    class,
  )
}

/// Classes for a group of slots, with `class` merged over them.
pub fn input_otp_group_class(class: &str) -> String {
  merge_classes(classes([Some(INPUT_OTP_GROUP_BASE_CLASS)]), class)
}

/// Classes for one slot: base classes, a ring when `invalid` (destructive) or
/// `active`, muted colors when `disabled`, then `class` merged over them.
pub fn input_otp_slot_class(active: bool, invalid: bool, disabled: bool, class: &str) -> String {
  merge_classes(
    classes([
      Some(INPUT_OTP_SLOT_BASE_CLASS),
      Some(if invalid {
        INPUT_OTP_SLOT_INVALID_CLASS
      } else if active {
        INPUT_OTP_SLOT_ACTIVE_CLASS
      } else {
        "border-input"
      }),
      Some(if disabled { INPUT_OTP_SLOT_DISABLED_CLASS } else { "bg-background text-foreground" }),
    ]),
    class,
  )
}

fn input_otp_slot_display(value: Option<char>) -> String {
  value.map(|ch| ch.to_string()).unwrap_or_default()
}

/// Classes for the separator between groups, with `class` merged over them.
pub fn input_otp_separator_class(class: &str) -> String {
  merge_classes(classes([Some(INPUT_OTP_SEPARATOR_BASE_CLASS)]), class)
}

/// Classes for the transparent native input laid over the slots, with `class`
/// merged over them.
pub fn input_otp_hidden_input_class(class: &str) -> String {
  merge_classes(classes([Some(INPUT_OTP_HIDDEN_INPUT_BASE_CLASS)]), class)
}

#[derive(Clone, Copy)]
struct InputOtpContext {
  value: Controllable<String>,
  length: usize,
  disabled: bool,
  invalid: bool,
}

fn use_input_otp(part: &str) -> InputOtpContext {
  use_root_context::<Signal<InputOtpContext>>(part, "InputOtp").cloned()
}

/// The root of a one-time code of `length` characters: it owns the code
/// (RFC 0077). Pass `value` to control it, or `default_value` to start it;
/// `on_value_change` hears every change the user makes either way. The slots
/// show it and `InputOtpHiddenInput` takes the typing.
#[component]
pub fn InputOtp(
  length: usize,
  #[props(default)] value: ReadSignal<Option<String>>,
  #[props(default)] default_value: String,
  #[props(default)] on_value_change: Option<EventHandler<String>>,
  #[props(default)] disabled: bool,
  #[props(default)] invalid: bool,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let value = use_controllable(move || value.cloned(), move || default_value, on_value_change);
  let context = InputOtpContext { value, length, disabled, invalid };
  // `length`, `disabled`, and `invalid` may change, so the context is
  // refreshed on every render.
  let mut shared = use_context_provider(|| Signal::new(context));
  let stale = *shared.peek();
  if (stale.length, stale.disabled, stale.invalid) != (length, disabled, invalid) {
    shared.set(context);
  }
  let class = input_otp_class(disabled, &class);

  rsx! {
    div {
      class,
      role: "group",
      "data-dxui-otp": "",
      "aria-disabled": disabled.to_string(),
      "aria-invalid": invalid.to_string(),
      "data-disabled": disabled.to_string(),
      "data-invalid": invalid.to_string(),
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn InputOtpGroup(#[props(default)] class: String, children: Element) -> Element {
  let class = input_otp_group_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

/// Shows the character at `index`, counting from zero. The first empty slot
/// or the last slot of a full code is active. `disabled` affects only this slot.
#[component]
pub fn InputOtpSlot(
  index: usize,
  #[props(default)] disabled: bool,
  #[props(default)] class: String,
) -> Element {
  let otp = use_input_otp("InputOtpSlot");
  let code = otp.value.get();
  let filled = code.chars().count();
  let slot = otp_slots(&code, otp.length, filled.min(otp.length.saturating_sub(1)))
    .into_iter()
    .find(|slot| slot.index == index);
  let value = slot.as_ref().and_then(|slot| slot.value);
  let disabled = disabled || otp.disabled;
  let active = slot.is_some_and(|slot| slot.active) && !disabled;
  let invalid = otp.invalid;
  let class = input_otp_slot_class(
    active,
    invalid,
    disabled,
    &with_density(density_control_class(use_density()), &class),
  );
  let display = input_otp_slot_display(value);

  rsx! {
    div {
      class,
      role: "presentation",
      "data-dxui-otp-slot": "",
      "data-index": index.to_string(),
      "data-active": active.to_string(),
      "data-disabled": disabled.to_string(),
      "data-invalid": invalid.to_string(),
      span {
        "aria-hidden": "true",
        {display}
      }
    }
  }
}

#[component]
pub fn InputOtpSeparator(
  #[props(default)] class: String,
  #[props(default = String::from("-"))] content: String,
) -> Element {
  let class = input_otp_separator_class(&class);

  rsx! {
    div {
      class,
      role: "presentation",
      "aria-hidden": "true",
      {content}
    }
  }
}

/// The transparent input over the slots that takes the typing, a paste, or
/// an autofill, keeping the characters `input_mode` allows. Name it with
/// `aria-label` or `aria-labelledby`.
#[component]
pub fn InputOtpHiddenInput(
  #[props(default)] name: Option<String>,
  #[props(default)] input_mode: InputOtpInputMode,
  #[props(default = Some(String::from("one-time-code")))] autocomplete: Option<String>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
  let otp = use_input_otp("InputOtpHiddenInput");
  let class = input_otp_hidden_input_class(&class);
  let inputmode = input_mode.attribute();
  let value = otp.value.get();
  let current = value.clone();
  let length = otp.length;
  let scope_id = use_input_otp_filter();

  rsx! {
    input {
      r#type: "text",
      class,
      value,
      name,
      inputmode,
      autocomplete,
      disabled: otp.disabled,
      "aria-invalid": otp.invalid.to_string(),
      "data-length": length.to_string(),
      "data-dxui-otp-input": scope_id,
      oninput: move |event: FormEvent| {
        let next = input_otp_sanitize(&event.value(), length, input_mode);
        if next != current {
          otp.value.set(next);
        }
      },
      ..attributes,
    }
  }
}

/// Runs the filter script for the input's lifetime and returns the value for
/// its `data-dxui-otp-input` attribute.
fn use_input_otp_filter() -> String {
  let scope_id = use_hook(|| format!("dxui-otp-{}", next_element_id()));
  let effect_scope_id = scope_id.clone();

  use_effect(move || {
    let script = input_otp_filter_script::start();
    // A send error means the page already finished the script; nothing to track.
    let _ = script.send(effect_scope_id.as_str());
  });

  scope_id
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  fn slots() -> Element {
    rsx! {
      for index in 0..4 {
        InputOtpSlot { key: "{index}", index }
      }
      InputOtpHiddenInput { "aria-label": "Code" }
    }
  }

  #[test]
  fn ssr_slots_show_the_default_code_and_mark_the_next_slot() {
    fn app() -> Element {
      rsx! { InputOtp { length: 4, default_value: "12", {slots()} } }
    }
    let html = render(app);

    assert!(html.contains(r#"value="12""#), "{html}");
    assert!(html.contains(r#"data-length="4""#));
    assert!(html.contains("data-dxui-otp="), "{html}");
    assert_eq!(html.matches("data-dxui-otp-slot=").count(), 4);
    assert!(!html.contains(" data-otp-selected="));
    assert!(!html.contains(" data-otp-caret="));
    assert_eq!(html.matches(r#"data-active="true""#).count(), 1);
    assert!(html.contains(r#"data-index="2" data-active="true""#), "{html}");
  }

  #[test]
  fn ssr_a_full_controlled_code_keeps_the_last_slot_active() {
    fn app() -> Element {
      rsx! { InputOtp { length: 4, value: "1234", default_value: "1", {slots()} } }
    }
    let html = render(app);

    assert!(html.contains(r#"value="1234""#));
    assert!(html.contains(r#"data-index="3" data-active="true""#), "{html}");
  }

  #[test]
  fn a_slot_outside_its_root_renders_nothing() {
    fn app() -> Element {
      rsx! {
        p { "before" }
        InputOtpSlot { index: 0 }
        p { "after" }
      }
    }

    assert_eq!(render(app), "<p>before</p><p>after</p>");
  }
  #[test]
  fn root_class_reflects_disabled_state() {
    let actual = input_otp_class(true, "w-full");

    assert!(actual.contains(INPUT_OTP_BASE_CLASS));
    assert!(actual.contains(INPUT_OTP_DISABLED_CLASS));
    assert!(actual.ends_with("w-full"));
  }

  #[test]
  fn root_focus_outline_can_be_overridden_without_changing_the_offset() {
    let class = input_otp_class(false, "");
    assert!(class.contains("focus-within:outline-2"));
    assert!(class.contains("focus-within:outline-offset-4"));
    assert!(class.contains("focus-within:outline-[color:var(--dxui-focus,var(--foreground))]"));

    // Avoid adding a test-only color to scoped Tailwind scans.
    let color = concat!("focus-within:outline-", "primary");
    let custom = input_otp_class(false, color);
    assert!(custom.contains("focus-within:outline-2"));
    assert!(custom.contains("focus-within:outline-offset-4"));
    assert!(custom.ends_with(color));
    assert!(!custom.contains("--dxui-focus"));
  }

  #[test]
  fn slot_class_reflects_active_invalid_and_disabled_state() {
    let actual = input_otp_slot_class(true, true, true, "h-12");

    assert_eq!(
      actual,
      format!(
        "{} border-destructive ring-2 ring-destructive cursor-not-allowed bg-muted text-muted-foreground h-12",
        INPUT_OTP_SLOT_BASE_CLASS.replace(" h-10", "")
      )
    );
    // The invalid border replaces the active one; both set the border color.
    assert!(!actual.contains(INPUT_OTP_SLOT_ACTIVE_CLASS));
    assert!(actual.contains(INPUT_OTP_SLOT_INVALID_CLASS));
    assert!(actual.contains(INPUT_OTP_SLOT_DISABLED_CLASS));
    assert!(actual.ends_with("h-12"));
    assert!(input_otp_slot_class(true, false, false, "").contains(INPUT_OTP_SLOT_ACTIVE_CLASS));
    assert!(input_otp_slot_class(false, false, false, "").contains("border-input bg-background"));
  }

  #[test]
  fn input_mode_maps_to_native_attribute() {
    assert_eq!(InputOtpInputMode::Numeric.attribute(), "numeric");
    assert_eq!(InputOtpInputMode::Text.attribute(), "text");
  }

  #[test]
  fn sanitize_keeps_allowed_characters_up_to_the_length() {
    assert_eq!(input_otp_sanitize("123-4567", 6, InputOtpInputMode::Numeric), "123456");
    assert_eq!(input_otp_sanitize("12a", 6, InputOtpInputMode::Numeric), "12");
    assert_eq!(input_otp_sanitize("ab-1 c", 6, InputOtpInputMode::Text), "ab1c");
    assert_eq!(input_otp_sanitize("1234", 0, InputOtpInputMode::Numeric), "");
  }

  #[test]
  fn exposes_otp_helpers_for_component_users() {
    let value = otp_apply_paste_filtered("", 0, "1a2", 4, |ch| ch.is_ascii_digit());
    let slots = otp_slots(&value, 4, 2);

    assert_eq!(value, "12");
    assert_eq!(slots.len(), 4);
    assert!(otp_is_complete("1234", 4));
  }
}
