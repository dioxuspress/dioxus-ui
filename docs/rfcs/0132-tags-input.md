# RFC 0132: Tags Input composition and Touch targets

- Baseline `8fd72ac4`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M277](../../TODOs.md#m277-tags-input)

## Evidence

The [site check](../roadmap.md#next-candidate-for-m277) found a
premature Enter commit during composition and document widths of
368 and 440 px on a 320 px screen with double text. The component
source matches 0.11.0. At normal text size append `a,b,c,d,e,f,g,h,i,`
to the two defaults in Touch. Probe each remove button at offsets
−21, 0 and +21 on both axes from its center. In Chrome 159 and
WebKit 26.5, 22 of 99 points hit another tag's remove button.

## Decisions for this version

1. Keep a local composition flag for input events and honor the
   keyboard event's composing bit. Leave provisional commas and
   editing keys to the IME. Test the last input on either side
   of composition end, normal Enter in a form, empty Backspace,
   duplicates, whitespace and comma-separated paste. Keep ASCII
   commas as separators and preserve the existing controlled API.
2. Give each Touch remove button layout space within its chip.
   Allow unbroken values to wrap while keeping the button visible.
   Cap the draft minimum at the space available. Keep this local
   to Tags Input and its CLI copy. Revisit shared density sizing
   if `npm run verify:site -- --navigation --webkit-search` finds
   similar misses in other controls.
3. Localize the label, count, hint, placeholder and remove names
   together. Keep typed text and tags across language changes.
   Check the standalone recipes for both installs, including 0.11.0,
   and record the version boundary for behavior changes.

## Appearance and checks

Use the existing site sans serif and semantic background,
foreground, secondary, secondary foreground, muted foreground
and ring tokens. Keep the label aligned with the leading edge
and the count at the trailing edge. Let the count wrap if needed.
Move the keyboard hint outside the shrinking field so it stays
readable after the first keystroke.

```text
Topics                       2 topics
┌───────────────────────────────────┐
│ [dioxus ×] [rust ×]  Add a topic  │
└───────────────────────────────────┘
Press Enter or type a comma to add a topic.
```

Check focus, long tags, multiple short rows, RTL, Touch and 200%
text at 320 px in both languages. Exercise the preview under strict
CSP, compare local and published recipes, run workspace and template
checks and measure the optimized Pages build against M276.

## Component results

Before the fix the composing Backspace test removed the last tag
and the Touch SSR test failed. Run `npm run verify:csp` for the
keyboard bit alone, composition events without that bit, provisional
commas and the final input before and after composition end.
The draft stays editable until the IME confirms it. Splitting a
paste now copies the list once. The remove callbacks share the
rendered list and ordinary draft edits skip the split.

In Chromium, start a CDP session on the focused input. Send
`Input.imeSetComposition` for `pin` and `pinyin` and press Enter.
The trusted composing keydown kept both tags and the draft.
`Input.insertText` with `拼音` produced the final input followed by
composition end. The next Enter added one tag. In both browsers,
associate the input with a form. Enter with a new, empty or duplicate
draft caused no submit events. Calling `requestSubmit()` did.

Append `dioxuspress-component-library` to the eleven-tag test.
Center each button in the viewport before sampling nine points at
100% and 200% root text. Reserving 48 px stopped overlap but the
12 px corner radius still missed points at double text. Capping it
at 4 px passed all 216 points per browser in Chrome 159 and WebKit
26.5 on the component before any example overrides.
