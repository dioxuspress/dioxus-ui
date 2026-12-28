use dioxus::prelude::*;
use dioxus_shadcn::{
  Calendar, CalendarBody, CalendarCaption, CalendarDate, CalendarDay, CalendarGrid, CalendarHead,
  CalendarHeadCell, CalendarHeader, CalendarMonth, CalendarNav, CalendarRow, CalendarWeekday,
  UiDensity, calendar_month_grid, calendar_move_date, use_density,
};

#[component]
pub fn CalendarMonthDemo(#[props(default)] zh: bool) -> Element {
  let mut focused = use_signal(|| CalendarDate::unchecked(2026, 10, 15));
  let mut selected = use_signal(|| CalendarDate::unchecked(2026, 10, 15));
  let month = CalendarMonth::unchecked(focused().year, focused().month);
  let weekdays = if zh {
    ["日", "一", "二", "三", "四", "五", "六"]
  } else {
    ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
  };
  // Keep the seven columns separate on 0.11.0 as well.
  let touch = use_density() == UiDensity::Touch;
  let day_size = if touch {
    "w-11 min-w-0 max-w-full justify-self-center"
  } else {
    "max-w-full justify-self-center"
  };
  let nav_size = if touch { "size-11" } else { "size-8" };
  let grid =
    calendar_month_grid(month, CalendarWeekday::Sunday, None, Some(selected()), None, None, &[]);

  rsx! {
    Calendar {
      CalendarHeader {
        CalendarCaption { id: "calendar-month-caption", "aria-live": "polite",
          if zh { "{month.year}年{month.month}月" } else { "{month.year}-{month.month:02}" }
        }
        CalendarNav {
          for (step, label, symbol) in [(-1, if zh { "上个月" } else { "Previous month" }, "‹"), (1, if zh { "下个月" } else { "Next month" }, "›")] {
            button {
              key: "{step}", r#type: "button", "aria-label": label,
              class: "{nav_size} rounded-md text-xl hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring",
              onclick: move |_| focused.set(focused().add_months(step)),
              "{symbol}"
            }
          }
        }
      }
      CalendarGrid { "aria-labelledby": "calendar-month-caption",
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
                  class: day_size,
                  date: day.date,
                  selected: day.selected,
                  outside_month: day.outside_month,
                  focused: day.date == focused(),
                  on_key_move: move |key| {
                    let next = calendar_move_date(day.date, key, CalendarWeekday::Sunday);
                    focused.set(next);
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
    p { role: "status", class: "mt-3 text-sm text-muted-foreground tabular-nums",
      if zh { "已选日期：" } else { "Selected: " }
      span { class: "inline-block", "{selected().year}-{selected().month:02}-{selected().day:02}" }
    }
  }
}
