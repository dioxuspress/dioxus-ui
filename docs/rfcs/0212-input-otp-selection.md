# RFC 0212: Input OTP selection

- Baseline `fe463e04`, Dioxus 0.7.10
- Work in [M357](../../TODOs.md#m357-input-otp-selection)

## Evidence

Fill the Pastel example with `1234`, leave with Shift+Tab and
return with Tab. Include Option on macOS WebKit. Typing `9`
replaces the entire code. Return again with `1234`, press
ArrowRight and then Shift+ArrowLeft. Now `9` produces `1239`.
The [group outline](0211-input-otp-focus.md) and the ring on
the first empty slot look the same throughout. The native
selection is invisible under the transparent input.

## Decision for this version

Extend the existing input filter script in the crate and the CLI
template. Mirror the focused, nonempty range onto the matching
slots within the same root. Count Unicode scalars up to each
UTF-16 offset. Clear the highlight on collapse and blur. On Tab
return WebKit 26.5 reports `0..0` during focus and `0..4` by
the next frame, sometimes without a selection event. Read the
range again before paint.

Use the theme foreground and background in reverse for selected
characters. Keep the change immediate and use the system selection
colors in forced colors. Preserve the validation ring, SSR active
slot and group outline. Leave editing, selection direction, focus
and the single tab stop to the native input. No new runtime,
dependency, component prop or persistent selection state is needed.

## Acceptance

Check the three states with real keys on the English and Chinese
site and in both standalone installs. Check replacement, paste,
Backspace, blur, two independent inputs and a non-BMP letter.
Verify scoped CSS, invalid and disabled states, forced colors,
Touch, RTL and double text. Check for at least 4.5:1 text contrast
across the presets. Measure the shipped code for a consumer with
and without the component and document the 0.11.0 boundary.
