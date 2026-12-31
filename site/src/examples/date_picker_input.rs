use dioxus::prelude::*;
use dioxus_shadcn::{
  Calendar, CalendarBody, CalendarCaption, CalendarDate, CalendarDay, CalendarGrid, CalendarHead,
  CalendarHeadCell, CalendarHeader, CalendarMonth, CalendarNav, CalendarRow, CalendarWeekday,
  DateOrder, DatePicker, DatePickerContent, DatePickerInput, DatePickerTrigger, Label, UiDensity,
  calendar_month_grid, calendar_move_date, use_density,
};

#[component]
pub fn DatePickerInputDemo(#[props(default)] zh: bool) -> Element {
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
  let target = if touch { "relative after:absolute after:-inset-px" } else { "" };
  let grid = calendar_month_grid(month, CalendarWeekday::Sunday, None, selected(), None, None, &[]);

  // A repeat pick leaves the value unchanged. Remount only the field to discard its draft.
  let mut input_key = use_signal(|| false);
  let input = rsx! {
    DatePickerInput {
      key: "{input_key}",
      class: "min-w-0 flex-[1_1_9rem] px-1.5 {control} focus-visible:outline-offset-2 forced-colors:aria-[invalid=true]:border-dashed",
      id: "date-picker-input-field",
      order: DateOrder::MonthDayYear,
      placeholder: if zh { "月/日/年" } else { "MM/DD/YYYY" },
      value: selected(),
      on_value_change: move |date: Option<CalendarDate>| {
        selected.set(date);
        if let Some(date) = date {
          focused.set(date);
        }
      },
    }
  };

  rsx! {
    DatePicker {
      id: "date-picker-input-trigger",
      open: open(),
      on_open_change: move |next| {
        if next {
          focused.set(selected().unwrap_or(initial));
        }
        open.set(next);
      },
      div { class: "grid max-w-xs gap-2",
        Label { r#for: "date-picker-input-field", if zh { "开始日期" } else { "Start date" } }
        div { class: "flex flex-wrap gap-2",
          {input}
          div { class: "ms-auto w-11 shrink-0",
            DatePickerTrigger { class: "{target} {control} focus-visible:outline-offset-2",
              "aria-label": if zh { "打开日历" } else { "Open the calendar" },
              svg {
                class: "size-4",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                path { d: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4" }
              }
            }
          }
        }
      }
      DatePickerContent { class: "w-max max-h-[calc(100dvh-16px)] max-w-[calc(100vw-16px)] overflow-auto",
        Calendar {
          CalendarHeader {
            CalendarCaption { id: "date-picker-input-caption", "aria-live": "polite",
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
          CalendarGrid { "aria-labelledby": "date-picker-input-caption",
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
                        if selected() == Some(date) {
                          input_key.toggle();
                        } else {
                          selected.set(Some(date));
                        }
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
