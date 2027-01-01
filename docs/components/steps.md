# Steps

Steps shows where the user is in a process, such as checkout or onboarding,
as numbered steps joined by a line.

## Source Copy

```bash
dxui add steps
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["steps"] }
```

## API Surface

- `Steps`
- `StepsOrientation`
- `Step`
- `StepStatus`
- `steps_class`
- `step_class`
- `step_track_class`
- `step_indicator_class`
- `step_label_class`

```rust
rsx! {
  Steps {
    Step { status: StepStatus::Complete, "Cart" }
    Step { status: StepStatus::Current, "Shipping" }
    Step { "Payment" }
  }
}
```

`StepStatus` is `Complete` (primary circle), `Current` (primary ring), or
`Upcoming` (muted, the default); the line is primary up to the current step.
The list numbers the steps with a CSS counter. `StepsOrientation::Horizontal`
is the default; `Vertical` stacks the steps with the labels beside the
circles. The app owns which step is current. Use a vertical list
for detailed labels. Keep actions in a wrapping row outside the list.

In the workspace version, long labels wrap inside the step and
vertical labels follow the reading direction. Horizontal number
circles shrink with their track. Switch to a vertical list when a
column can no longer fit one number. Refresh `steps.rs` in source
copies and rebuild Tailwind to pick up the updated classes.

## Accessibility Notes

`Steps` is an `ol`, so assistive technology reads the step count and order.
The current step sets `aria-current="step"`, a complete step adds visually
hidden "(completed)" text, and the numbered circles and line are
`aria-hidden`. In the workspace version, set `lang: "zh"` on each
`Step` to use "（已完成）". The language of a parent element does
not select the translation. Version 0.11.0 uses English. Provide
buttons or links for navigation and announce the new step when
focus stays on a separate action.
