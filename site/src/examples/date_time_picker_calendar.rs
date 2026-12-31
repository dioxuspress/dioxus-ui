use dioxus::prelude::*;
use dioxus_shadcn::{
  Button, ButtonSize, ButtonVariant, Calendar, CalendarBody, CalendarDate, CalendarDateTime,
  CalendarDay, CalendarGrid, CalendarHead, CalendarHeadCell, CalendarHeader, CalendarMonth,
  CalendarRow, CalendarSelect, CalendarTime, CalendarWeekday, DateTimePicker,
  DateTimePickerContent, DateTimePickerTrigger, DateTimePickerValue, Label, TimePicker, UiDensity,
  calendar_clamp_date, calendar_month_grid, calendar_move_date, format_date_time, use_density,
};

#[component]
pub fn DateTimePickerCalendarDemo(#[props(default)] zh: bool) -> Element {
  let mut open = use_signal(|| false);
  let initial = CalendarDateTime::unchecked(2026, 10, 15, 14, 30, 0);
  let mut focused = use_signal(|| initial.date);
  let mut value = use_signal(|| initial);
  let first = CalendarDate::unchecked(2020, 1, 1);
  let last = CalendarDate::unchecked(2035, 12, 31);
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
  let select_size = if touch { "h-11 min-h-11 min-w-11" } else { "" };
  let min_height = if touch { "min-h-11" } else { "min-h-10" };
  let grid =
    calendar_month_grid(month, CalendarWeekday::Sunday, None, Some(value().date), None, None, &[]);
  let formatted = format_date_time(value(), false);

  rsx! {
    DateTimePicker {
      id: "dt-calendar-trigger",
      open: open(),
      on_open_change: move |next| {
        if next {
          focused.set(value().date);
        }
        open.set(next);
      },
      div { class: "grid max-w-xs gap-2",
        Label { r#for: "dt-calendar-trigger", if zh { "会议时间" } else { "Meeting time" } }
        DateTimePickerTrigger { class: "h-auto {min_height} px-2 {control} focus-visible:outline-offset-2",
          DateTimePickerValue { class: "whitespace-normal", "{formatted}" }
        }
      }
      DateTimePickerContent { class: "w-max max-h-[calc(100dvh-16px)] max-w-[calc(100vw-16px)] overflow-auto",
        div { class: "flex flex-col gap-3 p-[min(0.75rem,12px)] sm:flex-row sm:items-start",
          Calendar { class: "border-0 p-0".to_string(),
            CalendarHeader {
              div { class: "flex w-full flex-wrap items-center gap-2",
                CalendarSelect {
                  class: "flex-auto {select_size} {control}",
                  "aria-label": if zh { "年" } else { "Year" },
                  value: month.year.to_string(),
                  onchange: move |event: FormEvent| {
                    if let Ok(year) = event.value().parse::<i32>() {
                      focused.set(calendar_clamp_date(year, month.month, focused().day));
                    }
                  },
                  for y in first.year..=last.year {
                    option { key: "{y}", value: "{y}", selected: y == month.year, "{y}" }
                  }
                }
                CalendarSelect {
                  class: "flex-auto {select_size} {control}",
                  "aria-label": if zh { "月" } else { "Month" },
                  value: month.month.to_string(),
                  onchange: move |event: FormEvent| {
                    if let Ok(m) = event.value().parse::<u8>() {
                      focused.set(calendar_clamp_date(month.year, m, focused().day));
                    }
                  },
                  for m in 1..=12_u8 {
                    option { key: "{m}", value: "{m}", selected: m == month.month, "{m:02}" }
                  }
                }
              }
            }
            CalendarGrid { "aria-label": if zh { format!("会议日期，{}年{}月", month.year, month.month) } else { format!("Meeting date, {}-{:02}", month.year, month.month) },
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
                        disabled: day.date < first || day.date > last,
                        selected: day.selected,
                        outside_month: day.outside_month,
                        focused: day.date == focused(),
                        on_key_move: move |key| {
                          let next = calendar_move_date(day.date, key, CalendarWeekday::Sunday);
                          focused.set(next.clamp(first, last));
                        },
                        on_select: move |date| {
                          focused.set(date);
                          value.set(CalendarDateTime::new(date, value().time));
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
          div { class: "flex flex-col items-center gap-2 border-t border-border pt-3 sm:border-s sm:border-t-0 sm:ps-3 sm:pt-0",
            TimePicker {
              value: value().time,
              hour_label: if zh { "小时" } else { "Hour" },
              minute_label: if zh { "分钟" } else { "Minute" },
              minute_step: 5,
              on_value_change: move |time: CalendarTime| {
                value.set(CalendarDateTime::new(value().date, time));
              },
            }
            div { class: "flex w-full justify-end gap-2 pt-1",
              Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| {
                  value.set(initial);
                  focused.set(initial.date);
                },
                if zh { "重置" } else { "Reset" }
              }
              Button {
                size: ButtonSize::Sm,
                onclick: move |_| open.set(false),
                if zh { "完成" } else { "Done" }
              }
            }
          }
        }
      }
    }
  }
}
