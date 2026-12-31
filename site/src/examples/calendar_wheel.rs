use dioxus::prelude::*;
use dioxus_shadcn::{
  Calendar, CalendarBody, CalendarDate, CalendarDay, CalendarGrid, CalendarHead, CalendarHeadCell,
  CalendarHeader, CalendarMonth, CalendarRow, CalendarSelect, CalendarWeekday, CalendarWheel,
  UiDensity, calendar_clamp_date, calendar_month_grid, calendar_move_date, use_density,
};

#[component]
pub fn CalendarWheelDemo(#[props(default)] zh: bool) -> Element {
  let mut selected = use_signal(|| CalendarDate::unchecked(2026, 10, 15));
  let mut focused = use_signal(|| CalendarDate::unchecked(2026, 10, 15));
  let first = CalendarDate::unchecked(1990, 1, 1);
  let last = CalendarDate::unchecked(2040, 12, 31);
  let month = CalendarMonth::unchecked(focused().year, focused().month);
  let weekdays = if zh {
    ["日", "一", "二", "三", "四", "五", "六"]
  } else {
    ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
  };
  // Keep the same focus, selection and Touch targets on 0.11.0.
  let control = "focus-visible:ring-0 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-0 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none";
  let touch = use_density() == UiDensity::Touch;
  let day_size = if touch {
    "w-11 min-w-0 max-w-full justify-self-center relative after:absolute after:inset-0"
  } else {
    "max-w-full justify-self-center"
  };
  let day_class = format!("{day_size} {control}");
  let selected_class = format!("{day_class} relative before:absolute before:bottom-1 before:h-0.5 before:w-2.5 before:rounded-full before:bg-current forced-colors:before:[background-color:ButtonText] focus-visible:inset-ring focus-visible:inset-ring-background");
  let select_size = if touch { "h-11 min-h-11 min-w-11" } else { "" };
  let grid =
    calendar_month_grid(month, CalendarWeekday::Sunday, None, Some(selected()), None, None, &[]);

  rsx! {
    div { class: "flex max-w-full flex-wrap items-start justify-center gap-6",
      div { class: "grid max-w-full grid-cols-1 gap-2",
        p { class: "text-xs font-medium text-muted-foreground", if zh { "按年月浏览" } else { "Browse by year and month" } }
        Calendar {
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
          CalendarGrid { "aria-label": if zh { format!("{}年{}月", month.year, month.month) } else { format!("{}-{:02}", month.year, month.month) },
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
                        selected.set(date);
                        focused.set(date);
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
      div { class: "grid max-w-full grid-cols-1 gap-2",
        p { class: "text-xs font-medium text-muted-foreground", if zh { "滚动选择日期" } else { "Select with wheels" } }
        CalendarWheel {
          class: "[&>[role=listbox]]:focus-visible:ring-0 [&>[role=listbox]]:focus-visible:outline-solid [&>[role=listbox]]:focus-visible:outline-2 [&>[role=listbox]]:focus-visible:outline-offset-0 [&>[role=listbox]]:focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] motion-reduce:[&_.transition-transform]:transition-none in-[[data-dxui-motion=off]]:[&_.transition-transform]:transition-none",
          value: selected(),
          year_label: if zh { "年" } else { "Year" },
          month_label: if zh { "月" } else { "Month" },
          day_label: if zh { "日" } else { "Day" },
          min_year: first.year,
          max_year: last.year,
          on_value_change: move |date: CalendarDate| {
            selected.set(date);
            focused.set(date);
          },
        }
      }
    }
    p { role: "status", class: "mt-3 text-sm text-muted-foreground tabular-nums",
      if zh { "已选日期：" } else { "Selected: " }
      span { class: "inline-block", "{selected().year}-{selected().month:02}-{selected().day:02}" }
    }
  }
}
