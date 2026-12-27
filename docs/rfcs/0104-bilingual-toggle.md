# RFC 0104: Bilingual Toggle Examples

- Baseline: `7e75128a`, Dioxus 0.7.10 and the 0.11.0 Web recipes
- Work: [M249](../../TODOs.md#m249-bilingual-toggle)

## Findings

At 320 px, select Touch in both previews on `/components/toggle?lang=zh`.
The labels stay in English. Small and Medium are announced as “Compact
preview” and “Standard preview”. The three sizes toggle independently,
but the pressed color alone is hard to distinguish from hover.

On `/components/toggle-group?lang=zh` the formatting row takes 268 px
in 262 px. At 150% root font size the alignment and formatting rows
take 375 and 389 px in 234 px. Chrome and WebKit agree. Space on Left
already clears alignment. The single row is useful for toolbars.
Keep the current library default and opt into wrapping at the two
call sites. Revisit the group if the wrapped keyboard or hit tests
fail in `npm run verify:site -- --navigation`.

## Design

1. Use the visible button text for accessible names. Show bold and
   italic on a short sample and keep Underline disabled. List the
   selected sizes below the row, including a localized empty state.
   Keep all five independent pressed states on language changes.
2. Wrap both groups within the available width. Keep the group as the
   owner of selection, with stable values for both languages. Render
   the current alignment and applied styles on sample text. Preserve
   disabled Justify, multiple selection and clearing the last item.
   Left and Right arrows still follow document order across lines.

## Acceptance

At 320 px check labels, disabled items, 44 px Touch targets, Enter,
Space, one tab stop per group, arrow navigation, Home and End. Check
that moving focus leaves the selection intact and switching language
preserves both empty and changed states. Check wrapping at 150% and
200% root font size. Repeat in Chromium and WebKit, review themes,
contrast and compressed size. Run each copied Web entry under strict
CSP with only its own Cargo feature and with CLI sources. Check local
and published 0.11.0 installs.
