//! Interactive cases for scripts/controls-verify.mjs, also built from CLI copies.
use dioxus::prelude::*;
use dioxus_shadcn::{
  Calendar, CalendarDate, CalendarDay, CalendarGrid, CalendarHead, CalendarHeadCell, CalendarRow,
  CalendarSelect, CalendarWeekday, Carousel, CarouselIndicator, ColorPicker, ColorPickerSize,
  ColorSwatchOption, DensityProvider, Join, JoinOrientation, NavigationOrientation, NumberInput,
  NumberInputSize, RadioGroup, RadioGroupItem, TextRotate, Toggle, ToggleGroup, ToggleGroupItem,
  ToggleVariant, Toolbar, ToolbarButton, ToolbarToggle, UiDensity, calendar_move_date,
};

fn main() {
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  let mut mounted = use_signal(|| false);
  let mut second = use_signal(|| false);
  let mut period = use_signal(|| 210_u64);
  let mut count = use_signal(|| 2);
  let mut controlled = use_signal(|| false);
  let mut pause = use_signal(|| true);

  rsx! {
    button { id: "visit", onclick: move |_| mounted.toggle(), "Visit or leave" }
    button { id: "second", onclick: move |_| second.toggle(), "Second instance" }
    button { id: "control", onclick: move |_| controlled.toggle(), "Controlled" }
    button { id: "hover", onclick: move |_| pause.toggle(), "Pause on hover" }
    for delay in [0, 210, 270] {
      button { id: "delay-{delay}", onclick: move |_| period.set(delay), "{delay} ms" }
    }
    for n in 0..=3 {
      button { id: "items-{n}", onclick: move |_| count.set(n), "{n} items" }
    }
    div { id: "scope",
      if mounted() {
        TextRotate {
          id: "primary",
          interval_ms: period(),
          items: (0..count()).map(|n| format!("Item {n}")).collect::<Vec<_>>(),
          index: controlled().then_some(1),
          pause_on_hover: pause(),
        }
      }
    }
    if second() {
      TextRotate { id: "other", interval_ms: 160, items: vec!["A".into(), "B".into()] }
    }
    ColorEditor {}
    TouchFields {}
    JoinedTargets {}
  }
}

#[component]
fn JoinedTargets() -> Element {
  let mut selected = use_signal(|| 0);
  rsx! {
    div { id: "joined", class: "flex items-start gap-4 p-4",
      for orientation in [JoinOrientation::Horizontal, JoinOrientation::Vertical] {
        Join { key: "{orientation:?}", orientation,
          for page in [1, 2] {
            button {
              key: "{page}", class: "size-11 rounded-md border",
              "aria-pressed": (selected() == page).to_string(),
              onclick: move |_| selected.set(page),
              "{page}"
            }
          }
        }
      }
    }
  }
}

#[component]
fn TouchFields() -> Element {
  let mut quantity = use_signal(|| 0.0);
  let mut steps = use_signal(|| 0);
  let mut touch = use_signal(|| false);
  let mut selected = use_signal(|| 1);
  rsx! {
    button { id: "touch", onclick: move |_| touch.toggle(), "Touch density" }
    div { id: "targets", class: "grid gap-2 p-4", "data-number-commits": "{steps}",
      DensityProvider { density: if touch() { UiDensity::Touch } else { UiDensity::Comfortable },
        for size in [ColorPickerSize::Sm, ColorPickerSize::Md] {
          ColorPicker {
            key: "{size:?}",
            size,
            value: "#123456",
            swatches: vec![ColorSwatchOption::new("Blue", "#00F")],
          }
        }
        for size in [NumberInputSize::Xs, NumberInputSize::Sm, NumberInputSize::Md] {
          NumberInput {
            key: "{size:?}",
            size,
            value: quantity(),
            on_value_change: move |next| quantity.set(next),
            on_value_commit: move |_| steps += 1,
          }
        }
        Calendar {
          CalendarSelect {
            "aria-label": "Day", value: selected().to_string(),
            onchange: move |event: FormEvent| {
              if let Ok(day) = event.value().parse() {
                selected.set(day);
              }
            },
            for day in 1..=7 {
              option { key: "{day}", value: "{day}", "{day}" }
            }
          }
          CalendarGrid { "aria-label": "November",
            CalendarHead {
              for day in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
                CalendarHeadCell { key: "{day}", "{day}" }
              }
            }
            CalendarRow {
              for day in 1..=7 {
                CalendarDay {
                  key: "{day}", date: CalendarDate::unchecked(2026, 11, day),
                  selected: selected() == day,
                  focused: selected() == day,
                  on_key_move: move |key| {
                    let date = CalendarDate::unchecked(2026, 11, day);
                    let next = calendar_move_date(date, key, CalendarWeekday::Sunday);
                    if next.month == 11 && next.day <= 7 {
                      selected.set(next.day);
                    }
                  },
                  on_select: move |date: CalendarDate| selected.set(date.day),
                  "{day}"
                }
              }
            }
          }
        }
        div { id: "short-toggles", class: "flex gap-2",
          Toggle { "B" }
          Toggle { variant: ToggleVariant::Outline, "I" }
          ToggleGroup { "aria-label": "Script",
            ToggleGroupItem { value: "sub", "x" }
            ToggleGroupItem { value: "sup", class: "min-w-16", "y" }
          }
        }
        Toolbar { "aria-label": "Tools",
          ToolbarButton { "Fit" }
          ToolbarToggle { "G" }
          ToolbarButton { class: "min-w-16", "Wide" }
        }
        Carousel { count: 3, class: "flex", "aria-label": "Steps",
          for index in 0..3 {
            CarouselIndicator { key: "{index}", index, "aria-label": "Step {index + 1}" }
          }
        }
        div { class: "grid gap-8 py-4",
          for orientation in [NavigationOrientation::Vertical, NavigationOrientation::Horizontal] {
            RadioGroup { key: "{orientation:?}", orientation, "aria-label": "{orientation:?}",
              RadioGroupItem { value: "first", "aria-label": "First" }
              RadioGroupItem { value: "middle", "aria-label": "Disabled", disabled: true }
              RadioGroupItem { value: "last", "aria-label": "Last" }
            }
          }
        }
      }
    }
  }
}

#[component]
fn ColorEditor() -> Element {
  let mut value = use_signal(|| "#112233".to_string());
  let mut commits = use_signal(Vec::<String>::new);
  let mut clearable = use_signal(|| false);
  rsx! {
    div { id: "editor",
      ColorPicker {
        id: "hex",
        value: value(),
        allow_empty: clearable(),
        swatches: vec![ColorSwatchOption::new("Red", "#F00")],
        on_value_change: move |next| value.set(next),
        on_value_commit: move |next| commits.write().push(next),
      }
      output { id: "preview", "{value}" }
      output { id: "commits", "{commits.read().len()} {commits.read().join(\",\")}" }
      button { id: "clearable", onclick: move |_| clearable.toggle(), "Allow empty" }
      button { id: "reset", onclick: move |_| value.set("#778899".into()), "Reset" }
    }
  }
}
