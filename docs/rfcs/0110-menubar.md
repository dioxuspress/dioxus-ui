# RFC 0110: Menubar

- Baseline `5c08c2b`, Dioxus 0.7.10 and published Web recipes 0.11.0
- Work tracked in [M255](../../TODOs.md#m255-menubar)

## Reproduction

Open Menubar at 320 × 380, select Touch on both previews and set
the root text size to 200%. Chrome 159 and WebKit 26.5 both report
378 px of document width. At normal size, 44 px triggers extend
past the 40 px bar. These are measurements of the editor in both
engines after trying three layouts in the browser.

| Trigger padding per side | 100% | 150% | 200% |
| --- | ---: | ---: | ---: |
| Original, fixed height | 40 | 60 | 80 |
| Wrap with 0.75 rem | 54 | 152 | 298 |
| Wrap with 0.5 rem and 0.125 rem vertical bar padding | 50 | 74 | 194 |

The last row fits two triggers together at 200%. At normal size
Chrome misses the bottom right corner of File and Edit when probing
21 px each way from center. A 48 px width floor fixes those misses.
Test the existing Touch hit area too, including themes with larger radii.

In RTL the check has 16 px of padding for a mark ending at 48 px.
Replace the first submenu label with `longprojectname1234567890`.
The right edge reaches 426 px. On File send ArrowRight and ArrowDown
with `isComposing`. Both navigate. Disable the only trigger with
`tabindex="0"` and the bar has no enabled Tab stop.

## Plan

1. Size the bar by its rows. Keep a 40 px default minimum, the 44 px
   Touch target and one logical sequence of enabled triggers. Let a
   single long label wrap. Use the Dropdown bounds and logical spacing
   for both menu levels. Preserve class overrides and update the CLI
   template. Guard composition and maintain one Tab stop after changes
   to the trigger list. Check both writing directions, focus, corner
   hits and Escape in both engines. No new placement or focus system.
2. Turn the two examples into a note with line editing and a project
   file browser with nested choices and layout controls. Keep the
   menu above the content, use foreground text, muted line numbers,
   primary file icons and a border matching the bar. Use the current
   proportional and code fonts. Keep state local across language
   changes. Test both Web recipes with only `menubar` enabled.

Run the site navigation checks with `--webkit-search`, the runtime
and template suites, strict CSP and the generated fixture. Check the
optimized site and compare the clipboard installs against 0.11.0.
