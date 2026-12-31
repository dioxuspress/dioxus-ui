use dioxus::prelude::*;
use dioxus_shadcn::{
  Calendar, CalendarBody, CalendarCaption, CalendarDate, CalendarDay, CalendarGrid, CalendarHead,
  CalendarHeadCell, CalendarHeader, CalendarMonth, CalendarNav, CalendarRow, CalendarWeekday,
  DatePicker, DatePickerContent, DatePickerTrigger, DatePickerValue, Label, UiDensity,
  calendar_month_grid, calendar_move_date, use_density,
};

#[component]
pub fn DatePickerBasicDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let initial = CalendarDate::unchecked(2026, 10, 15);
  let mut focused = use_signal(|| initial);
  let mut selected = use_signal(|| None::<CalendarDate>);
  let month = CalendarMonth::unchecked(focused().year, focused().month);
  let weekdays = if zh {
    ["日", "一", "二", "三", "四", "五", "六"]
  } else {
    ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
  };
  // Keep the same focus, selection and Touch targets on 0.11.0.
  let control = "focus-visible:ring-0 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
  let touch = use_density() == UiDensity::Touch;
  let day_size = if touch {
    "w-11 min-w-0 max-w-full justify-self-center relative after:absolute after:inset-0"
  } else {
    "max-w-full justify-self-center"
  };
  let day_class = format!("{day_size} {control}");
  let selected_class = format!("{day_class} relative before:absolute before:bottom-1 before:h-0.5 before:w-2.5 before:rounded-full before:bg-current forced-colors:before:[background-color:ButtonText] focus-visible:inset-ring focus-visible:inset-ring-background");
  let nav_size = if touch { "size-11 relative after:absolute after:inset-0" } else { "size-8" };
  let grid = calendar_month_grid(month, CalendarWeekday::Sunday, None, selected(), None, None, &[]);
  let placeholder = if zh { "选择日期" } else { "Pick a date" };

  rsx! {
    DatePicker {
      id: "date-picker-basic-trigger",
      open: open(),
      on_open_change: move |next| {
        if next {
          focused.set(selected().unwrap_or(initial));
        }
        open.set(next);
      },
      div { class: "grid max-w-xs gap-2",
        Label { r#for: "date-picker-basic-trigger", if zh { "截止日期" } else { "Due date" } }
        DatePickerTrigger { class: "px-2 {control} focus-visible:outline-offset-2",
          if let Some(date) = selected() {
            DatePickerValue { "{date.year}-{date.month:02}-{date.day:02}" }
          } else {
            DatePickerValue { placeholder, "{placeholder}" }
          }
        }
      }
      DatePickerContent { class: "w-max max-h-[calc(100dvh-16px)] max-w-[calc(100vw-16px)] overflow-auto",
        Calendar {
          CalendarHeader {
            CalendarCaption { id: "date-picker-basic-caption", "aria-live": "polite",
              if zh { "{month.year}年{month.month}月" } else { "{month.year}-{month.month:02}" }
            }
            CalendarNav {
              for (step, label, symbol) in [(-1, if zh { "上个月" } else { "Previous month" }, "‹"), (1, if zh { "下个月" } else { "Next month" }, "›")] {
                button {
                  key: "{step}", r#type: "button", "aria-label": label,
                  class: "{nav_size} rounded-md text-xl hover:bg-accent {control}",
                  onclick: move |_| focused.set(focused().add_months(step)),
                  "{symbol}"
                }
              }
            }
          }
          CalendarGrid { "aria-labelledby": "date-picker-basic-caption",
            CalendarHead {
              for (index, name) in weekdays.into_iter().enumerate() {
                CalendarHeadCell { key: "{index}", class: "max-w-full justify-self-center", "{name}" }
              }
            }
            CalendarBody {
              for week in grid.weeks {
                CalendarRow {
                  for day in week {
                    CalendarDay {
                      key: "{day.date.year}-{day.date.month}-{day.date.day}",
                      class: if day.selected { selected_class.as_str() } else { day_class.as_str() },
                      date: day.date,
                      selected: day.selected,
                      outside_month: day.outside_month,
                      focused: day.date == focused(),
                      on_key_move: move |key| {
                        let next = calendar_move_date(day.date, key, CalendarWeekday::Sunday);
                        focused.set(next);
                      },
                      on_select: move |date| {
                        focused.set(date);
                        selected.set(Some(date));
                        open.set(false);
                      },
                      span { class: "sr-only", "{day.date.year}-{day.date.month:02}-" }
                      "{day.date.day}"
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
}
