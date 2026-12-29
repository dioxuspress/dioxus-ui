# RFC 0134: Separator visibility and narrow layouts

- Baseline `6169cfaa`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M279](../../TODOs.md#m279-separator)

## Evidence and scope

The [baseline](../roadmap.md#next-candidate-for-m279) reproduces on
Chrome 159 and WebKit 26.5. At double text the row needs 332 px of
the available 206 px. Wrapping the row leaves a divider and Source
outside it. Three equal tracks break Source across lines. The Chinese
preview still has the English copy.

In Chromium forced colors all three backgrounds match the canvas.
An outline draws two lines. Setting the fill to the system color
`CanvasText` gives a single visible pixel in either orientation
without disabling the browser's color adjustments. Use that variant
in the crate and source template. Keep the normal border token,
orientation sizes, API and caller overrides. Expose orientation on
semantic separators only. Test both orientations and decorative
markup through SSR and check the generated CSS in a browser.

## Example

Use a workshop listing with one structural break. The two vertical
rules decorate the schedule. Give them a height relative to the text
and divide spare space between items. Keep the time together and
align the title and description to the start. Use the site's sans
serif, foreground, muted foreground, border and background tokens.

```text
Dioxus workshop              Dioxus 工作坊
Build a toolbar in Rust.     用 Rust 做工具栏
────────────────────────     ────────────────
Fri   │   14:00   │  UTC     周五 │ 14:00 │ UTC
```

Check the layout and accessible tree after changing language and
direction at 320 px through 200% text. Keep the example compatible
with the published crate and CLI using only `separator`. Verify
both clipboard installs under strict CSP, compare scoped and copied
styles, run the optimized Pages checks and repeat the 102-page survey.
