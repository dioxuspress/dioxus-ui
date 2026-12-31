# Calendar

Calendar provides controlled styled parts for date grids, with pure date
helpers for month grid generation, date movement, and range classification.
Both modes have the same helpers; the app owns the date-grid state.

## Source Copy

```bash
dxui add calendar
```

This creates:

```text
src/components/ui/calendar.rs
src/components/ui/calendar_grid.rs
```

`calendar_grid.rs` is a copy of the primitives' date module, and
`calendar.rs` re-exports it under the names crate mode uses: `CalendarDate`,
`CalendarMonth`, `CalendarWeekday`, `CalendarMonthGrid`,
`CalendarPrimitiveDay`, `CalendarRangeState`, `CalendarKeyMove`,
`calendar_month_grid`, `calendar_move_date`, `calendar_range_state`,
`days_in_month`, and `is_leap_year`. The examples on this page build in a
copied app. The source tab imports the calendar parts from `calendar`,
`use_density` from `density` and `UiDensity` from `utils`.

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["calendar"] }
```

```rust
use dioxus_shadcn::{
  Calendar, CalendarDate, CalendarDay, CalendarMonth, CalendarRangeState, CalendarWeekday,
  calendar_month_grid, calendar_move_date,
};
```

## API Surface

- `Calendar { class, children }`
- `CalendarHeader { class, children }`
- `CalendarCaption { class, children }`
- `CalendarNav { class, children }`
- `CalendarNavButton { direction, disabled, onclick, class, children }`
- `CalendarGrid { class, children }`
- `CalendarHead { class, children }`
- `CalendarHeadCell { class, children }`
- `CalendarBody { class, children }`
- `CalendarRow { class, children }`
- `CalendarDay { date, selected, today, outside_month, disabled, range_state, focused, on_key_move, on_select, class, children }`
- `CalendarSelect { value, disabled, onchange, class, children }` (compact native `<select>` for Year/Month dropdown jumps inside `CalendarHeader`)
- `CalendarWheelColumn { label, items, selected_index, on_select, class }` (vertical wheel column with mouse wheel, pointer swipe, click, and keyboard navigation)
- `CalendarWheel { value, min_year, max_year, year_label, month_label, day_label, on_value_change, class }` (three-column Year / Month / Day wheel picker)

Types the props and helpers use:

- `CalendarNavDirection` (`CalendarNavButton`'s `direction`)
- `CalendarKeyMove` (the `on_key_move` payload)
- `CalendarMonth`, `CalendarWeekday`, `CalendarMonthGrid`, `CalendarPrimitiveDay`
- `CalendarTime`, `CalendarDateTime`

Primitive helpers:

- `calendar_month_grid(...)`
- `calendar_move_date(...)`
- `calendar_clamp_date(year, month, day)`
- `calendar_key_move(key, shift)`
- `calendar_range_state(...)`
- `days_in_month(year, month)`
- `is_leap_year(year)`

## Keyboard Behavior

In the development version, move from October 15 to 16 with
ArrowRight. The outline follows focus. The 15th stays selected
until you press Enter or Space. A short bar marks the selection,
even in forced colors or when the outline is on the same day.
The month buttons, selects and wheel columns use the same 2 px
outline. It uses `--foreground` by default. Set `--dxui-focus`
on the calendar to change it. Leave 2 px of room around each
control. The examples supply these styles for 0.11.0.

The development version of `CalendarWheelColumn` uses vertical swipes
for selection. Start a page scroll outside the wheel. Dragging two
steps and releasing keeps both steps. A new tap still picks an option.

In the workspace version the selection stays centered when text
size, Tailwind spacing or column height changes. Keep all options
in a column the same height. Reduced motion or an ancestor with
`data-dxui-motion="off"` makes a change immediate. This applies to
`CalendarWheel`, `TimePicker` and `DateTimeWheel`. The published
0.11.0 implementation assumes 32 px rows in a 192 px column.
The development `CalendarWheel` shrinks with its parent and keeps
at least 2.5rem for the year. Use `grid-cols-1` when placing it in
a single-column grid so the track can shrink too. Refresh `calendar.rs`
and rebuild Tailwind in source copies.

The visible month, focused date, and selected date stay controlled by the app.
Pass `on_key_move` to every day to make the grid keyboard-managed:

```rust
let mut focused = use_signal(|| CalendarDate::unchecked(2026, 10, 15));
let mut selected = use_signal(|| None::<CalendarDate>);
let month = CalendarMonth::unchecked(focused().year, focused().month);

// Inside the week loop over `calendar_month_grid(month, ...)`:
rsx! {
  CalendarDay {
    date: day.date,
    selected: day.selected,
    outside_month: day.outside_month,
    focused: day.date == focused(),
    on_key_move: move |key_move| {
      focused.set(calendar_move_date(day.date, key_move, CalendarWeekday::Sunday));
    },
    on_select: move |date| {
      selected.set(Some(date));
      focused.set(date);
    },
    "{day.date.day}"
  }
}
```

- Only the `focused` day has `tabindex="0"`, so the grid is one Tab stop.
- ArrowLeft and ArrowRight move by a day, ArrowUp and ArrowDown by a week,
  Page Up and Page Down by a month (a year with Shift), and Home and End to the
  start and end of the week. `calendar_key_move` exposes the mapping.
- After a navigation key, the day that becomes `focused` takes DOM focus,
  whether Dioxus reuses its element or mounts a new one (days keyed by date).
  Changing `focused` from app code without a key press does not move focus,
  so a calendar never steals focus on render.
- Click, Enter, and Space call `on_select` with the day's date.
- In the development version each `CalendarGrid` handles its own key
  requests. Repeating Home or End leaves no pending move for a later
  dropdown or wheel change. Standalone days share one fallback per app.
- `CalendarNavButton` accepts `onclick` for month navigation.
- Deriving the month from `focused` keeps one Tab stop in view. To browse
  without changing the selection, set `focused` to `focused().add_months(1)`
  or `focused().add_months(-1)`. The CLI copy includes the date helpers.
- Moving onto a disabled date leaves focus on a disabled button, which cannot
  take focus. Skip disabled dates in the app when that matters.

## Accessibility Notes

In the development version, Touch days are 44 px high at the default
root size. The bordered calendar needs 358 px for seven 44 px days,
six gaps and padding. In less room each day narrows to its column.
The development grid reserves 1.125rem per date plus six 4 px
gaps. Below that width, weekdays and dates scroll horizontally
together. A focused date scrolls just far enough to show the
whole button. Leave the grid
scrollable when overriding its classes. Let year and month selects
wrap with `flex flex-wrap` on their parent and `flex-auto` on each
select. `CalendarRow` reserves the usual day height while a month
changes, so a wheel below the grid stays in place. If you change
day height, set the same minimum height on the row.

On 0.11.0, pass `w-11 min-w-0 max-w-full justify-self-center` to
`CalendarDay` in Touch and `max-w-full justify-self-center` to
`CalendarHeadCell`. Rebuild Tailwind after updating a copied calendar.

Calendar exposes grid, row, columnheader, and gridcell roles. Selection and
disabled state render `aria-selected` and `aria-disabled`; today, outside-month,
and range state render only `data-today`, `data-outside-month`, and
`data-range`. Keyboard-managed days use roving tabindex and move DOM focus with
the focused date. Arrow keys follow visual left and right; right-to-left
mirroring is not implemented.

`CalendarGrid` and `CalendarCaption` pass through attributes, so give the
caption an `id` and point the grid's `aria-labelledby` at it (see [RFC
0040](../rfcs/0040-composite-widget-names.md)).
