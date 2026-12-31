//! Calendar: styled parts for a month grid of dates, with month navigation and single
//! or range selection that the app controls.

use dioxus::core::provide_root_context;
use std::rc::Rc;

use crate::density::{use_density, with_density};
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
pub use dioxus_shadcn_primitives::{
  CalendarDate, CalendarDateTime, CalendarDay as CalendarPrimitiveDay, CalendarKeyMove,
  CalendarMonth, CalendarMonthGrid, CalendarRangeState, CalendarTime, CalendarWeekday,
  calendar_clamp_date, calendar_month_grid, calendar_move_date, calendar_range_state,
  days_in_month, format_date_time, format_time, is_leap_year, parse_date_time, parse_time,
};

const CALENDAR_BASE_CLASS: &str = "w-fit min-w-0 max-w-full rounded-md border border-border bg-background p-[min(0.75rem,12px)] text-foreground";
const CALENDAR_HEADER_BASE_CLASS: &str = "mb-3 flex flex-wrap items-center justify-between gap-2";
const CALENDAR_CAPTION_BASE_CLASS: &str = "text-sm font-medium";
const CALENDAR_NAV_BASE_CLASS: &str = "flex max-w-full items-center gap-1";
// A narrow date may need its entire width for two digits. The grid reserves
// two pixels on each edge for the outline, including after a keyboard move.
const CALENDAR_FOCUS_CLASS: &str = "focus-visible:outline-2 focus-visible:outline-offset-0 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))]";
const CALENDAR_MOTION_CLASS: &str = "transition-colors focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
const CALENDAR_NAV_BUTTON_BASE_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-md text-sm hover:bg-accent disabled:pointer-events-none disabled:opacity-50";
// Reserve 1.125rem per date and six 4px gaps. Scroll headings and weeks together.
const CALENDAR_GRID_BASE_CLASS: &str = "relative -m-[2px] grid grid-cols-[minmax(calc(7*1.125rem_+_24px),auto)] gap-1 overflow-x-auto scroll-p-[2px] p-[2px]";
const CALENDAR_HEAD_BASE_CLASS: &str = "grid grid-cols-7 gap-[4px]";
const CALENDAR_HEAD_CELL_BASE_CLASS: &str = "flex h-8 w-8 max-w-full justify-self-center items-center justify-center text-xs font-medium text-muted-foreground";
const CALENDAR_BODY_BASE_CLASS: &str = "grid gap-1";
const CALENDAR_ROW_BASE_CLASS: &str = "grid grid-cols-7 gap-[4px]";
const CALENDAR_DAY_BASE_CLASS: &str = "inline-flex h-8 w-8 max-w-full justify-self-center items-center justify-center rounded-md text-sm disabled:pointer-events-none disabled:opacity-50";
const CALENDAR_DAY_SELECTED_CLASS: &str = "bg-primary text-primary-foreground hover:bg-primary/90 relative before:absolute before:bottom-1 before:h-0.5 before:w-2.5 before:rounded-full before:bg-current forced-colors:before:[background-color:ButtonText] focus-visible:inset-ring focus-visible:inset-ring-background";
const CALENDAR_DAY_TODAY_CLASS: &str = "border border-input";
const CALENDAR_DAY_OUTSIDE_CLASS: &str = "text-muted-foreground";
const CALENDAR_DAY_RANGE_CLASS: &str = "bg-accent text-accent-foreground";
const CALENDAR_SELECT_BASE_CLASS: &str = "h-8 rounded-md border border-input bg-background px-2 text-sm font-medium text-foreground disabled:pointer-events-none disabled:opacity-50";
const CALENDAR_WHEEL_BASE_CLASS: &str = "inline-flex min-w-0 max-w-full items-center gap-[min(0.25rem,4px)] rounded-md border border-border bg-background p-[min(0.5rem,8px)] text-foreground";
const CALENDAR_WHEEL_COLUMN_BASE_CLASS: &str =
  "relative h-48 w-16 overflow-hidden rounded-md touch-pan-x touch-pinch-zoom select-none";

/// Which way a `CalendarNavButton` moves the month.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CalendarNavDirection {
  /// Back to the previous month.
  #[default]
  Previous,
  /// On to the next month.
  Next,
}

