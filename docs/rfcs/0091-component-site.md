# RFC 0091: Find, Try and Install on the Component Site

- Status: Implemented on the development branch in M230, M234 and M235
- Created: 2026-12-26
- Baseline: `v0.10.1` and a 2026-12-26 review of [the site](https://ui.dioxuspress.dev/)
- Work: [M230](../../TODOs.md#m230-site-reliability), [M234](../../TODOs.md#m234-site-navigation-and-preview) and [M235](../../TODOs.md#m235-end-to-end-verification)

## Where readers get stuck

| Task | Observation | Acceptance |
| --- | --- | --- |
| See what the library looks like | The home page repeats the navigation catalog and Browse opens Button. | Try an actual settings flow on the home page and reach the catalog, a full block or either quick start directly. |
| Find Dialog with a keyboard | A fresh desktop visit took 127 Tab presses to reach the first main Copy action. The selected sidebar link was below the viewport. | First Tab exposes a skip link. Enter focuses main. Active navigation stays visible without moving the document. |
| Try and install an example | Installation precedes the live example. Example imports can require additional components. | A live first example, code, mode and matching setup share one card. [RFC 0087](0087-installable-examples.md) governs the copied artifact. |
| Read at 320 px | All 117 English routes measured 365 px wide. At 375 px both languages fit. | All routes fit at 320 and 375 px in both languages. Local code and data scrolling remains possible. |
| Inspect a block | Dashboard and Landing reported landmark issues in the default light axe scan. The Dashboard preview hid the last statistic behind horizontal scrolling. | Keep one main landmark per document. Make all statistics discoverable in a narrow preview. |
| Share a deep link | 117 routes showed the same title. Four sampled static pages served the same skeleton without a description. | Route-specific title, description and meaningful content in the initial HTML, preserved on client navigation. |

## Trust the checks first

At the baseline the [verifier](../../scripts/site-verify.mjs) sampled transitions once.
The Acid preset on Badge measured 3.43 to 1 on the small `9+` label during
a failing run. A later sample after settling measured 7.13 to 1. All 33
Badge presets passed the settled text check in the isolated live probe.
The full site run still failed. This evidence warrants a timing test before
a palette change.

M230.1 reproduced the same reading on a local Abyss to Acid switch.
Sampling the `9+` badge every animation frame measured 3.43 to 1 during
the transition and 7.13 to 1 from 287 ms through the end of a 596 ms
observation. These timings describe one run. The [focused check](../quality-gates.md)
uses stable frames and a deadline. It preserves the threshold and leaves
the preset palette unchanged.

- For final contrast, wait for the intended theme and stable foreground,
  background and ancestor colors over consecutive frames. Resample finite
  transitions with a deadline. Report the affected node, computed colors
  and outstanding transitions on timeout. Exercise a delayed child transition
  and a permanently bad color. Test visible motion separately. Adding a fixed
  sleep or lowering the contrast threshold would mask failures.
- Build and serve the static site with a policy present **before navigation**.
  Allow same-origin scripts, `'wasm-unsafe-eval'` for WASM and hashes for
  required inline boot scripts. Monitor violations and page errors. The review
  applied a policy after boot, which rejected the copy and countdown eval
  paths. The existing `verify:csp` covers preview fixtures. Keep it.
- Replace Web `document::eval` in [CopyButton](../../site/src/pages.rs)
  and the [countdown](../../site/src/examples/countdown_sale.rs) with
  CSP-compatible calls. Test a real clipboard round trip and a denied write
  with selectable text and an announced fallback. The
  [share demo](../../site/src/examples/dialog_share.rs) currently sets
  `copied` without writing. Make the action genuine or label it as a
  simulation. Keep demos independently installable.
- Remove the block landmark exclusions once the embedded composition passes.
  Prefer a separate titled preview document or a site-only wrapper that
  composes the block contents under a region. Preserve the standalone block
  structure, theme, language, focus traversal and copied source.
- Extend `npm run verify:site` and add a static deployment check. Run the
  reliable subset in PRs and the full suite on the exact Pages artifact
  before upload. Record the run time and failures before making it required.
  Update existing title, catalog and example assertions with each change.
  Keep workflow scope explicit in the [quality gates](../quality-gates.md).

## Page design

**Home.** Give the first screen a concise Dioxus compatibility line and a
working [settings example](0089-control-behavior-and-visual-design.md).
Let the user choose a theme, toggle a setting, confirm and inspect its code.
Show an installation shortcut for each mode. Follow with task-based entry
points for forms, overlays, data display and blocks. Keep every catalog link
reachable, including with the mobile menu.

M234.1 reuses the [settings source](../../examples/web-demo/src/bin/visual/settings.rs)
and the example import resolver. The home page supplies the Web entry
point and five features. Both clipboard samples passed separate
`cargo check --target wasm32-unknown-unknown` runs with the tagged 0.11.0
CLI and the registry crate or generated modules. The raised finish uses
the development stylesheet. Installing 0.11.0 gives the original finish.
The [navigation check](../quality-gates.md) covers both ways into the catalog.

**Search.** Index existing catalog and block names, slugs, localized labels
and headings locally. Reuse Command and Dialog. A visible trigger works on
touch. Ctrl/Cmd+K outside editing and composition opens it. Arrow keys move,
Enter navigates and Escape restores the opener. Check `dialog`, `对话框`,
a block, an empty result and a Chinese input method. Keep the selected
language, theme and mode across navigation.

M234.2 searches the in-memory catalog, including category and example
headings. Exact names and slugs precede partial matches. During testing
the Command demo executed the highlighted option on a composing Enter
and closed on a composing Escape. The listbox and Dialog now leave these
keys to the input method. In WebKit a touch produced pointerdown and
pointerup but no click. Preventing focus transfer on mousedown preserved
the click in the same run. See the [search check](../quality-gates.md).

**Component.** Place the first preview directly below the name and purpose.
Keep Preview and Code labels, the density control, the selected install mode
and the matching copy action together. Put copy controls on a toolbar outside
the scrolling code. Link to API, keyboard behavior, accessibility notes and
related blocks with stable anchors. Make secondary header actions reachable
through a menu on narrow screens. Check 320, 360, 375, 390, 768 and 1280 px,
EN and ZH, light and dark, zoom, keyboard and pointer interaction.

M234.3 puts each example's own setup under its preview. The separate
`#install` target keeps the single-component instructions reachable.
The catalog resolver found the density helper for 121 of 182 examples.
Only those examples offer the control. Non-default density changes the
copied Web entry point and leaves the demo body intact. The 11 block
manifests directly reference 33 distinct components. The site links
these pages to the blocks that use them and omits empty sections.
The original Dialog trigger was entirely below a 320 × 740 viewport.
With the preview first its bottom edge measured 481 px in English and
449 px in Chinese.

**Deep links.** Extend [the Pages writer](../../scripts/site-pages.mjs) to
emit escaped route titles, short descriptions, a heading, summary and a
useful link from the catalog. Preserve early CSS, WASM preload and theme
boot. Keep one accessible copy of the content after mount. Update title and
language on client transitions through a CSP-compatible API. Cover root,
guides, component, block, back/forward and unknown routes, including a base
path. Test static HTML with JS disabled.

## Performance

One live visit transferred about 1.36 MB of WASM, 4.26 MB decoded. First
paint included the shell. Measure cold and warm navigation to a working
example and successful first interaction on a fixed device profile. Record
transfer and median timings alongside results. Start with route metadata
and useful static content. Revisit route splitting only after a controlled
experiment improves time to interaction beyond run-to-run variation.

## Development results

M234.4 replaces the generic skeleton with an escaped heading, summary
and links for each of 117 routes plus a separate 404. Static HTML uses
English with scripts disabled. M364.2 resolves the language during HTML
parsing when scripts run. The query overrides stored and browser
preferences. Carry only an explicit language choice into the links.
The [Chinese metadata](../../site/i18n/zh/pages.json) feeds the static
writer and Rust lookups for components and blocks. The static 404 has
a generic summary until the router supplies the missing path.
Once mounted, the selected language drives the title and description on
client navigation, including history traversal. The
static content is removed. The [artifact checks](../quality-gates.md)
passed at `/` and `/showcase/`. An incremental build left multiple asset
hashes in the directory. Selecting the first file preloaded a stale binary
in a reproduction that made two WASM requests. Following the module's
references brought this down to one with the same files present.

On 2026-12-27, `dx` 0.7.12, Dioxus 0.7.10, release Web build with the
Pages `wasm-opt -Oz` flags. Chromium 149, 1280 × 900, local gzip HTTP,
no throttling. Five pairs used a fresh browser context per pair and a
new page in that context for each visit. The measurements start at
navigation to `/components/dialog/`. The test checks the trigger at its
center, clicks it and waits for focus in the name field.

| Cache | Median to trigger | Median to focused input | Median transfer |
| --- | ---: | ---: | ---: |
| Cold | 56.6 ms | 83.8 ms | 1,457,275 bytes |
| Warm | 54.8 ms | 80.5 ms | 1,400 bytes |

These are local results. The measured time ranges overlap. Use
`npm run verify:site-pages -- "$SITE_DIR" --timings` for a paired run
on a candidate build before changing how routes load.

### CI controls

The [CI plan](../quality-gates.md#ci-plan) splits the PR sample from
the two checks on the directory Pages uploads. On 2026-12-27 four
isolated changes each caused that check to exit with status 1.

| Deliberate fault | Observed failure |
| --- | --- |
| Move `components/dialog/index.html` outside the expected path | Static navigation received 404 instead of 200 |
| Remove the first Data Table example from the rendered page | The list contained only Pagination and states |
| Deny clipboard writes on the first copy attempt | Copy reported Failed. The ordinary denial case still requires a manual fallback |
| Give the home heading black text on a black background | Settled light theme measured 1.00:1 |

The release build also exposed a race in the test. Pressing Enter on a
named Cancel locator could move focus before the dialog had acquired it.
The keyboard path now waits for initial focus, activates Cancel, checks
focus return, then reopens and tabs to Confirm. A missing focus transfer
fails at the first step.
