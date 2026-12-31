# RFC 0197: Date picker focus

- Baseline `d757bbfc`, Dioxus 0.7.10
- Work in [M342](../../TODOs.md#m342-date-picker-focus)

## Evidence

In Chromium 149 at 320 × 640, enable forced colors and reduced
motion. Open each of the three calendar dialogs with Enter. The
focused day has the [Calendar outline](0196-calendar-focus.md).
Press Escape. The opener matches `:focus-visible` but has neither
outline nor shadow. Its 150 ms color transition remains active.

Type `02/29/2028`, then `02/29/2027`. Tab out and back. Only the
second date sets `aria-invalid`. Both have the same border color in
each forced palette. In Touch, Chrome 159 and WebKit 26.5 miss
three of nine points on the 44 px calendar icon and each localized
month button. The wide buttons and both text fields pass.

## Decision for this version

Give triggers, text fields and the fallback dialog focus target
a two-pixel outline. Keep the invalid border distinct even when
the browser replaces colors. Honor `--dxui-focus`, class overrides,
reduced motion and the app motion switch. Cover the button corners
within their Touch bounds. Leave native text selection alone.

Keep both features independently installable. The existing focus
scope, date parsing, application validation and popup placement
already supply the required state. This change needs no new props,
scripts or dependencies.

## Acceptance

Test each feature alone and both CLI templates. Check scoped CSS,
keyboard return, valid and invalid values, disabled controls and
Touch hits. Verify the four bilingual examples in both installation
modes, including 0.11.0. Check narrow views, both directions,
double text, 33 themes, forced palettes and motion choices. Record
size changes, CSP, hydration and optimized Pages results.
