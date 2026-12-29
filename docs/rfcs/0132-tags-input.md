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
