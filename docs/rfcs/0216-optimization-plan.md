# RFC 0216: Adoption and site improvements after 0.12.0

- Baseline [v0.12.0](https://github.com/dioxuspress/dioxus-ui/releases/tag/v0.12.0)
  at `a8ea651f`, Dioxus 0.7 and Rust 1.88.
- Work in [M362–M370](../../TODOs.md#active-plan). Decide the release
  version after measuring the changes.

## What should improve

A reader following a Chinese link should see the right language while
Wasm loads, try a component, adjust its appearance and take the same
result into a small app. An existing user should be able to upgrade
without losing local styles or pulling in unrelated components.

## Decisions for this cycle

1. **Start with upgrades.** Fresh installs passed for 0.12.0. Existing
   projects still resolve 0.10 and 0.11. Compare the same screen before
   and after each upgrade. Keep app migrations in their own repositories.
   Bring back a minimal public reproduction for each library defect.
2. **Fix the first paint before adding controls.** The deployed
   `/docs/getting-started/?lang=zh` returns an English heading and
   `lang="en"` with scripts off. Static Pages serves one file per path.
   Test the pre-mount language with Wasm delayed and scripts enabled.
   Keep meaningful HTML and links when all scripts are disabled.
   Measure the complete catalog separately from consumer builds.
3. **Extend the existing examples and theme preview.** Use a typed
   selection for both the rendered control and the copied RSX. Start
   with Button, then exercise state and composition in a form and Dialog.
   The theme guide already exports a wrapper for density, corners,
   raised surfaces and motion. Add scoped color and shadow overrides.
   Compile the exact clipboard contents with each installation method.
   Keep the controls in the site and keep user input out of executable code.
4. **Measure the first import.** The [M360 review](../roadmap.md#m360-release-review)
   found a 59 byte gzip difference between Button alone and Button with
   all features enabled. The first copy included a 104,355 byte shared
   merge table. Follow [RFC 0088](0088-selective-delivery.md#decision-tests)
   before changing its representation. Keep `dxui doctor` read-only and
   check the managed scan after changing features. The current CLI
   deliberately rejects layouts outside 0.11 and 0.12.
5. **Keep motion optional.** Try the interaction in an existing block.
   Follow the [motion criteria](../roadmap.md#motion-demand) before
   adding a public primitive or dependency. Verify the same end state
   with motion disabled and when the interaction is interrupted.

## Evidence for the release decision

Record the baseline, command, toolchain and before/after result for each
experiment. Rebuild with the same settings to establish measurement noise.
Separate transferred bytes, source bytes, build time and time to the first
working control. Recheck the final site with the new tools enabled.

Keep physical device and assistive technology results separate from
browser emulation. Report any missing coverage and specific blockers.
The review may recommend a site-only update, a patch or a minor release.
Revisit [1.0](../roadmap.md#stage-15-10) with external candidate feedback.

## M363.1 Documentation site upgrade

An isolated checkout of [DioxusPress](https://github.com/dioxuspress/dioxuspress/commit/e87726a5f9cf64897a98c2b0ddf7fa854aa0363c)
used Dioxus 0.7.10 and the basic profile. Change the workspace requirement
in `Cargo.toml` from 0.10.0 to 0.12.0. Running
`cargo update -p dioxus-shadcn --precise 0.12.0` changed only the styled,
core and primitives packages in `Cargo.lock`. No Rust changes were needed.

For each build, run `npm run build` then `dx serve --web --no-default-features`
from `crates/app`. Compare `assets/tailwind.css` there with the tracked
root copy and sync the generated file back if needed. An incremental
build left the root copy stale even though the browser loaded the new CSS.
To roll back, restore both Cargo files and regenerate both stylesheets.

| Tailwind 4.1.18 full scan | Minified bytes | Gzip bytes |
| --- | ---: | ---: |
| 0.10.0 | 216,652 | 30,026 |
| 0.12.0 | 246,439 | 35,062 |

On both builds, Chrome without scripts found the same heading and ten
tree items on `/docs/guide/quickstart`. After hydration, ArrowDown and
Enter reached `/docs/guide/feature-tiers` without replacing the document.
Back restored the article. Selected colors matched across versions in
each theme. All ten labels fit a 247 px tree at a 320 px viewport.
Use the app's loopback port for this comparison. The dx 0.7.12 proxy
produced a 403 on the baseline content request due to an origin mismatch.
Direct same-origin requests passed with server protections unchanged.

## M363.2 Fullstack dependency alignment

Updating just the app from 0.10.0 to 0.12.0 left both versions of each
UI library in `cargo metadata --format-version 1`. The framework still
required 0.10.0. A source scanner taking the first matching package
could then choose the wrong styles.

In a temporary checkout, pin all framework dependencies in `Cargo.toml`
to the same local revision from M363.1 and align the direct requirement.
Regenerate `Cargo.lock`, check the resolved versions and run `npm run build`
for Tailwind. The graph contained one version of each library, 0.12.0,
and the generated scan selected the corresponding styled sources.
Rollback restores the previous revision and requirement together with
the original lockfile, then rebuilds CSS.

Chrome opened a server-rendered documentation deep link, hydrated the
tree and navigated to another article without a reload. On both pages
an email form submitted an invalid domain to the local server. The app
returned HTTP 500 with a validation message. The dialog displayed the
error in an alert, cleared it on edit and restored focus on Escape. This exercise
covered the rejection path only. The isolated database and loopback
mail configuration kept external services out of the trial.

## M363.3 Custom theme upgrade

In a third isolated app, update both the styled and core requirements
in `Cargo.toml`. Only the three UI libraries moved from 0.11.0 to 0.12.0
in `Cargo.lock`. Run the consumer's `npm run build:css` and build both
Web and Desktop targets with `dx build`. Restoring the manifests and
rebuilding reproduced all three tracked stylesheets byte for byte.

The same screen ran in Chrome at 375 and 1380 px and a native macOS
WebView at 1380 px. Launch the built app through macOS and focus both
the window and WebView before measuring. An inactive view reported
no visible input focus on either version. The active view showed the
same 2 px ring on both versions. Direct executable startup also hit a
macOS sharing service icon crash on the baseline.

- Place the menu trigger 6 px from the lower right corner. All six
  runs placed the menu above it with a 4 px gap, focused a menu item
  and returned focus to the trigger on selection.
- The existing two-layer indicator shadow survived. The primary Button
  now picks up the same custom `--dxui-depth-action` value. Review input
  borders and button depth when upgrading a custom theme.
- Set `data-dxui-motion="off"`, then change the Button background.
  Chrome and Desktop both ran a 150 ms color transition on 0.11.0.
  Both reported zero duration and no active transition on 0.12.0.

## M364.1 Startup measurements

Run `npm run verify:site-pages -- <pages-dir> --timings` on two release
builds with the Pages `wasm-opt -Oz` step. Chrome 159 used loopback gzip
without CPU or network throttling. Each of five pairs opens Dialog in a
fresh browser context and then in a new tab in the same context. Times
are medians in ms from navigation to a reachable trigger and to focus in
the form after clicking it. The narrow viewport measures layout on the
same machine, with no simulation of phone hardware.

| Build | Viewport | Cold trigger | Cold focus | Warm trigger | Warm focus |
| --- | --- | ---: | ---: | ---: | ---: |
| A | 1280 × 900 | 104.4 | 133.3 | 76.2 | 139.4 |
| B | 1280 × 900 | 69.5 | 127.5 | 68.7 | 128.8 |
| A | 375 × 812 | 77.4 | 131.8 | 91.8 | 129.2 |
| B | 375 × 812 | 70.8 | 123.3 | 65.2 | 114.9 |

Median transfer including navigation and headers was 1,868,850 bytes
cold and 1,401 warm in all four runs. Gzip body sizes were identical
across builds and widths. Wasm accounted for 1,789,951 bytes (95.9%),
CSS for 50,162 and JS for 26,436. Prioritize Wasm bytes in M364.3.
Repeat the paired runs before attributing a timing change to a patch.

## M364.2 Language during startup

The [Pages shell](0091-component-site.md#development-results) now
resolves the language before Wasm mounts. Delaying the binary used to
leave `/?lang=ZH_tw` in English. A second test with
`?lang=%09zh%0A` caught a switch back to English on mount. Passing the
three browser inputs directly through wasm-bindgen preserves whitespace
for the Rust tag parser.

The 11 cases in `verify:site-pages` passed at `/` and `/showcase/`.
The 102 component and 11 block translations match the 0.12.0 strings.
With JavaScript disabled all 117 routes and the 404 keep English links.
Both the original and translated builds also requested a missing
`/favicon.ico` in Chrome. Inlining the header mark removes that request.

## M364.3 Smaller Pages build

Use `--profile site-release` in the [Pages build](../quality-gates.md#ci-plan).
The default Web release in `dx` 0.7.12 sets Cargo's optimization level to
`s`. An explicit site profile inherits the workspace's `z` level. The
library, examples and CLI keep their existing build settings.

First hold the M364.2 binary fixed and change only Binaryen 134 flags.
Relative to `-Oz`, `--converge` added 166 gzip bytes and
`--reorder-functions` added 44,847. Merging similar functions saved
nothing. The best alternative, `-Os`, saved just 32 bytes. Keep `-Oz`.

Then change only the Cargo profile. Two builds gave identical JS and
Wasm files. Dialog still requests one stylesheet, one module and one
Wasm binary. The profile saves 196,056 cold bytes (10.5%) over M364.2.
The new shell costs 730 warm bytes over M364.1 including the site icon.
Inserting a second script with a query string passed the old asset check.
The updated check counts URL paths and rejects that control.

| Build | Wasm gzip | JS gzip | CSS gzip | Cold transfer | Warm transfer |
| --- | ---: | ---: | ---: | ---: | ---: |
| M364.1 | 1,789,951 | 26,436 | 50,162 | 1,868,850 | 1,401 |
| M364.2 | 1,788,837 | 26,436 | 50,162 | 1,868,466 | 2,131 |
| Site profile | 1,592,389 | 26,828 | 50,162 | 1,672,410 | 2,131 |

Median ms to focus in Dialog across two sets of five pairs on loopback
were within normal variation. The last two columns use a separate cold
test in Chrome 159 with 10 Mbps download and 40 ms latency via
`Network.emulateNetworkConditions`. Alternate build order over five
pairs per width with a fresh context per visit. Keep the same trigger,
focus and transfer checks as M364.1.

| Width | Cache | M364.1 | M364.2 | Site profile | M364.2 limited | Site profile limited |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1280 | Cold | 130.0 | 123.2 | 123.6 | 1,687.1 | 1,531.7 |
| 1280 | Warm | 130.6 | 123.4 | 121.3 | — | — |
| 375 | Cold | 126.6 | 116.2 | 112.9 | 1,675.4 | 1,517.5 |
| 375 | Warm | 121.1 | 113.8 | 113.6 | — | — |

All ten limited pairs reached the focused field sooner, by 141–176 ms.
Repeat the comparison after M365–M368 and when upgrading `dx`.

## M365.1 Configuring a text Button

The three existing Button examples show individual behaviors. To try a
combination and take it into an app, keep a single draft above them.
Show the real Button on the site's sample background next to its controls.
Stack the preview above the controls at narrow widths. Keep the code and
Copy action together, with the same install choice as the other examples.

Use all eight variants and four text sizes. Icon sizes need an icon and
an accessible name, so keep those in the icon demo. Preserve custom text
across language and install switches. Reset uses the current language's
default label. Loading temporarily disables interaction without discarding
the disabled setting.

Generate imports and an `rsx!` expression for a Dioxus component body.
Render the label as a Rust string expression so braces remain literal.
Compile the clipboard contents with just Button available. Verify the
rendered label, busy state and classes against the preview in both modes.

All 32 combinations produced distinct Button classes at 320, 375 and
1280 px. At 320 px with 200% text, the large loading Button wrapped
“Save changes” to 11 lines. Limiting horizontal padding on small screens
reduced this to two lines. The copied code includes the same classes.

The Chrome clipboard sample included Chinese text, quotes, a backslash,
`{user}`, a newline and literal HTML tags. Paste the import and expression
into a component body with the Dioxus prelude in scope. Two Rust 2021
apps rendered the exact preview text, classes, disabled state and
`aria-busy` through SSR. One enabled only the crate's `button` feature.
The other declared `components::ui` after `dxui init` and `dxui add button`
with the 0.12.0 CLI. M365.3 covers running the resulting apps in browsers.

## M365.2 Taking a form draft into an app

Keep the two existing examples and their imports. Put the starting
values in the Web entry point alongside language and density. A clean
example still uses the short call. Treat text as Rust string expressions
to preserve quotes, braces, newlines and Unicode.

- Feedback carries the note, validation attempt and last receipt. Clear
  should work after an empty submission and after success.
- Rename keeps the saved name and the next edit separate. Escape and
  Close return focus and keep the draft for reopening. Only Save changes
  the name outside the dialog. Start the copied app with the dialog closed.
- Each preview owns its state. Switch tabs, language and installation
  method without clearing it. Reset restores that example's initial
  values and leaves the selected density and neighboring previews alone.

At 0.12.0 typing in Rename immediately changed the saved label, even
on Escape. The new `checkFormDrafts` case in `npm run verify:site`
failed there before the change. It passed in Chrome and WebKit at
320 px after separating the two values. The reset checks preserve a
neighboring message and an accepted terms dialog. The existing density
test now checks the saved name in both copies of the entry.

Run `npm run verify:example-installs -- textarea_form dialog_form` and
repeat with `--copy` to compile each demo in isolation. Also check the
actual Web entries against the published 0.12.0 crate with
`cargo check --target wasm32-unknown-unknown`. Samples included an
invalid note, a feedback receipt and a saved name with a pending edit.

## M365.3 Configured Web installs

Extend the [isolated install check](../quality-gates.md#isolated-site-examples)
with `--run --playground`. Keep its clean EN/ZH clipboard comparisons.
Then edit each live example at 320 and 375 px by keyboard and touch.
Deny clipboard writes, verify the manual copy hint and unchanged
clipboard, then grant access and use the resulting text in a new app.

Button uses only the Button feature and needs a component body around
the copied RSX. For the other two, combine the copied source with the
configured entry. Check the same control in preview and app under the
strict policy, including a short invalid note and an unsaved rename.
After launch, submit a valid note and save the pending name.

The [two commands](../quality-gates.md#isolated-site-examples) passed
in Chrome 159 with the local 0.12.0 packages. Across 24 combinations of
example, installation, viewport and input method, clipboard denial left
the old text intact and retry copied the exact displayed code. The
optimized Pages build passed the same editing and copy checks. Running
the check against M365.1 caught the missing note in the Web entry.

All six Web apps matched their previews at both widths. The large Button
with a multiline label needed 50 px, so check for the 48 px minimum and
preserved line breaks. The browser tests emulate touch on a desktop.

## M366.1 Local color and shadow edits

The 0.12.0 guide shows a CSS rebranding example below the preview.
Trying it on the form requires editing styles outside the page. Add a
disclosure next to density and radius. Reuse ColorPicker for the page
and primary button text pairs. Seed its hex fields at catalog generation
with the same sRGB conversion as the preset checks. Keep original OKLCH
tokens until edited. Changing presets clears color edits. Reset also
clears incomplete input without losing project text or the site theme.

Show both contrast ratios against the 4.5 threshold for normal text.
Use the unrounded ratio for the decision. A weak pair should produce a
warning in the surrounding site theme. Invalid hex input should leave
the last valid preview and export intact. Offer fixed shadow values for
actions and surfaces using the existing depth tokens.

In the first build, choosing another preset while keeping a custom
shadow left the previous primary color in place. Dioxus 0.7.10 restores
omitted properties when updating the inline style string. Replacing a
rule scoped to the preview clears them. Reset also recreates the four
pickers so that even an invalid draft with no committed change clears.

Run `npm run verify:theme-presets` and the `checkThemeEdits` section of
`verify:site`. Chrome and WebKit passed all 33 presets, the four shadow
options and the text threshold on white (`#777777` fails at 4.48 and
`#767676` passes at 4.54). In Chrome, custom Nord and Dracula previews
passed axe and text contrast checks. The swatches, inline code and
preset list made both languages 441 px wide on a 320 px screen with
200% text before this task. Both now fit 320 px. The editor adds 9,619
gzip bytes of Wasm, 1 of JS and 10 of CSS to the M365 Pages build.

## M366.2 Reusing the preview in an app

Show the preset command and a Rust component with mode-specific imports.
When the user edits tokens, add a CSS block for the end of the Tailwind
input. Scope the rule to the selected preset and the project wrapper.
Use the same rule for the preview. Keep CSS out of the Rust component
so a designer can update colors without editing the component.

Install the three M365 examples in fresh Web apps in both modes. Run
the copied preset commands, append each rule and use the corresponding
wrapper. Compare a light and a dark preset on the same form and dialog.
Keep a sibling with just the preset to detect any leaked overrides.

The `verify:site` clipboard check failed on M366.1 with no CSS block.
It now matches the displayed CSS byte for byte with the active rule
and checks both imports. Reset removes the CSS block. For the Web trial,
copy the Button body and both form demos with their configured props
into one binary. Declare `components::ui` only once for source copies.
Use `button`, `textarea`, `dialog`, `input` and `label` with default
features off for the published 0.12.0 crate. Repeat with the local
0.12.0 CLI and no styled crate. Run `dxui doctor`, compile the
Tailwind v4 input and launch each `dx build --web` output under strict CSP.

| Preset | Page and text | Button and text | Shadow |
| --- | --- | --- | --- |
| Nord | `#FAFAFB` and `#141E36` | `#1D4ED8` and `#FFFFFF` | Deep |
| Dracula | `#171622` and `#F3F5FF` | `#A5F3FC` and `#042F2E` | Soft |

Chrome 159 at 375 × 820 px matched the preview in all four cases.
Compare computed colors or normalize hex first. The CSS build shortened
`#FFFFFF` to `#fff`. The primary Button matched the preview action.
The feedback error cleared on a valid submission. The open dialog used
the selected surface shadow and 28 px corners. Its focused field matched
the preview Input's 14 px corners and 2 px ring. Escape restored focus.
The sibling's colors and depth tokens matched the unedited preset.
Screenshots of each open dialog were byte-identical across installs.

## M367.1 First and second imports

On 0.12.0 the delivery check renders Dialog only with selected crate
features. Use identical Button and Button plus Dialog bodies in the
selected, all-features and copied apps. In the second copied app run
`dxui add button` and then `dxui add dialog`. Count the final UI tree
once, including the change in `mod.rs`. Check that every earlier helper
keeps its contents. Measure both copy scans separately from the crate
reference scans. Keep the native, unused and Swap controls from
[RFC 0088](0088-selective-delivery.md#decision-tests).

Run `npm run verify:delivery -- --cold` with a separate empty target
per app and repeat each link after rewriting its entry point. Report
Cargo times separately from gzip level 9 sizes. Check real app styles
independently with `npm run verify:scoped-css`.

The Button copy contains six files totaling 125,879 bytes. The generated
merge table alone accounts for 104,355 bytes (83%). Inside it, the
functional roots use 53,026 bytes and the longhand sets use 14,133.
Dialog adds ten files plus 197 bytes of module declarations for a net
increase of 39,294 bytes. All five earlier modules were byte-identical.
The Dialog copy also needs `serde` and, on Web, `serde_json` and
`wasm-bindgen`. The Button copy needs none of those direct dependencies.

With app discovery enabled in Chrome 159, all 279 SSR elements across
27 cases matched under both scans on plain and raised surfaces.
The loading Touch Button with app overrides fell from 20,086 to 5,129
CSS bytes. The open Dialog, Swap and DatePicker fixture went from
20,071 to 6,869 and the mixed Login block from 20,103 to 6,807.
The Swap target stayed at 44 px. Removing the density input removed
its unique 47 px probe even with automatic discovery enabled.

The release run used Rust 1.101.0, wasm-bindgen 0.2.129, Binaryen 134,
esbuild 0.25.9 and Tailwind 4.3.3. Both links produced identical sizes
for every app. Timings are single observations on a shared machine.
The last four columns are gzip bytes with app scanning disabled. Use
tokens alone for native controls, explicit enabled component files
plus density for selected features, the full styled directory for all
102 features and the UI directory for copies.

| Render | Cold ms | Relink ms | Wasm | JS | Wasm + JS | CSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 23909 | 3143 | 142656 | 9493 | 152149 | 2322 |
| Native, unused Button | 24793 | 2952 | 142656 | 9493 | 152149 | 2322 |
| Native with click | 23446 | 3219 | 163288 | 12763 | 176051 | 2322 |
| Selected Button | 24876 | 3410 | 198565 | 12763 | 211328 | 4574 |
| Selected Button with click | 24429 | 3122 | 198887 | 12763 | 211650 | 4574 |
| Button, unused Dialog | 24268 | 3157 | 198603 | 12763 | 211366 | 5499 |
| All, Button | 34264 | 3703 | 198610 | 12763 | 211373 | 20000 |
| Copied Button | 23331 | 3647 | 198220 | 12763 | 210983 | 4515 |
| Selected Button + Swap | 24151 | 3494 | 201147 | 12763 | 213910 | 4892 |
| Selected Button + Dialog | 26176 | 3941 | 228714 | 14045 | 242759 | 5499 |
| All, Button + Dialog | 43593 | 4918 | 228757 | 14045 | 242802 | 20000 |
| Copied Button + Dialog | 30878 | 6000 | 228154 | 14037 | 242191 | 5464 |

Unused Dialog added 38 code bytes. All features cost 45 extra for
Button and 43 extra with Dialog rendered. Rendering Dialog added
31,431 bytes with selected features and 31,208 in the copy. Both
clickable controls have the same JS size and differ by 35,599 Wasm
bytes. Keep the feature boundary and measure shared code separately.

## M367.2 Compact class merge data

On 0.12.0, 1,100 directional longhands occur in only 553 distinct
combinations of the 654 slot sets. If two longhands always appear in
exactly the same sets, keeping one ID for both preserves every subset
decision. Compute those IDs at generation time. Keep the row order,
sorted IDs and the existing Rust lookup. Shorten the repeated enum
paths in the generated root rules with module-local imports.

Compare all ordered pairs of sets with the original table, including
partial overlaps and unequal logical sides. Check identical crate and
template output, the browser cascade, SSR, CSS and the M367.1 release
renders. Keep the change only if source and transfer both shrink beyond
the repeat variation. Use the locked Playwright Chromium for table
generation because its supported CSS properties are part of the input.

Chromium 149 reproduced the original table. Chrome 159 generated
different data before the experiment. With Chromium 149, the generator
now checks all 427,716 ordered subset decisions. Substituting a different
row or assigning one ID to every slot failed the comparison. The two
generated files are identical. The rule list matched the original
after removing the enum prefixes. No change to the lookup or public
API is needed.

`npm run verify:class-merge` covered 1,280 component and 9,316 user
utilities before and after. All 67,547 browser decisions agreed with
the model. Both runs found zero false removals, lost classifiable
overrides or dropped user tokens. The same 393 unclassified overrides
remain outside [RFC 0076](0076-user-class-overrides.md).

Keep the smaller table. It fell from 104,355 to 83,723 bytes.
The first Button copy fell to 105,247 bytes (16.4% smaller) and the
copy with Dialog to 144,541. The incremental Dialog cost stayed at
39,294 bytes. Existing copies can keep their helpers or update the
generated table from the matching CLI after reviewing `dxui diff`.

The same release settings with `npm run verify:delivery` produced
the following combined gzip bytes. Repeat variation was zero.
JS and CSS sizes stayed the same. The native controls matched M367.1.
This run shared a Cargo target, so compare sizes only.

| Render | M367.1 | Compact | Wasm saved |
| --- | ---: | ---: | ---: |
| Selected Button | 211328 | 209971 | 1357 |
| All, Button | 211373 | 210014 | 1359 |
| Copied Button | 210983 | 209545 | 1438 |
| Selected Button + Dialog | 242759 | 241479 | 1280 |
| All, Button + Dialog | 242802 | 241492 | 1310 |
| Copied Button + Dialog | 242191 | 240812 | 1379 |

## M367.3 Refresh scoped scans on explicit writes

In a 0.12.0 Button app, enabling Dialog left the stylesheet without
`dialog.rs` after both `dxui theme add nord` and `dxui add button`.
`doctor` correctly reported the stale scan. An unfinished helper gate
at the end of the library went undetected. Trying an unsupported
version with no lockfile created a Cargo.lock before the error.

Use locked, offline Cargo resolution for scoped scans. An app without
a current lock and cache must run `cargo fetch` or build first. Keep
plain setup, broad mode and explicit copy setup available independently.
Use the same selection as scoped init when adding copies or themes to
an existing scoped app. Validate before writing, replace only the
managed region and leave doctor read-only. Reject ambiguous gates
and unknown versions. Try the existing layout under 0.13 in a temporary
app without changing package versions.

Compare each automatic result with manual repair, including removal
of Dialog. Check actual Tailwind output, custom rules, moved paths,
edited modules and full tree snapshots on errors. Keep the automatic
refresh only if it fixes the stale build and leaves user CSS intact.

Keep the refresh. In `npm run verify:scoped-css`, enabling Dialog and
adding Nord on the previous CLI left the built stylesheet without
`.overscroll-contain`. The updated CLI included it. After removing
Dialog, adding the already installed preset removed that selector.
All 27 SSR comparisons still passed. The setup tests compare the result
of adding a Label or a theme with two successive manual repairs.
Removing Dialog restored the exact Button stylesheet, including the
extra source, CRLF and custom rule. Doctor detected drift without
changing any file.

Separate offline apps used the published 0.11.0 and 0.12.0 crates and
a temporary path dependency with the current sources labeled 0.13.0.
Each passed both feature changes with a locally edited Label. Moving
the app and its sibling library together invalidated an absolute path.
Adding Label again restored the path and kept the edit. With the
unsupported 0.14 fixture, incomplete or stacked gates, bare lists of
conditions and missing lockfile, the snapshot checks found no writes.

## M368.1 Motion demand

The [issue query](../roadmap.md#motion-demand) returned two issues
across all states and no motion matches on 2026-12-31. Including
reordering, counters and loading terms also returned no matches.
The eleven blocks provide these checks against real interactions.

| Interaction | Existing use | Decision |
| --- | --- | --- |
| Enter and exit | Schedule opens a Dialog. Dashboard has a mobile sidebar. | Keep the existing overlay transitions and focus management. |
| List order | Dashboard sorts five orders by amount. Schedule sorts by time. | Keep the new order immediate. Neither surface requests coordinated movement of rows. |
| Changing numbers | Pricing switches periods. Checkout recalculates its total. Inbox updates unread counts. | Show the final amount and unit together. Interpolated amounts would be misleading. |
| Loading and progress | Signup updates a strength meter on each edit. The upload example can add and remove files. | Keep Loading and Spinner for indeterminate work. Exercise a reversible, timed fill on bounded Progress. |

In the existing English upload example in Chrome 159, set
`--dxui-duration-fast: 2s` and `--dxui-ease: linear` on its preview.
The Add button picked up both values. The progress fill stayed at
150 ms with the default cubic Bézier curve. Pressing Enter moved the
count from three to four of five and kept focus. The untested case is
what happens to that fill when the user immediately removes a file.

Try the two timing utilities on the example's `indicator_class`.
Keep the existing width transition and both motion opt-outs. Verify
the actual example in the visual demo with keyboard input, mid-flight
reversal, unmount, local opt-out and live changes to the system
preference. Recheck the Button build. Revisit a separate primitive
if the [block criteria](0082-blocks-and-block-driven-components.md#when-a-block-adds-a-component)
are met and this experiment cannot deliver the requested behavior.

## M368.2 Reversible upload feedback

Keep the [upload recipe](../../site/src/examples/progress_upload.rs).
Only the example opts into the fast duration and easing. The visual
demo imports the same source. No primitive, dependency or script is
needed in the user's app.

The original fill failed the 2 s timing check at 0.15 s. In
`npm run verify:motion`, Chromium 149 and WebKit 26.5 now use the
requested duration and linear easing. Pause the width transition
halfway from 60% to 80%, then press Remove at 70%. The bar reverses,
the count and accessible value immediately read three of five, and
focus stays on Remove. Turning off motion locally or through the OS
finishes the change immediately. Navigating away cancels an active
transition. Both engines passed under strict CSP.

All twelve release pairs from `npm run verify:delivery` repeated the
M367.2 code and CSS sizes. Button alone still uses 209,971 gzip bytes
of Wasm and JS with selected features and 209,545 in a source copy.

Both `npm run verify:example-installs -- --run progress_upload` and
the same command with `--copy` exercised bilingual clipboard contents
and a fresh Web app. Each applied a 90 ms override and kept controls
usable at 320 px and double text size. Chrome 159 on the optimized
Pages build kept the count on a language change and respected reduced
motion after the switch.

## M369.1 Narrow screens with larger text

The 0.12.0 development build at `07edc1a6` fits the ordinary route
checks. With a 200% root font the home page measures 528 px and the
visual demo 378 px at a 320 px viewport. The category picker and
layout controls share a rigid row. The settings switches and density
controls also compete for space with their labels.

Keep the shared example usable when copied into a narrow column.
Let rows wrap or stack based on available space, keep the switch and
button targets intact and allow vertical scrolling in the dialog.
Check the document and individual controls at 320 and 375 px in both
directions. Exercise keyboard focus through the dialog and keep the
normal side-by-side comparison as a control. Leave component defaults
and consumer styles unchanged.

| At 200% text, Chrome 159 | Before, 320 / 375 px | After, 320 / 375 px |
| --- | --- | --- |
| Home, extra page width | 208 / 153 px | 0 / 0 px |
| Visual demo, extra page width | 58 / 3 px | 0 / 0 px |
| Open dialog, extra horizontal scroll | 0 / 0 px | 0 / 0 px |

The initial fix passed the width checks but split five short English
words in the catalog and setup panel. Keep the language and Copy in a
wrapping toolbar and give each installation choice a full row when
needed. The home test opens the panel and measures each word and
the gap to Copy. Both Chrome 159 and WebKit 26.5 passed in English and
Chinese, LTR and RTL. A normal 320 px gallery still has two columns.

The two home clipboard exports ran in fresh Web apps with the local
CLI and compiled Tailwind. The English crate example and Chinese
source copy both saved changes and returned focus at both widths.
Only the code panes and tall dialog need their own scrolling.

`npm run verify:visual` and `npm run verify:controls` passed under
strict CSP, including both installation modes. The default and raised
forms keep the same widths. Raised actions have a stronger lower edge
and the panel casts a wider shadow. Hover and press change the enabled
actions in both modes. Disabled and busy actions remain inactive.
Cancel gets the initial focus ring, Tab reaches Confirm and Escape
returns to Save. Compact, comfortable and touch tools keep their
original heights. The inspector label moves above the input and switch
when the row becomes too narrow.

A separate 200% check covered 280 combinations of 35 palettes, two
languages, two directions and two widths. Finish transitions before
sampling text contrast. Measure the thumb against the track so the
expanded touch target does not count as clipped content. All passed.
The [local screenshot review](../components/screenshot-artifact-retention.md)
keeps the pairs outside Git in `target/visual/m369-07edc1a6/`.
The four `home-before-*` and `home-after-*` pairs are 320 × 780 PNG files,
the preview pair is 320 × 760 and the light and dark comparisons
are 1160 × 830.

## M369.2 Physical Safari and modal focus

On the 0.12 development build at `57857acb`, tap Rename project and
Close in iPhone Safari 27.3.1. Safari focuses the surrounding preview
tab panel during the first tap. The modal records that panel and
restores it on close. Keyboard activation already focuses the trigger.

Give the existing modal scope the button that actually opened it,
as Sidebar already does. Cover Dialog, Sheet, Drawer and AlertDialog
in the crate and copied sources. Leave programmatic opens, outside
focus changes, Popover and Dropdown alone. Check the first pointer
activation before any keyboard check can focus the trigger. Repeat on
the same phone after rebuilding the site. The four-side Sheet demo
also reproduced the failure. Its four ordinary buttons open one
controlled sheet, so each must identify itself before opening it.

Focusing on every click broke the site's Ctrl+K shortcut. Search
invokes the trigger with a programmatic click and must return to
the control that received the shortcut. In WebKit, focusing on the
primary mouse release from a click or tap fixed the pointer case
while leaving synthetic clicks alone. Keep the click handler itself
synchronous.

After a tap and Close, reopen Share preview with Enter at 200% text.
At 320 × 375 WebKit 26.5 showed just 11 px of the 88 px read-only
field. Applying the existing Tab wrap scroll to initial focus moved
the field fully inside the panel. Keep the guard for users who have
already focused a control during the opening frame.

### Device results

SafariDriver reported a physical iPhone (`iPhone15,4`) running iOS
and Safari 27.3.1. The viewport measured 393 × 695 CSS px. Four
1179 × 2556 PNG files remain local in `target/visual/m369-iphone/`.

| Surface | Result |
| --- | --- |
| First focus fix, touch | Rename, all four Sheet positions, Drawer and AlertDialog returned focus to their own buttons after Close or Cancel. The share URL was fully in view at 250% text. |
| Candidate, filter Sheet | At 200% text, open the filter programmatically and swipe the panel. Its scroll position went from 0 to 158 px, stayed at 158 on a second swipe and returned to 0. The page stayed at 0. Close released the scroll lock. |
| Candidate, OTP | Safari editing commands normalized `01-23 45` to `012345`. A touch on the left half of slot three placed the caret at offset two. Deleting and inserting `8` produced `018345` with the caret at offset three. |
| Published HTTPS site, OTP | Tapping Copy on the source tab resolved the clipboard write, announced success and reset after two seconds. No clipboard contents were read. The LAN candidate used HTTP without the Clipboard API. |
| Revised candidate, ordinary Safari | The tester [pasted a code after two taps](#native-otp-editing-menu) with the input styles from `41287a8b`. |
| Revised candidate, touch | At the default 16 px root size, Rename, all four Sheet positions, Drawer and AlertDialog opened with focus inside. Close or Cancel returned focus to the exact opening button and released the scroll lock in all seven cases. |
| Revised candidate, filter Sheet | A tap at 75% text opened the filters. At 200% text the keyword field had focus and swipes moved the panel from 0 to 158 to 158 to 0 px. The page stayed at 0. Close returned focus to the filter button and released the lock. |
| Revised candidate, search | Focus the Source button and invoke the search trigger programmatically as the site shortcut does. The combobox received focus. WebDriver Escape returned focus to Source. |

SafariDriver delivered key events but inserted no text in either
the OTP or a plain HTML input. The visual viewport stayed at 695 px.
In ordinary Safari on the published site, the tester confirmed that the
numeric keyboard opened and left the input visible. Tapping after copying
digits did not show Paste. The published example and the candidate at
`eed7e38f` used the same OTP input.

The repeat run on the same phone covered the shortcut correction in
`a354f862`. Some SafariDriver taps produced no page events. After a
136 px scroll, a click at viewport y=331 landed at y=195. Adding the
scroll offset to the touch coordinates hit the intended button.
The seven default-size cases above required a touch pointer event,
a click and a focus check on both open and close. The search check
exercised the programmatic path without a hardware keyboard. See the
[separate Android run](#physical-android-chrome) below.

WebKit 26.5 failed the initial touch tests on the old site. Chromium
149 passed the mouse control. Both passed the eight modal examples
and returned focus after Ctrl+K and Meta+K on the revised build.
Repackage from an empty Pages output directory for
inline script changes. The incremental build reused the old script
under the same asset name. A clean build revealed the entire field
and passed the keyboard checks. Both the Dialog and four-side Sheet
standalone source copies passed under strict CSP. Relative to the
M370.1 rehearsal, the site added 2,305 gzip bytes of Wasm and three
bytes of JavaScript. CSS stayed the same size.

### Native OTP editing menu

The 0.12.0 input covers all six slots but has zero opacity. On iOS,
[WebKit suppresses the selection assistant](https://github.com/WebKit/WebKit/blob/main/Source/WebKit/UIProcess/ios/WKContentViewInteraction.mm)
when the selection is transparent or fully clipped. Check the rendered
input in the site and both install modes. Keep the native control at
normal opacity and hide only the duplicate paint. The slots and group
still own the digits, selection, caret and focus outline. Keep the same
keyboard, autofill and pointer behavior without requesting clipboard
access.

Compare the old and new controls with text selected and in forced
colors. In ordinary iPhone Safari, clear the example, tap the focused
field again and paste `012345` using the system menu. Confirm all six
digits including the leading zero. A browser style check or a scripted
text insertion cannot establish that the iOS menu appeared.

On the earlier build, WebKit 26.5 and Chromium 149 both reported
zero opacity. With the revised styles both reported one and passed
the English and Chinese site checks, including RTL, double text and
editing a selection. WebKit tapped the far edge of slot six. Chromium
clicked it. In both engines, the caret and full-selection screenshots
matched the same field with zero opacity pixel for pixel. Chromium
also matched in forced colors. Both fresh install modes passed the
same input and selection checks under strict CSP.

**Manual paste passed.** In ordinary Safari on the same iPhone, the
tester tapped the field twice and successfully pasted the code on the
local candidate with the `41287a8b` fix. This result covers that gesture
on the candidate. The published 0.12.0 page still has the older styles.

### Physical Android Chrome

The Redmi K30i 5G ran Android 12 and Chrome 151.0.7922.71. USB port
forwarding exposed the local Pages build with the `41287a8b` input
styles and strict CSP at a loopback origin. The Chrome DevTools
Protocol sent touch and editing commands to one Chinese test tab.
The figures below are rounded CSS pixels from the phone.

| Check | Result |
| --- | --- |
| OTP keyboard | Tapping the example without scrolling reduced the visual viewport from 393 × 766 to 393 × 418. The field spanned y=189 to 229 within the smaller viewport. |
| OTP editing | Selecting the initial `12` and inserting `01-23 45` produced `012345`. Tapping the left half of slot three put the caret at offset two. Delete followed by `8` produced `018345` in the input and slots, with the caret at offset three. |
| OTP paste, shortcut | After clearing the field, a Ctrl+V command with `012345` on the clipboard produced a trusted `paste` event followed by trusted `beforeinput` and `input` events of type `insertFromPaste`. The input and all six slots retained the leading zero. |
| OTP paste, manual | On the same phone, the tester long-pressed the OTP field in Chrome, saw “粘贴” (Paste) in the Android menu and successfully pasted the code. |
| Modal focus | Rename, all four Sheet positions, Drawer and AlertDialog opened with focus inside. Close or Cancel hid each panel, released the scroll lock and returned focus to its own button. |
| Filter Sheet | With the keyword field focused and text enlarged to 200%, swipes moved the panel from 0 to 87 to 87 to 0 px. Page scroll stayed at 986 px throughout the swipes. Close restored focus to Filters, released the lock and dismissed the keyboard. |
| Code copy | On the OTP source tab, tapping Copy resolved the clipboard write. The button showed “已复制” and the status read “已复制到剪贴板”. Both reset after two seconds. The test did not read the clipboard. |

## M369.3 Safari and VoiceOver

On 2027-01-01, Safari 27.3 on macOS 27.3 ran the Chinese Pages
candidate with the `41287a8b` input styles and strict CSP. System audio
alone was inconclusive. AppleScript sampled VoiceOver 10's **last
phrase** while the local Safari test window was in front. We compared
changes with the focused element in Safari. The excerpts below show
the reported text. Sampling may miss short or repeated phrases.

| Workflow | Observed in Safari | VoiceOver output |
| --- | --- | --- |
| [Site search](../../site/src/search.rs) | Command+K opened 113 results. Type `button`, press Down, append `zzzz` and press Escape. With no matches, Tab and Shift+Tab also reached Close and the input. | “2 个结果”, “Button Group 按钮组 操作与命令 (2 of 2)” and “0 个结果”. The input read “搜索 … expanded combo box”. Escape returned to “搜索组件和区块 dialog pop up button”. |
| [Button playground](../../site/src/pages/button_playground.rs) | Tab from the label through style, size, loading and disabled. Space toggled each switch. Shift+Tab returned to loading. Reset cleared both. | “按钮文字 保存更改 text entry area”, “主要 样式”, “中号 尺寸”, “加载中 off switch”, “on 加载中 switch”, “禁用 off switch” and “on 禁用 switch”. |
| [Theme controls](../../site/src/examples/theme_controller_picker.rs) | Right moved focus. Space selected light, dark and system. In the [editor](../../site/src/pages/theme_preview.rs), use white with `#777`, `#xyz` and `#767676`. Reset restored Nord. | “当前主题为浅色”, “当前主题为深色” and “当前主题为跟随系统”. The editor read “页面文字 4.48∶1 · 对比度低”, “页面文字 edit text invalid data” and “页面文字 4.54∶1 · 通过”. |
| [Dialog](../../site/src/examples/dialog_form.rs) | Tab cycled from the project field through Save and Close. Shift+Tab wrapped to Close. Escape restored the trigger. | “项目名称 edit text 重命名项目 关闭对话框前，键盘焦点会留在框内。 web dialog”, “保存 button”, “关闭 button” and “重命名项目 dialog pop up button has keyboard focus”. |
| [OTP](../../site/src/examples/input_otp_basic.rs) | One field accepted `01-23 45` as `012345`. Tab reached the dependency disclosure. Shift+Tab returned to the field. Delete the last digit and enter another one. | “验证码 已输入 2 位，共 6 位。” and, on return, “验证码 已输入 6 位，共 6 位。” Two edit runs produced digit feedback, including “5” and “8”, without a separate count in the samples. |

When Safari omitted the focused element during text selection,
VoiceOver still read “contents selected” with the OTP or color field
name before the caret moved. The OTP count describes the field on
focus. It is not a live region. See the separate [Windows results](#m3693-chrome-and-nvda).

### Feedback confirmation

In the [feedback form](../../site/src/examples/textarea_form.rs), Tab from
“版本反馈” through the three examples to “提交反馈”. Submitting `abc`
kept focus on the button and announced “请至少输入 12 个字符再提交。”
Shift+Tab back to the field repeated that message with “invalid data”.
On the original candidate, submitting each of the three
valid presets displayed a receipt, but none of the three appeared in
the sampled speech. Submitting the empty field on the same button
produced the validation message again.

The error message changed inside an existing live region. The receipt
and its status region mounted together. The revised example keeps
`role="status"` mounted from the first render. Only the receipt fades
in. The empty region stays outside the grid layout.

**Safari retest passed.** With focus still on “提交反馈”, VoiceOver
reported “已提交” followed by the correct text for **three of three**
presets, up from zero of three. The same short input still produced
the validation message. This change affects the site example and its
copied source. It does not change the Textarea component API.

The [browser regression check](../../scripts/site-verify.mjs) failed on
the previous build in both WebKit 26.5 and Chrome 159 because there was
no status region before submission. Both passed with the revised
example. The check verifies the same node receives successive messages
and stale text clears on validation, editing or reset. Chrome also
verified the fade and the motion-off path.

## M369.3 Chrome and NVDA

On 2027-01-01, the tester ran the Chinese Pages candidate with the
[feedback fix](#feedback-confirmation) (`99b1508b`) on a physical PC
with **Windows 11 Pro 26H2 (x64), Chrome 159.0.8154.113 and NVDA 2025.3.2**.

**Feedback passed.** The browser helper submitted `abc`, then each of
the three presets in order. The tester heard the minimum-length error
once and “已提交” with the correct text for all three presets. A
separate Chrome run on macOS verified the page messages and focus
on “提交反馈” after each submission.

**All five workflows passed the assisted review.** Chrome passed six
page checks, counting theme selection and color validation separately.
The tester then confirmed by ear that NVDA read normally throughout.
The table lists the controls and states exercised during that run.
The Chinese labels come from the examples. No speech transcript was captured.

| Example | What the browser helper verified |
| --- | --- |
| [Dialog](../../site/src/examples/dialog_form.rs) | “重命名项目” opened on “项目名称”. Focus moved to “保存” and “关闭”. Tab wrapped to the field, Shift+Tab wrapped back to Close and Escape returned to the trigger. |
| [OTP](../../site/src/examples/input_otp_basic.rs) | “验证码” filtered `01-23 45` to `012345`. Focus moved to “示例依赖” and back to the field. The displayed count went from 2 to 6, then 5 and 6 when the last digit changed to 8. |
| [Site search](../../site/src/search.rs) | `button` returned “2 个结果”. Down highlighted Button Group. Appending `zzzz` returned “0 个结果”. Escape restored focus to “搜索组件和区块”. |
| [Button playground](../../site/src/pages/button_playground.rs) | Focus followed “按钮文字”, “样式”, “尺寸”, “加载中” and “禁用”, then returned to “加载中”. Each switch changed from off to on and retained focus. |
| [Theme picker](../../site/src/examples/theme_controller_picker.rs) | Focus followed the selection controls for “浅色”, “深色” and “跟随系统”. The pressed button and current theme text agreed after each choice. |
| [Theme editor](../../site/src/pages/theme_preview.rs) | With “页面背景” set to white, “页面文字” at `#777` showed “对比度低” at 4.48∶1. The helper checked `aria-invalid` at `#xyz`, moved focus away and back, then verified “通过” at 4.54∶1 for `#767676`. |

The Windows helper used scripted focus, input and keyboard events.
It checked page state while the tester listened to NVDA. This run
did not cover physical keystrokes through NVDA or the Windows clipboard.
No speech issue was reported in these workflows.

## M370.1 Release rehearsal

The rehearsal used `58a57a51` with package versions at 0.12.0 and
predates the [physical Safari follow-up](#m3692-physical-safari-and-modal-focus).
The working tree used in `npm run verify:release` passed 813 workspace
tests, the separate registry test target, 102 independent features,
generated fixtures, hydration, 62 strict CSP cases and the API gate.
The four packages also passed a locked all-features check on Rust 1.88.
With `cargo semver-checks -p <crate> --baseline-rev v0.12.0 --all-features --release-type minor`,
core, primitives and styled each passed all 202 applicable checks.

`cargo publish --workspace --locked --dry-run` verified all four packages
against the local temporary registry. Cargo warned that each version
already exists and skipped all uploads. A release with new version
numbers will need its own locked dry run.

### Upgrade and rollback

Run `npm run verify:example-installs -- --run --customize` and repeat
with `--copy`. Both fresh installations ran the Dialog form and Data
Table with the English and Chinese clipboard checks, custom classes,
Nord and Dracula, and motion off under strict CSP. The separate home
exports are covered in [M369.1](#m3691-narrow-screens-with-larger-text).

Build the previous CLI from the published 0.12.0 archive and the
candidate from the workspace. Use separate executables because both
report 0.12.0. Test the Wasm target, `dxui doctor` and Tailwind in both
directions. The two round trips restored byte-identical project files
and compiled stylesheets.

- Crate app. Start with the registry Button and a scoped scan. Switch
  to the candidate path with Button and Dialog. Fetch offline. Doctor
  reported the stale scan. Refresh with `dxui init --crate --scoped`.
  Dialog styles appeared and the custom rule survived. Restore the
  original manifest, lock and CLI, then rerun the same init command.
- Copy app. Edit the Button weight locally. Candidate `dxui diff button`
  found both the edit and the changed merge table. Adding Button again
  preserved all files. Both the original and compact tables compiled
  with the edit, with identical CSS. Restore just the original table
  and rerun the released CLI checks.

### Final site cost

Two independent Pages builds produced the same assets. Chrome 159
loaded 1,610,246 gzip bytes of Wasm, 26,827 of JS and 50,324 of CSS.
Median transfer was 1,690,428 bytes cold and 2,131 warm. This retains
178,422 bytes of cold savings against M364.1 (9.5%) after adding
18,018 bytes since the initial site profile trial. Warm transfer grew
730 bytes from the original shell.

Use the same `verify:site-pages -- <pages-dir> --timings` test and five
pairs per build as M364.1. Times are medians in ms. Loopback variation
is too large to claim a consistent improvement in focus time.

| Build | Width | Cold trigger | Cold focus | Warm trigger | Warm focus |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 1280 | 93.9 | 136.9 | 69.4 | 131.8 |
| B | 1280 | 74.4 | 128.8 | 66.3 | 126.7 |
| A | 375 | 106.3 | 136.4 | 66.9 | 118.1 |
| B | 375 | 72.8 | 121.6 | 91.5 | 119.7 |

Repeat the M364.3 network test against the original 0.12.0 Pages build
at 10 Mbps and 40 ms latency. One original visit also fetched a
1,416-byte favicon response. Count it separately from the page and
three assets and retain that visit in the timing sample. All ten pairs
reached the focused field sooner on the candidate. At 1280 px the
median fell from 1,696.8 to 1,556.2 ms, with a median paired saving
of 141.3 ms. At 375 px it fell from 1,687.7 to 1,555.4 ms, with a
median paired saving of 132.7 ms. These are local simulations.

### Final delivery cost

Repeat `npm run verify:delivery -- --cold` with the M367.1 toolchain
and CSS inputs. All 12 clean builds and relinks matched M367.2 for
gzip bytes. Some builds overlapped packaging and browser checks. Use
the times below as observations only. They cannot establish a change
in compiler performance.

| Render | Cold ms | Relink ms | Wasm | JS | Wasm + JS | CSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 60634 | 11556 | 142656 | 9493 | 152149 | 2322 |
| Native, unused Button | 41906 | 5085 | 142656 | 9493 | 152149 | 2322 |
| Native with click | 34505 | 4377 | 163288 | 12763 | 176051 | 2322 |
| Selected Button | 40814 | 5751 | 197208 | 12763 | 209971 | 4574 |
| Selected Button with click | 35412 | 4437 | 197556 | 12763 | 210319 | 4574 |
| Button, unused Dialog | 34608 | 3743 | 197247 | 12763 | 210010 | 5499 |
| All, Button | 45162 | 6270 | 197251 | 12763 | 210014 | 20000 |
| Copied Button | 46106 | 6812 | 196782 | 12763 | 209545 | 4515 |
| Selected Button + Swap | 36784 | 4390 | 199849 | 12763 | 212612 | 4892 |
| Selected Button + Dialog | 34942 | 4213 | 227434 | 14045 | 241479 | 5499 |
| All, Button + Dialog | 45005 | 4834 | 227447 | 14045 | 241492 | 20000 |
| Copied Button + Dialog | 29633 | 5506 | 226775 | 14037 | 240812 | 5464 |

The first Button copy still takes 105,247 source bytes. Dialog adds
39,294 bytes and reuses existing helpers. Enabling every feature adds
43 gzip bytes of code to Button. Scoping its CSS saves 15,426 gzip
bytes over a full scan in this fixture. With application scanning
enabled, `npm run verify:scoped-css` matched all 279 SSR elements across
27 cases. Keep the scan choice explicit.

## M370.2 Release recommendation

**Target 0.13.0 for the combined changes.** Keep the current release
and site at 0.12.0 during review. The three Rust APIs passed, but
the CLI now resolves scoped scans with a locked offline graph and
refreshes them on explicit component and theme writes. A script that
previously relied on init to populate its lockfile must fetch first.
That change exceeds the [patch scope](../release.md#versioning-policy).
A site update alone would leave existing CLI users with the stale
scan reproduced in M367.3.

| Evidence | Consequence for users |
| --- | --- |
| M363 upgrades from 0.10 and 0.11 | Align framework and app requirements, regenerate Tailwind and check custom shadows. Updating only one dependency left duplicate UI versions. |
| M364–M366 startup and authoring | Keep bilingual boot, editable examples and scoped theme exports. The final cold page saves 9.5% against M364.1. |
| M367 selective delivery | Keep explicit features and scoped CSS. The first Button copy shrank by 20,632 bytes and adding Dialog reused its helpers. |
| M368 motion | Reuse the existing Progress timing tokens. Reduced motion, interruption and unmount passed without a new dependency or public API. |
| M369–M370.1 validation | Keep the narrow-screen, modal focus, OTP input and [feedback confirmation](#feedback-confirmation) fixes. Both fresh app modes and rollback passed. The [iPhone](#device-results) and [Android](#physical-android-chrome) checks passed. [VoiceOver](#m3693-safari-and-voiceover) and [NVDA](#m3693-chrome-and-nvda) covered all five workflows and the feedback retest. |

For an upgrade from 0.12, follow the [migration notes](../../CHANGELOG.md#0130---2027-01-01).
Review customized modules with `dxui diff` before adopting the compact
table. Restore the original CLI, Cargo files, local helpers and CSS on
rollback, then regenerate Tailwind.

The current rehearsal used existing versions. After choosing
new versions, repeat the release gate, strict API checks, locked dry
run and both fresh installs with the versioned instructions.

The [feedback queries](../release.md#release-candidate-feedback) on
2026-12-31 returned zero open reports and only the closed
[intake test](https://github.com/dioxuspress/dioxus-ui/issues/1).
The other issue concerns a plugin. There is no qualifying outside
candidate report. Reassess 1.0 when the query yields a verified app
report from an external developer and all candidate issues have a
recorded disposition.

## M371.2 Drawer focus during a display transition

On the 0.13.0 branch, [Linux CI](https://github.com/dioxuspress/dioxus-ui/actions/runs/53092981201/attempts/1)
missed Decrease after switching languages. The local development build
also missed the first action in the second Drawer at double text size.
Chromium 149 recorded a close at 363 ms, a reopen at 502 ms and the old
display transition ending at 508 ms. The open panel had no visible
focus targets in that frame. Focusing the panel failed too. The trigger
kept focus while the document was scroll locked.

Reproduce the missing layout for one opening frame in the site test.
Allow the shared modal script one more frame only when the open panel
has no layout box. Keep the close and removal checks before locking
scroll and preserve focus already inside. Check Escape, focus return,
both installation modes, the release gate and the packaged scripts.

The [regression check](../../scripts/site-verify.mjs) hid the goal
panel for one frame. It failed on the original Pages build and passed
12 consecutive times on the revised development build. Chrome 159 and
WebKit 26.5 each passed five rounds on the revised Pages build. The
double-text action sequence failed on the second run before the fix
and passed 65 consecutive runs after it. Both Drawer examples passed
in fresh crate and copy apps. The motion suite, all 62 strict CSP
fixtures and the full release gate passed.
