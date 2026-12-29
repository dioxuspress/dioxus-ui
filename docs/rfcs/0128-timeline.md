# RFC 0128: Timeline reflow

- Baseline `e8223997`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M273](../../TODOs.md#m273-timeline-reflow)

## Reproduction

Open Timeline at 320 px in Chrome 159 or WebKit 26.5. At 100% all
three previews fit. Double the root font size. The page now needs
438 px. Release history, Card entries and Activity feed need 347,
381 and 319 px in 206 px. Each first description gets zero width.
In the first example the last marker is wider than the others.
Its center misses the line by 2 px at normal size. All previews
remain in English on the Chinese page. The horizontal list uses
“Plan” as the visible time and shows the date as its description.

## Decisions for this version

1. Keep one ordered list in document order. Use the list's own
   width to choose the layout. At 24 em, four short milestones
   get 6 em each. A vertical item can fit an 8 rem date column,
   a 1 rem marker, gaps and a description. Below that threshold
   put the date above its description beside a continuous line.
   Give dots and check marks the same center. Align dates at the
   inline end on wide vertical lists. Share the rows for horizontal
   items so a wrapping date cannot move a single dot.
2. Prefer stacking to a second scroll axis. At 200% a scrolling
   trial needed 824 px for four events in 206 px. Stacking left
   158 px for each description and all four steps fit in 448 px
   of height. Page keys and touch can follow the document without
   a focus stop or browser script. Revisit this if the Timeline
   check in `npm run verify:site -- --navigation --webkit-search`
   finds an unreadable date or a broken connector.
3. Use sample project milestones, status cards and a compact
   deployment log in both languages. Give each list a name.
   Keep dates in `time`, put the status in text and keep the
   check mark decorative. Use the site's type scale, muted dates,
   themed dots and card surfaces. Only the cards need `badge`.
   Keep copied examples usable with 0.11.0.

## Acceptance

Check both orientations in the crate and CLI template, optional
dates, RTL, long labels, mixed marker sizes and class overrides.
Verify normal and double text in both browsers, switch languages,
test both install paths and inspect the optimized Pages output.
Run the workspace, template, fixture, hydration and CSP checks and
repeat the [width survey](../roadmap.md#recheck-at-double-text-size).

## Component results

`cargo test -p dioxus-shadcn --no-default-features --features timeline --lib timeline::tests`
first failed on the missing container and marker track. The two
existing tests passed. All four pass with the new layout. The
navigation check failed at 320 px on the previous Pages build.

With the original examples and updated component, each preview fits
in 262 px at normal size and 206 px at double size. Text gets 238
and 158 px respectively. The document stays at 320 px in Chrome 159
and WebKit 26.5. The four lists also passed at 14 list widths from
206 to 940 px, three text sizes and both directions. Repeat after
extending the first date, removing the second and inserting an
unbroken identifier in the third description. This gives 672 cases
per browser. Check text bounds, relative positions and marker centers
to within one pixel. The horizontal list uses shared grid rows to
keep the markers together when only one date wraps.

The first workspace build reused a site build script compiled in
a removed worktree. Running that binary in a second package with
one registry entry also failed to read the registry. Using paths
relative to the package directory let the same build of the script
render both languages from the [active tree](../quality-gates.md#default-local-gate)
and from the one-entry fixture.

## Examples

The first bilingual check found an unnamed ordered list. Switch
languages on the current page to change four names, the visible
dates, the milestones, status badges and log entries. All 13
`datetime` values stay the same. The data follows a sample field
guide from a draft through deployment. A percentage limit on the
date column leaves room for the description on 0.11.0. Automatic
stacking and shared horizontal rows require the updated component.

In Chrome 159 a simulated 120 px swipe over the deployment log
scrolled the document 105 px in each language and at both text
sizes. At 320 by 680 px, Page Down moved the document 640 px in
Chrome and WebKit. Page Up returned to the log and Tab moved to
the next disclosure. The optimized build passed the same 672
layout cases in each browser. In Chromium,
both languages passed axe and contrast checks in light and dark at
double text size and across all 33 theme presets at normal size.
These checks exclude physical devices, native WebViews, Firefox
and screen readers.

Only Timeline changed width in the [102-page survey](../roadmap.md#recheck-at-double-text-size).
Both languages went from 438 to 320 px in both browsers. The
optimized site's CSS, JS and WASM total 1,665,913 bytes at gzip
level 9, up 3,840 bytes including both languages and references.

## Installation cost

`npm run verify:example-installs -- --run timeline_release timeline_cards timeline_compact`
and the same command with `--copy` checked the English and Chinese
clipboard contents and ran the Chinese apps under strict CSP. The
local `dxui doctor` confirmed the requested features and copied
modules for all six setups once Cargo had refreshed the lockfiles.

Repeat with the published 0.11.0 crate and CLI using the source,
manifest and entry point copied from optimized Pages. All 12 Web
apps passed the list and width checks at 320 px under strict CSP.
This covers three examples in both languages through both install
paths. The 0.11.0 check allows the horizontal list to stay in a row.

Use the English examples with the local CLI, local crate, Tailwind
4.3.3 and application discovery enabled. Compare the default scan
with `dxui init --crate --scoped` and `dxui init --copy` followed by
`dxui add timeline`. Include `badge` only for Card entries. The table
reports CSS bytes after gzip level 9.

| Example | Broad | Scoped | Copy |
| --- | ---: | ---: | ---: |
| Release history | 18,399 | 4,351 | 4,120 |
| Card entries | 18,415 | 5,388 | 5,139 |
| Activity feed | 18,392 | 4,346 | 4,112 |

Styles and dimensions sampled on 102 elements matched across modes
at 206 px with double text and 700 px with normal text in Chromium.
Removing `timeline.rs` from the scoped scan lost the container
queries. A copy of Timeline writes five Rust files totaling
123,236 bytes. The component takes 7,156 bytes and the shared
class merge table takes 104,355. Badge adds 6,161 bytes including
its module declaration.

### Release code

Use the [paired build procedure](0088-selective-delivery.md#repeatable-measurements-on-the-011-line)
with one event, `Oct 5` and `Guide published`. The native control
uses `ol`, `li`, `time` and `div`. The Timeline adds a default marker.
For the Badge control wrap just the description in `Badge`. Relink
each app twice with rustc 1.101.0, wasm-bindgen 0.2.129, Binaryen
134 and esbuild 0.25.9. Both links agreed for all seven apps.
These are gzip level 9 bytes for WASM plus bundled JS. JS alone
was 9,493 bytes in every build.

| Render | Enabled features | Bytes |
| --- | --- | ---: |
| Native list | None | 152,066 |
| Native list | Timeline | 152,066 |
| Timeline | Timeline | 185,624 |
| Timeline | Timeline and Badge | 185,634 |
| Timeline | All 102 | 185,599 |
| Timeline with a badge | Timeline and Badge | 186,895 |
| Copied Timeline | No crate dependency | 185,040 |

For this app the first styled list costs 33,558 more bytes than
the native list. Leaving Badge unused changes the result by 10
bytes. Rendering it adds another 1,261. The 25-byte decrease
with all features enabled is too small to infer a saving. The
much larger difference between scoped and broad scans is in CSS.