fn calendar_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_BASE_CLASS)]), class)
}

fn calendar_header_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_HEADER_BASE_CLASS)]), class)
}

fn calendar_caption_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_CAPTION_BASE_CLASS)]), class)
}

fn calendar_nav_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_NAV_BASE_CLASS)]), class)
}

fn calendar_nav_button_class(disabled: bool, class: &str) -> String {
  merge_classes(
    classes([
      Some(CALENDAR_NAV_BUTTON_BASE_CLASS),
      Some(CALENDAR_FOCUS_CLASS),
      Some(CALENDAR_MOTION_CLASS),
      disabled.then_some("pointer-events-none opacity-50"),
    ]),
    class,
  )
}

fn calendar_grid_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_GRID_BASE_CLASS)]), class)
}

fn calendar_head_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_HEAD_BASE_CLASS)]), class)
}

fn calendar_head_cell_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_HEAD_CELL_BASE_CLASS)]), class)
}

fn calendar_body_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_BODY_BASE_CLASS)]), class)
}

fn calendar_row_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_ROW_BASE_CLASS)]), class)
}

fn calendar_day_class(
  selected: bool,
  today: bool,
  outside_month: bool,
  disabled: bool,
  range_state: CalendarRangeState,
  class: &str,
) -> String {
  let in_range = matches!(
    range_state,
    CalendarRangeState::Start
      | CalendarRangeState::Middle
      | CalendarRangeState::End
      | CalendarRangeState::Single
  );

  merge_classes(
    classes([
      Some(CALENDAR_DAY_BASE_CLASS),
      Some(CALENDAR_FOCUS_CLASS),
      Some(CALENDAR_MOTION_CLASS),
      (!in_range && !selected).then_some("hover:bg-accent"),
      (in_range && !selected).then_some(CALENDAR_DAY_RANGE_CLASS),
      selected.then_some(CALENDAR_DAY_SELECTED_CLASS),
      today.then_some(CALENDAR_DAY_TODAY_CLASS),
      (outside_month && !selected && !in_range).then_some(CALENDAR_DAY_OUTSIDE_CLASS),
      disabled.then_some("pointer-events-none opacity-50"),
    ]),
    class,
  )
}

// Set when a day handles a navigation key, and taken by the day that becomes
// focused next, whether Dioxus reuses its element or mounts a new one.
#[derive(Clone, Copy)]
struct CalendarFocusPending(Signal<bool>);

/// Maps a key on a focused day to a calendar move: arrows move by a day or a
/// week, Page Up and Page Down by a month (a year with Shift), and Home and End
/// to the start and end of the week.
pub fn calendar_key_move(key: &Key, shift: bool) -> Option<CalendarKeyMove> {
  match key {
    Key::ArrowLeft => Some(CalendarKeyMove::PreviousDay),
    Key::ArrowRight => Some(CalendarKeyMove::NextDay),
    Key::ArrowUp => Some(CalendarKeyMove::PreviousWeek),
    Key::ArrowDown => Some(CalendarKeyMove::NextWeek),
    Key::PageUp if shift => Some(CalendarKeyMove::PreviousYear),
    Key::PageUp => Some(CalendarKeyMove::PreviousMonth),
    Key::PageDown if shift => Some(CalendarKeyMove::NextYear),
    Key::PageDown => Some(CalendarKeyMove::NextMonth),
    Key::Home => Some(CalendarKeyMove::StartOfWeek),
    Key::End => Some(CalendarKeyMove::EndOfWeek),
    _ => None,
  }
}

fn calendar_range_attribute(range_state: CalendarRangeState) -> &'static str {
  match range_state {
    CalendarRangeState::Outside => "outside",
    CalendarRangeState::Single => "single",
    CalendarRangeState::Start => "start",
    CalendarRangeState::Middle => "middle",
    CalendarRangeState::End => "end",
  }
}

