# Date Picker

Date Picker combines a trigger, a value and an anchored calendar dialog.
The app owns the selection. `DatePickerInput` parses typed dates.

## Source Copy

```bash
dxui add date-picker
```

This creates Date Picker and its Calendar dependency:

```text
src/components/ui/date_picker.rs
src/components/ui/calendar.rs
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.11", default-features = false, features = ["date-picker"] }
```

```rust
use dioxus_shadcn::{DatePicker, DatePickerContent, DatePickerTrigger, DatePickerValue};
```

## API Surface

- `DatePicker { id, open, default_open, on_open_change, children }`
- `DatePickerTrigger { invalid, disabled, class, children }`
- `DatePickerValue { placeholder, class, children }`
- `DatePickerContent { side, align, side_offset, dismiss, class, children }`
- `DatePickerInput { value, order, placeholder, invalid, disabled, on_value_change, class }`
- `DateOrder`, `parse_date(text, order)`, `format_date(date, order)`
- `DatePickerPrimitiveConfig`
- `DatePickerDismissBehavior`, `DatePickerSide`, `DatePickerAlign`

Class helpers:

- `date_picker_trigger_class(invalid, class)`
- `date_picker_value_class(class)`
- `date_picker_content_class(class)`
- `date_picker_input_class(invalid, class)`

## Behavior

`DatePicker` owns whether the calendar is open and links the trigger and
content, which must sit inside it (see
[RFC 0077](../rfcs/0077-component-owned-state.md)); its `id` names the
trigger, for a `Label`. The selected date, the focused date, and the visible
month stay with the app, which builds the Calendar from them; make the
Calendar keyboard-managed (see [Calendar](calendar.md#keyboard-behavior)).
Closing on a pick is app code too, so control `open`:

```rust
let mut open = use_signal(|| false);

rsx! {
  DatePicker { id: "due-date-trigger", open: open(), on_open_change: move |next| open.set(next),
    DatePickerTrigger { DatePickerValue { "{label}" } }
    DatePickerContent {
      Calendar {
        // CalendarDay { focused, on_key_move, on_select: move |date| {
        //   selected.set(Some(date));
        //   open.set(false);
        // }, ... }
      }
    }
  }
}
```

- Clicking the trigger toggles the calendar.
- `DatePickerValue` displays its children. Pass the placeholder as both
  the prop and the child when empty. After a pick, pass the formatted
  date as the child and omit the placeholder prop.
- Both examples open on the selection or the initial date. Browsing
  changes only the focus date. Escape preserves the last selection.
- Content is placed next to the trigger on `side` (default `Bottom`) with `align`
  (default `Center`) and `side_offset` (default `4`), flipping and shifting like
  Popover.
- Opening moves focus to the Calendar's focused day (marked
  `data-dxui-autofocus`), or to the first focusable element. Tab and Shift+Tab
  wrap inside the content.
- Escape and outside interactions close it per `dismiss` (default
  `DismissBehavior::popover_default()`). Closing returns focus to the trigger
  unless an outside click already moved focus to another control.
- Choosing a date is app code: store it in `on_select` and close the picker.

The Web renderer is covered by `npm run verify:runtime-interactions` and the
Desktop renderer by `npm run verify:desktop-interactions`, and the iOS
Simulator by `npm run verify:mobile-interactions`, and an Android emulator by
`npm run verify:android-interactions`.

### Typed dates

Both languages use month/day/year in this example. Enter `02/29/2028`
and open the calendar. Changing the page language preserves the date.

Now type `02/29/2027`. The calendar still opens on the last valid date.
Escape preserves the draft. Press Enter on February 29, 2028 to restore
it. The example changes the text field's key only when you pick the
same date again, since the `value` prop stays the same.

`DatePickerInput` is a text field for typing a date, controlled by
`value: Option<CalendarDate>`. Share the value with the calendar, and put the
trigger beside it as an icon button with an `aria-label`:

```rust
DatePickerInput {
  "aria-label": "Start date",
  order: DateOrder::MonthDayYear,
  value: selected(),
  on_value_change: move |date| selected.set(date),
}
```

`parse_date(text, order)` reads three numbers separated by `-`, `/`, `.`, or
spaces: a four-digit first number is ISO year-month-day in any order, and
otherwise `DateOrder` (`YearMonthDay`, `MonthDayYear`, or `DayMonthYear`)
decides. Years need four digits, and impossible dates such as February 30
are rejected. The input keeps the text being typed, calls `on_value_change`
with a date once the text parses or with `None` when cleared, marks text that
does not parse with `aria-invalid` without clearing it, and on blur rewrites
a valid date with `format_date`. The placeholder defaults to the order's
pattern (see [RFC 0064](../rfcs/0064-typed-date-input.md)).

## Raised panels

With the development components and stylesheet, set
`data-dxui-surface="raised"` on a wrapper for a stronger edge and shadow.
`DatePickerContent` uses the control radius.

## Accessibility Notes

In the development version, press Escape to see the keyboard outline
return to the trigger. Try `02/29/2027` and `02/29/2028` in the text
field. In forced colors the invalid date has a dashed border, separate
from the solid focus outline. Set `--dxui-focus` on a parent to change
the outline color. The examples include these styles for 0.11.0.
For copied source, refresh `date_picker.rs` and rebuild Tailwind.

The development version bounds the open panel to the viewport with
8 px of clearance on each side. Tall panels scroll internally. On
0.11.0, pass `w-max max-h-[calc(100dvh-16px)] max-w-[calc(100vw-16px)] overflow-auto`
to `DatePickerContent`.

The trigger uses button semantics with `aria-haspopup="dialog"` and
expanded/invalid state. Content uses dialog semantics with focus entry, Tab
containment, and focus return, and takes the trigger's name through `aria-labelledby` (see [RFC 0055](../rfcs/0055-open-state-accessibility-audit.md)).
`DatePickerInput` handles parsing. Pass `invalid: true` for additional
rules such as a booking deadline.

Use native date inputs when platform-native mobile behavior is the priority.
Use Calendar directly for always-visible date grids. Use Date Picker when a
visual calendar should open from a compact form control.
