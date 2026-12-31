use dioxus::prelude::*;
use dioxus_shadcn::{
  CalendarDateTime, CalendarTime, DateTimePickerInput, DateTimeWheel, Label, TimePicker,
  format_date_time, format_time,
};

#[component]
pub fn DateTimePickerWheelDemo(#[props(default)] zh: bool) -> Element {
  let initial = CalendarDateTime::unchecked(2026, 10, 15, 14, 30, 0);
  let mut date_time = use_signal(|| Some(initial));
  let out_of_range = date_time().is_some_and(|dt| !(2020..=2035).contains(&dt.date.year));
  let mut standalone_time = use_signal(|| CalendarTime::unchecked(9, 15, 0));

  // A repeat pick leaves the value unchanged. Remount only the field to discard its draft.
  let mut input_key = use_signal(|| false);
  let input = rsx! {
    DateTimePickerInput {
      key: "{input_key}",
      id: "dt-wheel-input",
      // Keep keyboard focus and invalid input distinct on 0.11.0.
      class: "focus-visible:ring-0 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--dxui-focus,var(--foreground))] focus-visible:transition-none motion-reduce:transition-none in-[[data-dxui-motion=off]]:transition-none forced-colors:aria-[invalid=true]:border-dashed",
      value: date_time(),
      invalid: out_of_range,
      placeholder: if zh { "年-月-日 时:分" } else { "YYYY-MM-DD HH:MM" },
      on_value_change: move |next| date_time.set(next),
    }
  };

  rsx! {
    div { class: "grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,1fr)_auto]",
      div { class: "grid grid-cols-1 gap-3",
        div { class: "grid max-w-xs gap-2",
          Label { r#for: "dt-wheel-input", if zh { "输入或滚动选择日期和时间" } else { "Type or scroll to select a date and time" } }
          {input}
        }
        if !out_of_range {
          DateTimeWheel {
            // The separator in 0.11.0 also needs to wrap before the hour.
            class: "justify-center [&>div[aria-hidden]]:basis-full [&>div[aria-hidden]]:h-px",
            value: date_time().unwrap_or(initial),
            min_year: 2020,
            max_year: 2035,
            year_label: if zh { "年" } else { "Year" },
            month_label: if zh { "月" } else { "Month" },
            day_label: if zh { "日" } else { "Day" },
            hour_label: if zh { "小时" } else { "Hour" },
            minute_label: if zh { "分钟" } else { "Minute" },
            on_value_change: move |dt| {
              if date_time() == Some(dt) {
                input_key.toggle();
              } else {
                date_time.set(Some(dt));
              }
            },
          }
        }
        p { role: "status", class: "text-sm text-muted-foreground tabular-nums",
          if out_of_range {
            if zh { "请输入 2020 至 2035 年之间的日期" } else { "Choose a year from 2020 to 2035" }
          } else if let Some(dt) = date_time() {
            if zh { "已选时间：" } else { "Selected: " }
            span { class: "inline-block", "{format_date_time(dt, false)}" }
          } else if zh { "未选择日期和时间" } else { "No date and time selected" }
        }
      }
      div { class: "grid grid-cols-1 content-start gap-3",
        p { class: "text-sm font-medium", if zh { "单独选择时间" } else { "Time only" } }
        TimePicker {
          value: standalone_time(),
          include_seconds: true,
          hour_label: if zh { "小时" } else { "Hour" },
          minute_label: if zh { "分钟" } else { "Minute" },
          second_label: if zh { "秒" } else { "Second" },
          on_value_change: move |t| standalone_time.set(t),
        }
        p { role: "status", class: "text-sm text-muted-foreground tabular-nums",
          if zh { "时间：" } else { "Time: " }
          "{format_time(standalone_time(), true)}"
        }
      }
    }
  }
}