#[component]
pub fn Calendar(#[props(default)] class: String, children: Element) -> Element {
  let class = calendar_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn CalendarHeader(#[props(default)] class: String, children: Element) -> Element {
  let class = calendar_header_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn CalendarCaption(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = calendar_caption_class(&class);

  rsx! {
    div {
      class,
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn CalendarNav(#[props(default)] class: String, children: Element) -> Element {
  let class = calendar_nav_class(&class);

  rsx! {
    div {
      class,
      {children}
    }
  }
}

#[component]
pub fn CalendarNavButton(
  #[props(default)] direction: CalendarNavDirection,
  #[props(default)] disabled: bool,
  #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  let size = if use_density() == UiDensity::Touch {
    "min-h-11 min-w-11 relative after:absolute after:inset-0"
  } else {
    ""
  };
  let class = calendar_nav_button_class(disabled, &with_density(size, &class));
  let label = match direction {
    CalendarNavDirection::Previous => "Go to previous month",
    CalendarNavDirection::Next => "Go to next month",
  };

  rsx! {
    button {
      r#type: "button",
      class,
      disabled,
      "aria-label": label,
      "data-direction": match direction {
        CalendarNavDirection::Previous => "previous",
        CalendarNavDirection::Next => "next",
      },
      onclick: move |event| {
        if let Some(handler) = onclick {
          handler.call(event);
        }
      },
      {children}
    }
  }
}

#[component]
pub fn CalendarGrid(
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  use_context_provider(|| CalendarFocusPending(Signal::new(false)));
  let class = calendar_grid_class(&class);

  rsx! {
    div {
      role: "grid",
      class,
      ..attributes,
      {children}
    }
  }
}

#[component]
pub fn CalendarHead(#[props(default)] class: String, children: Element) -> Element {
  let class = calendar_head_class(&class);

  rsx! {
    div {
      role: "row",
      class,
      {children}
    }
  }
}

#[component]
pub fn CalendarHeadCell(#[props(default)] class: String, children: Element) -> Element {
  let class = calendar_head_cell_class(&class);

  rsx! {
    div {
      role: "columnheader",
      class,
      {children}
    }
  }
}

#[component]
pub fn CalendarBody(#[props(default)] class: String, children: Element) -> Element {
  let class = calendar_body_class(&class);

  rsx! {
    div {
      role: "rowgroup",
      class,
      {children}
    }
  }
}

#[component]
pub fn CalendarRow(#[props(default)] class: String, children: Element) -> Element {
  // A keyed month change can briefly empty each row. Preserve its height
  // so scroll anchoring keeps controls below the grid under the pointer.
  let height = if use_density() == UiDensity::Touch { "min-h-11" } else { "min-h-8" };
  let class = calendar_row_class(&with_density(height, &class));

  rsx! {
    div {
      role: "row",
      class,
      {children}
    }
  }
}

/// With `on_key_move` the grid is one Tab stop: only the `focused` day has
/// `tabindex="0"`. Navigation keys report a `CalendarKeyMove`; the app applies
/// it with `calendar_move_date` and moves `focused`, and the newly focused day
/// takes DOM focus. Click calls `on_select`.
#[component]
pub fn CalendarDay(
  date: CalendarDate,
  #[props(default)] selected: bool,
  #[props(default)] today: bool,
  #[props(default)] outside_month: bool,
  #[props(default)] disabled: bool,
  #[props(default)] range_state: CalendarRangeState,
  #[props(default)] focused: bool,
  #[props(default)] on_key_move: Option<EventHandler<CalendarKeyMove>>,
  #[props(default)] on_select: Option<EventHandler<CalendarDate>>,
  #[props(default)] class: String,
  children: Element,
) -> Element {
  // A fixed minimum width lets one day cover the next in a narrow grid.
  let size = match (use_density(), today) {
    // Absolute offsets start at the padding edge, inside today's 1px border.
    (UiDensity::Touch, true) => "w-11 min-h-11 relative after:absolute after:-inset-px",
    (UiDensity::Touch, false) => "w-11 min-h-11 relative after:absolute after:inset-0",
    _ => "",
  };
  let class = calendar_day_class(
    selected,
    today,
    outside_month,
    disabled,
    range_state,
    &with_density(size, &class),
  );
  let keyboard_managed = on_key_move.is_some();
  // Standalone days without CalendarGrid share a fallback in this app.
  let CalendarFocusPending(mut pending) = use_hook(|| {
    try_consume_context().unwrap_or_else(|| {
      provide_root_context(CalendarFocusPending(Signal::new_in_scope(false, ScopeId::ROOT)))
    })
  });
  let mut mounted = use_signal(|| None::<Rc<MountedData>>);

  // Runs on mount (after `onmounted`) and whenever this element shows another
  // focused date, so it covers days that Dioxus reuses and days keyed by date
  // that mount when the month changes. Only a pending key move moves focus,
  // so rendering or app-driven changes to `focused` never steal it.
  use_effect(use_reactive((&focused, &date), move |(focused, _)| {
    // Reading the request here also consumes Home on Sunday, when
    // the focused date itself does not change.
    if !focused || !pending() {
      return;
    }
    pending.set(false);
    if let Some(element) = mounted.peek().clone() {
      spawn(async move {
        // A focus error means the day is hidden or gone; nothing to focus.
        let _ = element.set_focus(true).await;
      });
    }
  }));

  rsx! {
    button {
      r#type: "button",
      role: "gridcell",
      class,
      disabled,
      tabindex: keyboard_managed.then_some(if focused { "0" } else { "-1" }),
      "data-dxui-autofocus": (keyboard_managed && focused).then_some("true"),
      onmounted: move |event| mounted.set(Some(event.data())),
      onfocus: move |_| {
        // Native focus can leave a partially visible day clipped at the edge.
        if let Some(element) = mounted.peek().clone() {
          spawn(async move {
            use dioxus::html::{ScrollBehavior, ScrollLogicalPosition, ScrollToOptions};
            let _ = element.scroll_to_with_options(ScrollToOptions {
              behavior: ScrollBehavior::Instant,
              horizontal: ScrollLogicalPosition::Nearest,
              vertical: ScrollLogicalPosition::Nearest,
            }).await;
          });
        }
      },
      onkeydown: move |event| {
        let key_move = calendar_key_move(&event.key(), event.modifiers().shift());
        if let (Some(handler), Some(key_move)) = (on_key_move, key_move) {
          event.prevent_default();
          pending.set(true);
          handler.call(key_move);
        }
      },
      onclick: move |_| {
        if let Some(handler) = on_select {
          handler.call(date);
        }
      },
      "aria-disabled": disabled.to_string(),
      "aria-selected": selected.to_string(),
      "data-date": format!("{:04}-{:02}-{:02}", date.year, date.month, date.day),
      "data-outside-month": outside_month.to_string(),
      "data-range": calendar_range_attribute(range_state),
      "data-selected": selected.to_string(),
      "data-today": today.to_string(),
      {children}
    }
  }
}

/// Classes for a compact native `<select>` inside `CalendarHeader` for quick year/month jumps.
pub fn calendar_select_class(class: &str) -> String {
  merge_classes(
    classes([
      Some(CALENDAR_SELECT_BASE_CLASS),
      Some(CALENDAR_FOCUS_CLASS),
      Some(CALENDAR_MOTION_CLASS),
    ]),
    class,
  )
}

/// Classes for the `CalendarWheel` container.
pub fn calendar_wheel_class(class: &str) -> String {
  merge_classes(classes([Some(CALENDAR_WHEEL_BASE_CLASS)]), class)
}

/// Classes for a single `CalendarWheelColumn`.
pub fn calendar_wheel_column_class(class: &str) -> String {
  merge_classes(
    classes([Some(CALENDAR_WHEEL_COLUMN_BASE_CLASS), Some(CALENDAR_FOCUS_CLASS)]),
    class,
  )
}

/// Compact native `<select>` for jumping directly to a year or month in `CalendarHeader`.
#[component]
pub fn CalendarSelect(
  #[props(default)] value: String,
  #[props(default)] disabled: bool,
  #[props(default)] onchange: Option<EventHandler<FormEvent>>,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes, extends = select)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  // WebKit's native select can ignore min-height.
  let size = if use_density() == UiDensity::Touch { "h-11 min-h-11 min-w-11" } else { "" };
  let class = calendar_select_class(&with_density(size, &class));

  rsx! {
    select {
      class,
      value,
      disabled,
      onchange: move |event| {
        if let Some(handler) = onchange {
          handler.call(event);
        }
      },
      ..attributes,
      {children}
    }
  }
}

fn wheel_step_index(current: usize, delta: isize, len: usize) -> usize {
  if len == 0 {
    return 0;
  }
  let max = (len - 1) as isize;
  (current as isize + delta).clamp(0, max) as usize
}

/// A single vertical drum/wheel column supporting mouse wheel, pointer swipe,
/// item click, and keyboard (`ArrowUp` / `ArrowDown` / `PageUp` / `PageDown` /
/// `Home` / `End`) selection.
#[component]
pub fn CalendarWheelColumn(
  label: String,
  items: Vec<String>,
  selected_index: usize,
  #[props(default)] on_select: Option<EventHandler<usize>>,
  #[props(default)] class: String,
) -> Element {
  let len = items.len();
  let clamped = if len == 0 { 0 } else { selected_index.min(len - 1) };
  // Anchor the stack at mid-column. Each equal row's center is an odd
  // number of half-rows from the top, even after the text size changes.
  let offset = (len > 0).then(|| {
    let half_rows = 2 * clamped + 1;
    format!("transform: translateY(calc(-50% * {half_rows} / {len}));")
  });
  let class = calendar_wheel_column_class(&class);
  let mut wheel_acc = use_signal(|| 0.0_f64);
  let mut drag_start_y = use_signal(|| None::<f64>);
  let mut dragged = use_signal(|| false);

  let emit_step = move |delta: isize| {
    if len == 0 {
      return;
    }
    let next = wheel_step_index(clamped, delta, len);
    if let Some(handler) = on_select.filter(|_| next != clamped) {
      handler.call(next);
    }
  };

  rsx! {
    div {
      role: "listbox",
      "aria-label": "{label}",
      tabindex: "0",
      class,
      onwheel: move |event| {
        event.prevent_default();
        let dy = event.delta().strip_units().y;
        let next_acc = wheel_acc() + dy;
        let step_px = 20.0;
        if next_acc >= step_px {
          wheel_acc.set(0.0);
          emit_step(1);
        } else if next_acc <= -step_px {
          wheel_acc.set(0.0);
          emit_step(-1);
        } else {
          wheel_acc.set(next_acc);
        }
      },
      onpointerdown: move |event| {
        dragged.set(false);
        drag_start_y.set(Some(event.client_coordinates().y));
      },
      onpointermove: move |event| {
        if let Some(start_y) = drag_start_y() {
          let current_y = event.client_coordinates().y;
          let diff = start_y - current_y;
          if diff.abs() >= 24.0 {
            let steps = (diff / 24.0).trunc() as isize;
            dragged.set(true);
            drag_start_y.set(Some(start_y - steps as f64 * 24.0));
            emit_step(steps);
          }
        }
      },
      onpointerup: move |_| drag_start_y.set(None),
      onpointercancel: move |_| drag_start_y.set(None),
      onpointerleave: move |_| drag_start_y.set(None),
      onkeydown: move |event| {
        let delta = match event.key() {
          Key::ArrowUp => Some(-1),
          Key::ArrowDown => Some(1),
          Key::PageUp => Some(-5),
          Key::PageDown => Some(5),
          Key::Home => Some(-(clamped as isize)),
          Key::End => Some((len.saturating_sub(1) as isize) - (clamped as isize)),
          _ => None,
        };
        if let Some(delta) = delta {
          event.prevent_default();
          emit_step(delta);
        }
      },
      div {
        class: "pointer-events-none absolute inset-x-0.5 top-1/2 h-8 -translate-y-1/2 rounded-md border border-border bg-accent/50",
        "aria-hidden": "true",
      }
      div {
        class: "relative top-1/2 transition-transform duration-150 ease-out motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none",
        style: offset,
        for (idx, item) in items.iter().enumerate() {
          {
            let is_selected = idx == clamped;
            let item_class = if is_selected {
              "relative z-10 flex h-8 w-full items-center justify-center text-sm font-semibold text-foreground tabular-nums"
            } else {
              "relative z-10 flex h-8 w-full items-center justify-center text-sm text-muted-foreground tabular-nums hover:text-foreground"
            };
            rsx! {
              button {
                key: "{idx}-{item}",
                r#type: "button",
                role: "option",
                tabindex: "-1",
                "aria-selected": is_selected.to_string(),
                "data-selected": is_selected.to_string(),
                class: item_class,
                onclick: move |_| {
                  // A click on the original option can follow a completed drag.
                  if dragged() {
                    dragged.set(false);
                    return;
                  }
                  if let Some(handler) = on_select {
                    handler.call(idx);
                  }
                },
                "{item}"
              }
            }
          }
        }
      }
      div {
        class: "pointer-events-none absolute inset-x-0 top-0 h-12 bg-linear-to-b from-background to-transparent",
        "aria-hidden": "true",
      }
      div {
        class: "pointer-events-none absolute inset-x-0 bottom-0 h-12 bg-linear-to-t from-background to-transparent",
        "aria-hidden": "true",
      }
    }
  }
}

/// Three-column Year / Month / Day scroll-wheel date picker that clamps days
/// automatically when changing months or leap years.
#[component]
pub fn CalendarWheel(
  value: CalendarDate,
  #[props(default = 1950)] min_year: i32,
  #[props(default = 2050)] max_year: i32,
  #[props(default = "Year".to_string())] year_label: String,
  #[props(default = "Month".to_string())] month_label: String,
  #[props(default = "Day".to_string())] day_label: String,
  #[props(default)] on_value_change: Option<EventHandler<CalendarDate>>,
  #[props(default)] class: String,
) -> Element {
  let max_year = max_year.max(min_year);
  let clamped_year = value.year.clamp(min_year, max_year);
  let clamped_month = value.month.clamp(1, 12);
  let max_day = days_in_month(clamped_year, clamped_month);
  let clamped_day = value.day.clamp(1, max_day);

  let years: Vec<String> = (min_year..=max_year).map(|y| format!("{y:04}")).collect();
  let months: Vec<String> = (1..=12).map(|m| format!("{m:02}")).collect();
  let days: Vec<String> = (1..=max_day).map(|d| format!("{d:02}")).collect();

  let year_index = (clamped_year - min_year) as usize;
  let month_index = (clamped_month - 1) as usize;
  let day_index = (clamped_day - 1) as usize;
  let class = calendar_wheel_class(&class);

  let emit_date = move |year: i32, month: u8, day: u8| {
    if let Some(handler) = on_value_change {
      handler.call(calendar_clamp_date(year, month, day));
    }
  };

  rsx! {
    div {
      class,
      "data-calendar-wheel": "",
      CalendarWheelColumn {
        label: year_label,
        items: years,
        selected_index: year_index,
        class: "w-20 min-w-[2.5rem]".to_string(),
        on_select: move |idx| emit_date(min_year + idx as i32, clamped_month, clamped_day),
      }
      CalendarWheelColumn {
        label: month_label,
        items: months,
        selected_index: month_index,
        on_select: move |idx| emit_date(clamped_year, (idx + 1) as u8, clamped_day),
      }
      CalendarWheelColumn {
        label: day_label,
        items: days,
        selected_index: day_index,
        on_select: move |idx| emit_date(clamped_year, clamped_month, (idx + 1) as u8),
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn calendar_rows_reserve_day_height_during_month_changes() {
    let mut dom = VirtualDom::new(|| {
      rsx! {
        CalendarRow {}
        crate::DensityProvider { density: UiDensity::Touch,
          CalendarRow {}
          CalendarRow { class: "min-h-9" }
        }
      }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for height in ["min-h-8", "min-h-11", "min-h-9"] {
      assert_eq!(html.matches(height).count(), 1, "{html}");
    }
  }

  #[test]
  fn calendar_touch_sizes_respect_grid_columns_and_caller_overrides() {
    let mut dom = VirtualDom::new(|| {
      rsx! {
        crate::DensityProvider { density: crate::UiDensity::Touch,
          CalendarDay { date: CalendarDate::unchecked(2026, 10, 13), "13" }
          CalendarDay { date: CalendarDate::unchecked(2026, 10, 14), class: "w-9 max-w-9 min-h-9", "14" }
        }
      }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let days: Vec<_> = html.split("class=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
    assert_eq!(days.len(), 2);
    for class in ["w-11", "max-w-full", "min-h-11"] {
      assert!(days[0].split_whitespace().any(|c| c == class), "{html}");
      assert!(!days[1].split_whitespace().any(|c| c == class), "{html}");
    }
    assert!(!html.contains("min-w-11"), "{html}");
  }

  #[test]
  fn calendar_controls_keep_focus_separate_from_selection() {
    for control in [
      calendar_day_class(false, false, false, false, CalendarRangeState::Outside, ""),
      calendar_nav_button_class(false, ""),
      calendar_select_class(""),
      calendar_wheel_column_class(""),
    ] {
      assert!(control.contains("focus-visible:outline-2"), "{control}");
      assert!(control.contains("var(--dxui-focus,"), "{control}");
      assert!(!control.contains("focus-visible:ring-"), "{control}");
    }
    let custom = calendar_day_class(
      true,
      false,
      false,
      false,
      CalendarRangeState::Single,
      "focus-visible:outline-foreground",
    );
    assert!(custom.contains("focus-visible:outline-2"));
    assert!(custom.contains("focus-visible:outline-foreground"));
    assert!(!custom.contains("var(--dxui-focus,"));
  }

  #[test]
  fn calendar_day_class_reflects_states() {
    let actual =
      calendar_day_class(true, true, true, false, CalendarRangeState::Single, "font-semibold");

    assert!(actual.contains(CALENDAR_DAY_BASE_CLASS));
    assert!(actual.contains(CALENDAR_DAY_SELECTED_CLASS));
    assert!(actual.contains(CALENDAR_DAY_TODAY_CLASS));
    assert!(!actual.contains(CALENDAR_DAY_OUTSIDE_CLASS));
    assert!(actual.ends_with("font-semibold"));
    let outside = calendar_day_class(false, false, true, false, CalendarRangeState::Outside, "");
    assert!(outside.contains(CALENDAR_DAY_OUTSIDE_CLASS));
    let range = calendar_day_class(false, false, true, false, CalendarRangeState::Start, "");
    assert!(range.contains(CALENDAR_DAY_RANGE_CLASS));
    assert!(!range.contains(CALENDAR_DAY_OUTSIDE_CLASS));
  }

  #[test]
  fn calendar_key_move_maps_navigation_keys() {
    assert_eq!(calendar_key_move(&Key::ArrowLeft, false), Some(CalendarKeyMove::PreviousDay));
    assert_eq!(calendar_key_move(&Key::ArrowDown, false), Some(CalendarKeyMove::NextWeek));
    assert_eq!(calendar_key_move(&Key::PageUp, false), Some(CalendarKeyMove::PreviousMonth));
    assert_eq!(calendar_key_move(&Key::PageDown, true), Some(CalendarKeyMove::NextYear));
    assert_eq!(calendar_key_move(&Key::End, false), Some(CalendarKeyMove::EndOfWeek));
    assert_eq!(calendar_key_move(&Key::Enter, false), None);
  }

  #[test]
  fn calendar_range_attribute_maps_states() {
    assert_eq!(calendar_range_attribute(CalendarRangeState::Middle), "middle");
  }

  #[test]
  fn calendar_primitives_are_reexported() {
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(CalendarDate::unchecked(2024, 6, 1).weekday(), CalendarWeekday::Saturday);
    assert_eq!(calendar_clamp_date(2025, 2, 31), CalendarDate::unchecked(2025, 2, 28));
  }

  #[test]
  fn wheel_offset_uses_the_clamped_row_center_and_skips_empty_lists() {
    let mut dom = VirtualDom::new(|| {
      rsx! {
        CalendarWheelColumn { label: "Empty", items: vec![], selected_index: usize::MAX }
        CalendarWheelColumn {
          label: "Two",
          items: vec!["A".to_string(), "B".to_string()],
          selected_index: usize::MAX,
        }
      }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(html.matches("translateY(").count(), 1);
    assert!(html.contains("translateY(calc(-50% * 3 / 2))"), "{html}");
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
  }

  #[test]
  fn calendar_wheel_and_select_ssr_render() {
    let mut vdom = VirtualDom::new(|| {
      rsx! {
        CalendarSelect { "aria-label": "Year", value: "2026".to_string(),
          option { value: "2026", "2026" }
        }
        CalendarWheel { value: CalendarDate::unchecked(2026, 10, 15) }
      }
    });
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains(r#"data-calendar-wheel="""#));
    assert!(html.contains(r#"aria-label="Year""#));
    assert!(html.contains(r#"aria-label="Month""#));
    assert!(html.contains(r#"aria-label="Day""#));
  }
}
