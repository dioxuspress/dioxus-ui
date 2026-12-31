# RFC 0132: Tags Input composition and Touch targets

- Baseline `8fd72ac4`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M277](../../TODOs.md#m277-tags-input)

## Evidence

The [site check](../roadmap.md#m277-baseline) found a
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

Canceling `pin,yin` via CDP kept the original tags and cleared the
draft. Confirming `话题,示例` added `话题` and kept `示例` editable.
After accepting it, paste `设计, UI, ,设计, 组件，测试` via the keyboard.
Chromium reported a trusted paste. Only `设计` and `UI` were added.
The full-width punctuation stayed in the draft and the next Enter
added `组件，测试` as a single tag.

Append `dioxuspress-component-library` to the eleven-tag test.
Center each button in the viewport before sampling nine points at
100% and 200% root text. Reserving 48 px stopped overlap but the
12 px corner radius still missed points at double text. Capping it
at 4 px passed all 216 points per browser in Chrome 159 and WebKit
26.5 on the component before any example overrides.

## Site results

The old field had no accessible description. The new example
associates the visible instruction with the input and announces
the count through a status region. Switch languages with twelve
tags and a draft. The list, draft and Touch selection survive.
Remove one value, commit the draft, then delete down to one and
zero. Check the localized count and absence of an empty list.

On optimized Pages, enter `a,b,设计,dioxuspresscomponentlibrary,草稿`.
Check document, preview, field and tag bounds and draft retention
at 23 widths from 320 to 1440 px, three densities, both directions,
both languages and 100%, 150% and 200% root text. Chrome 159 and
WebKit 26.5 passed 828 combinations each. On all 102 component
routes in both languages, only Tags Input changed document width
at 320 px and double text. It now measures 320 px in both engines.

For each language, use the twelve-tag probe with an unbroken long
value. Capture activation at all nine points of each button before
removal, first at 100% LTR and again at 200% RTL. Then allow a
corner tap on the third button and check the eleven remaining
values in order. Both engines passed 434 simulated taps each.
Keyboard focus stayed visible, including in Chromium forced colors.
Chromium passed the light, dark and 33 preset contrast and axe
checks in both languages. Physical devices, OS input methods,
native WebViews, Firefox and screen readers remain untested.

## Delivery

The bare feature remains `tags-input`. The full recipe adds `label`.
With the Chinese Touch entry, `dxui init --crate --scoped` scans
`tags_input.rs`, `label.rs` and `density.rs`. The source project
includes both components and shared helpers. Both passed `dxui doctor`.
Compare the 17 rendered elements with a long third tag in Chromium
at 206 px with double text and 700 px with normal text, in both
directions. Geometry, sampled styles and hit tests matched with
broad, scoped and copied CSS. At gzip level 9 the compiled styles
were 18,904, 4,553 and 4,505 bytes respectively. Omitting
`tags_input.rs` from the scoped scan made the 206 px sample
scroll to 293 px. Restoring it fixed the overflow.

The optimized site's CSS, JavaScript and Wasm total 1,684,234 bytes
at gzip level 9, up 3,244 bytes from M276.

Run `npm run verify:example-installs -- --run tags_input_topics`
and repeat with `--copy`. Both local paths passed the EN/ZH
clipboard comparison and standalone Chinese Touch interactions
under strict CSP. From optimized Pages, use the published CLI
and registry package in separate projects. Both languages and
both installation modes passed the same layout, comma, count
and removal checks in four 0.11.0 Web apps.

Rebuild the two Chinese apps with distinct package names. At a
206 px viewport the example's compatibility classes passed all
216 removal points per app in Chromium. In both cases the CDP
composition probe still added `pinyin` on the first Enter. The
example can correct the layout on 0.11.0. For the event handling,
use an updated crate or replace the copied component.

### Feature cost

For this one-off measurement adapt the paired build in
`scripts/delivery-verify.mjs` with a Label
and an input, then replace the input with TagsInput controlled by
a signal holding `dioxus` and `rust`. Give both inputs the same id
and placeholder. Run two release links per case with LTO, one codegen
unit, `opt-level = "z"`, wasm-bindgen 0.2.129, wasm-opt 134 `-Oz`
and bundled minified JavaScript. The gzip level 9 sums matched on
both links. These are whole apps and exclude CSS.

| Rendered controls | Enabled features | JS and Wasm bytes |
| --- | --- | ---: |
| Label and native input | label | 183,501 |
| Label and native input | label, tags-input | 183,641 |
| Label and TagsInput | label, tags-input | 218,461 |
| Label and TagsInput | all 102 | 218,397 |
| Copied Label and TagsInput | no styled crate | 217,680 |

Enabling the unused feature added 140 bytes. The `TagsInput` name
and draft minimum class occur only in the three rendered builds.
The 34,960 byte increase over the plain input includes controlled
state and event support. The copied Rust files total 126,046 bytes,
including 104,355 bytes of shared class merge tables.
