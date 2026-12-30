# RFC 0179: Select keys before the first frame

- Baseline `562691cc`, Dioxus 0.7.10
- Work in [M324](../../TODOs.md#m324-select-keys-before-the-first-frame)

## Evidence

The [M323 keyboard checks](0178-select-combobox-forced-colors.md)
exposed a timing difference on both the previous and current builds.
When the first Arrow Down opens Select and another arrives before
placement, Chromium 149 went to Apple instead of Grape in 47 of
48 trials. With multiple selection, 48 of 48 stayed on Rust
instead of moving to Go. Waiting for the initial highlight passed
all 32 controls across the two examples.

Click the trigger and send Arrow Down followed by Escape in the
first animation frame, before placement. Chromium, Chrome and
WebKit all closed the list with a highlighted row and an
`aria-activedescendant` pointing into hidden content.

## Decision for this version

The listener runs before the first frame. The initial selection
and the observer that clears it on close are both set up later.
When Select receives a key without a highlight, use the same
initial choice as a settled list. Reuse the enabled options already
read for that key. Keep Combobox's empty initial highlight and
the existing focus rules for menus and Command.

Clear an early highlight on the short exit path as on ordinary
close. Keep placement and pointer listeners on their existing
schedule. No extra timer, new state or public API is needed. Ship
the same change in the CLI's shared `listbox.rs`.

## Acceptance

Reproduce both failures before changing the script. Check early
and ordinary keys, disabled options, multiple selection, Enter,
Escape, reopening and Combobox. Run the site in both languages,
both installation modes, strict CSP, hydration and workspace checks.
