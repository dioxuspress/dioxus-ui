# Input OTP

Input OTP provides controlled visual slots for one-time-code inputs plus a
native input part for forms, mobile keyboards, and assistive technology.

## Source Copy

```bash
dxui add input-otp
```

## Crate Feature

```toml
dioxus-shadcn = { version = "0.13", default-features = false, features = ["input-otp"] }
```

## API Surface

- `InputOtp`
- `InputOtpGroup`
- `InputOtpSlot`
- `InputOtpSeparator`
- `InputOtpHiddenInput`
- `InputOtpInputMode`
- `OtpSlotState`
- `otp_slots`
- `otp_slots_with_disabled`
- `otp_is_complete`
- `otp_insert_char`
- `otp_insert_char_filtered`
- `otp_delete_char`
- `otp_apply_paste`
- `otp_apply_paste_filtered`
- `otp_next_index`
- `otp_previous_index`
- `otp_clamp_value`
- `input_otp_sanitize`
- `input_otp_class`
- `input_otp_group_class`
- `input_otp_slot_class`
- `input_otp_separator_class`
- `input_otp_hidden_input_class`

## Value Changes

`InputOtp` owns the code
([RFC 0077](../rfcs/0077-component-owned-state.md)). Give it the code
`length`; it starts from `default_value`, or follows `value` when the app
controls it, and `on_value_change` hears every change with the cleaned code.
Each `InputOtpSlot` shows the character at its `index`, and
`InputOtpHiddenInput` takes the typing:

```rust
rsx! {
  Label { r#for: "code", "Verification code" }
  InputOtp { length: 6, on_value_change: move |code: String| verify(&code),
    InputOtpGroup { class: "min-w-0 flex-1",
      for index in 0..6 {
        InputOtpSlot { key: "{index}", index, class: "min-w-0 flex-1" }
      }
    }
    InputOtpHiddenInput { id: "code" }
  }
}
```

- `input_otp_sanitize` keeps the characters the input mode allows, up to
  `length`. Numeric keeps ASCII digits and Text keeps letters and digits, so
  a pasted `123-456` becomes `123456`.
- Typing, pasting and Backspace use the native input's caret and selection.
  Returning with Tab can select the whole code. Backspace then clears it.
  In the left-to-right example, press ArrowRight to move to the end,
  then Shift+ArrowLeft to select just the last character. In a
  right-to-left field, try Shift+ArrowRight from the end.
- In the current source, click or tap the leading half of a digit to
  insert before it. The center and trailing half place the caret after
  it. The sides reverse in RTL. Pressing the separator puts the caret
  between groups. Any empty slot takes you to the end of the entered
  code. Version 0.11.0 uses the transparent input's text spacing.
- The first empty slot is active, or the last slot when the
  code is full. `disabled` and `invalid` on the root reach every slot and the
  input; `disabled` on a slot disables that slot alone.
- The parts must be inside `InputOtp`; otherwise they render nothing and log
  which root they are missing.
- A page script filters the native value before Dioxus reads it, so a
  rejected character never stays in the input for Backspace to remove.
  In the current source, pasting `5-` before `3` in `1234` leaves the
  caret after `5`. Typing `9` then gives `125934`. Only the first
  `length` allowed characters survive, even when editing a full code.
  In 0.11.0 filtering moves the caret to the end.
- A disabled input fires no event.

## Accessibility Notes

Input OTP should be paired with a visible `Label` and app-owned description or
error text when needed. Name the input with `aria-labelledby` or `id` and a
`Label`; both parts pass through global attributes. `InputOtpHiddenInput`
renders a native text input with `inputmode` and optional
`autocomplete="one-time-code"` so forms, screen readers, and mobile OTP
keyboards have a real control.

Render the input inside `InputOtp` so it covers every slot. A tap on any
slot focuses the same input. The slots show the digits, caret and
selection. Keep validation, submission and resend timers in the app.

Pair `Label` and `InputOtpHiddenInput` with `r#for` and `id` so clicking
the label focuses the code. In a narrow row, let groups and slots share
the available width with `min-w-0 flex-1`. In Touch density the single
native input still covers every slot and remains at least 44 px tall.

Tab into the code to see the outline around the whole group. Leave
6 px of space on each side so a scrolling parent cannot clip it.
The active slot stays highlighted after focus leaves.
Set `--dxui-focus` to customize the outline. It defaults to
`--foreground`. With 0.11.0, keep the focus classes from the live
example on `InputOtp`.

While the input has focus, selected slots reverse their text and
background colors. In forced colors they use the system selection
colors. The ring still marks the first empty slot or the last slot
of a full code.

When the selection collapses, a steady line shows where typing
will insert a character. Try `1234` in the example. Move to the
end, then press ArrowLeft once. The line moves from the center
of the first empty slot to just before `4`. Type `9` to get `12394`.
On a full code the line can sit on either side of the last digit.
Both the selection and the caret disappear on blur. The published
0.11.0 crate and CLI lack these indicators. For a source copy,
update `input_otp.rs` and rebuild Tailwind.

## Pure Helpers

`otp_insert_char_filtered`, `otp_delete_char`, `otp_apply_paste_filtered`,
`otp_next_index`, and `otp_previous_index` remain for apps that build their
own per-slot inputs.

## Mobile Notes

Use `InputOtpHiddenInput` with `InputOtpInputMode::Numeric` for numeric codes.
The default autocomplete value is `one-time-code`; pass `None` when an app does
not want platform OTP autofill.

Keep the input at normal opacity. In 0.12.0 the input uses `opacity-0`,
which can hide the Paste menu in iPhone Safari. The current source makes
the input's text, caret and selection transparent instead. For a source
copy, review `dxui diff input-otp`, update `input_otp.rs` and rebuild
Tailwind.

## Quality Gates

M32 verified Input OTP through crate tests, registry docs checks, feature
checks, generated source-copy fixture smoke, and Web/Desktop demo smoke output.
