# RFC 0147: Navbar and Footer reflow

- Baseline: `6695810d`, Dioxus 0.7.10, published consumers on 0.11.0
- Work: [M292](../../TODOs.md#m292-navbar-and-footer-reflow)

## Reproduction

Repeat the [navigation checks](../roadmap.md#next-candidate-for-m292)
before focusing any element. At 320 px in Chrome and WebKit the
first Navbar preview and its scroll area both measure 262 px.
Its wrapper clips Docs and Sign in by 50 and 121 px. With 200%
text the latter reaches 527 px beyond the preview. All three
Footer examples lose links at 200%. A 206 px copy of the first
Footer inside a 1366 px viewport still uses three columns, with
the last link ending 165 px beyond the footer.

## Layout decision

Keep the slots in source order and the center between equal
flexible ends when space permits. Wrap the row and the individual
slots, cap them at the container width and let an oversized word
break. In a 262 px test frame `overflow-wrap: anywhere` on the
bar shrank the brand to 14 px wide and 180 px tall. With
`break-word` the brand kept its intrinsic width on its own line.
Leave nested groups and fixed child widths to their owners.

Size the Footer grid from the space available to the footer.
Use auto-fit with a preferred minimum of 11 rem, capped at 100%.
Keep centered mode in one column and scale inline gutters down.
Keep the existing type scale, semantic colors, borders and density
controls. Test overrides, isolated features, source parity, long
identifiers, RTL and desktop alignment. No new API or dependency.

## Example decision

Keep the six examples usable when copied with 0.11.0. Use real
guide, component and block destinations that work from a separate
app. Keep the language in the URL. Check each path against the
local Pages build, including reference fragments after mounting.
Preserve the Calendar keyboard link in Markdown and in the site.

Keep actions local and reversible. Let visitors filter links and
validate a newsletter address without sending data. Change
language with values and actions in progress. Check keyboard
access, focus, Touch targets, text ranges and field bounds at
320 and 1366 px, including double text. Repeat both installation
modes, the preset checks and the preview survey.
