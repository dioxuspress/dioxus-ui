# RFC 0144: Megamenu navigation

- Baseline `9dc6bdbc` on Dioxus 0.7.10
- Work tracked in [M289](../../TODOs.md#m289-megamenu-navigation)

## Reproduction

Open `/components/megamenu` at 320 × 760 in English and Chinese.
Press Enter on the trigger. Chrome 159 and WebKit 26.5 keep the page
at 320 px with default text. At 200% the closed trigger exceeds the
206 px preview by 36 px. Opening it grows the document to 426 px.
One column requires 288 px before padding in a 254 px panel.
Escape on the trigger keeps focus. Escape on the first link loses it.

## Component

Use the native button and eight ordinary links in Tab order. Remove
the menu popup claim. Point the expanded button at the mounted panel
with a stable per-root ID. Honor paired attribute overrides in SSR.
On Escape inside an open disclosure return focus to the mounted
trigger and leave an outer disclosure open. Ignore IME composition.
Keep the current public props, mounting rules and safe link filter.

Let the host allocate width to the root. Bound the absolute panel
by that width, align to inline start and fit the columns to the
space available. Wrap long labels, allow vertical scrolling and keep
focus visible in forced colors. Respect both motion opt-outs. Check
the standalone feature and CLI copy for helper cost and parity.
Keep the interaction local to the disclosure. Revisit global dismissal
if tabbing out obscures the next control in the working example.

## Example

Use the site's existing popover, foreground, border and accent tokens
with the site's sans type. Align three groups by heading and stack
them in narrow containers. Give the button a visible open state and
each link a touch target. Check all eight destinations from installed
apps, including the language query. Test long text, both directions,
Tab, Escape and a language change while open. Preserve compatibility
with 0.11.0 and separate published behavior from component fixes.
Repeat the [preview survey](0143-countdown-and-collapsible.md#preview-survey)
and check open panel bounds independently.

## Component results

Run `cargo test -p dioxus-shadcn --no-default-features --features megamenu --lib -- megamenu::`.
Three new cases failed on the baseline. A separate check caught
a missing panel class during implementation. All five tests now
pass, including custom IDs and an override of the panel position.
Run `npm run verify:example-installs -- --copy megamenu` to build
the isolated host and Wasm copies and check them with `dxui doctor`.

After `dxui init` and `dxui add megamenu`, the eight Rust files total
125,039 bytes. Against the M288 template, the component grows by
1,254 bytes. The ID and attribute helpers add 1,127 bytes plus
47 bytes of declarations when both are new to the app. No script
or runtime dependency is required.

In that copy, put a trigger, heading and link with long unbroken
labels in a 176 px RTL host. Nest a second disclosure in the first
panel. Chrome 159 and WebKit 26.5 kept each label within its box
under strict CSP. On the nested link, Escape during composition kept
both panels open. Two further Escape presses returned focus to the
inner and outer buttons in turn. Both motion opt-outs disabled the
transition. Chrome showed a 2 px solid outline in forced colors.
Native WebViews were not exercised.
