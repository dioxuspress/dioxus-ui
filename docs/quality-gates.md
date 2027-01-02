# Quality Gates

This document defines local and CI verification commands for `dioxus-shadcn`.

## Default Local Gate

Run before committing implementation changes:

```bash
cargo check --workspace --all-features
cargo test --workspace --all-features
```

These commands should stay fast enough for regular development.

When worktrees share a Cargo target directory, check the site in the
second tree with `cargo check -p dioxus-ui-site -vv`. The cached build
script must read the active tree's registry and translations. Keep its
watched paths relative to the package directory. A path captured when
compiling the script can point at a worktree that has since been removed.

## Source-Copy Gate

Run after changes to CLI, registry, templates, or component dependencies:

```bash
cargo test -p dioxus-shadcn-cli --test setup
cargo test -p dioxus-shadcn-cli --test registry
cargo test -p dioxus-shadcn-cli --test template_parity
scripts/generated-fixture-smoke.sh
```

This verifies:

- `dxui doctor` leaves the app unchanged, including when it lacks a lockfile.
  After that check, the copy fixture seeds its lockfile from the workspace
  and updates it offline so CI only needs the locked dependencies.
- every template item matches its crate module, or the primitive, core, or
  shared helper it inlines, apart from the crate-only items the test lists
  (see RFC 0066). A failure shows both copies at the first difference.

- public registry component names match `dioxus-shadcn` crate feature names.
- public registry components have docs pages and catalog entries.
- registry template source and target paths match generated module names.
- every template file is registered exactly once, including the helpers in
  `helpers/` (RFC 0074).
- each component or helper template's `super::` imports match its registry
  dependencies in both directions. [Data Table](rfcs/0142-data-table-source-copies.md)
  also checks a clean copy and custom edits to optional components.
- `scripts/feature-check.sh` covers every public component feature.
- `dxui list` returns public components.
- `dxui init` creates the generated project structure.
- `dxui add` can add every public component.
- generated `mod.rs` includes every public component and the helpers they use.
- generated code does not import `dioxus-shadcn-core` or `dioxus-shadcn-primitives`.
- generated source compiles with Dioxus 0.7 and the script dependencies
  (`serde`, plus `serde_json` and `wasm-bindgen` for Wasm), denying warnings once
  the `allow(dead_code, unused_imports)` header of the generated `ui/mod.rs`
  is removed, so an unused private helper or import in a template fails.
- an app binary that uses Button, Dialog, and Popover builds while denying
  warnings, with that header in place.

## Selective delivery

Run `npm run verify:delivery` after changing packaging, class merging or
shared helpers. Install the locked npm dependencies, fetch the workspace
Cargo dependencies and install `wasm32-unknown-unknown`, Binaryen
(`wasm-opt`) and the `wasm-bindgen` CLI version in `Cargo.lock`. The script
checks `WASM_BINDGEN`, the Dioxus CLI tool cache and then `PATH`. It builds
the local CLI and isolated Web consumers offline in temporary directories.

Each row reports Cargo milliseconds and raw and gzip level 9 bytes for
optimized WASM and bundled JS. The first row uses a fresh target. Later
rows share the dependency cache. For independent cold builds use
`npm run verify:delivery -- --cold`. Every warm sample recompiles the app.
Compare timings only with the same hardware, cache mode and toolchain.

The script renders Button alone and with Dialog under selected features,
all features and source copies. The copied totals count each file once.
Subtract the Button total to include the extra module declarations in
the Dialog cost. The CSS comparison disables app scanning and uses
explicit library files as a reference for the scoped cases.
The code check compares unused features with two rendered controls and
fails if a delta is closer to the smaller rendered cost than to repeat
noise. This detects component-sized regressions. Keep the printed deltas
for smaller changes. See [RFC 0088](rfcs/0088-selective-delivery.md).

Run `cargo test -p dioxus-shadcn-cli --test setup` and
`npm run verify:scoped-css` with Chromium after changing feature gates,
module layout or CLI sources. The browser test compiles real SSR apps
with an in-tree path dependency, switches between broad and scoped
scans and compares computed styles. It also adds and removes Dialog in
a Button app, verifies that a theme write repairs the stale CSS, removes
the density input to check for an accidentally broad scan and simulates
a local patch upgrade.

The setup tests snapshot the complete app directory around `dxui doctor`.
They check copy, crate and mixed installations, stale CSS, a missing lock,
ambiguous workspace selection and a script dependency excluded on WASM.

## Visual review

Run `npm run verify:visual` with Chromium and the Dioxus CLI. Use
`npm run verify:visual -- --screenshots` to keep comparison PNG files in
`target/visual/` for local review. To try the same settings side by side
run `dx serve --web --package dioxus-ui-web-demo --bin visual`.
Toggle a delivery option, cancel a save, then confirm and reset another
edit. Check the summary, status, keyboard focus and narrow layout.
The check exercises the six raised components, including class overrides,
disabled and busy actions, pressed depth, the invalid ring, preset text
contrast and Switch thumb contrast. The [Switch checks](rfcs/0135-switch.md)
cover both plain and raised controls, keyboard focus in forced colors
and thumb alignment at double text. `npm run verify:scoped-css` compares
the default, raised and legacy stylesheet paths and checks that a Button
build omits the Dialog shadow.

The inspector logs all Button, Input and Switch sizes in each density.
It checks both writing directions and 200% CSS zoom and reuses the
control interaction hit grid for 234 Touch taps at 320 px. See the
[measurements](rfcs/0089-control-behavior-and-visual-design.md#density-decision).

## Motion

Run `npm run verify:motion` with the Dioxus CLI and both Playwright engines
(`npx playwright install chromium webkit`). Under strict CSP the settings
preview checks raised Button feedback, the busy label,
disabled controls and both Switch endpoints. It interrupts live transitions
with local and OS preferences and checks a sibling outside the scope.
Dialog checks cover start and end styles, reopening during exit, inert
content, nested Escape with and without focus, Tab during exit, zero
duration, missing discrete transitions and route disposal. Use
`npm run verify:fullstack-hydration` to check the same closed state on
the server and after hydration. The native preview exercises focus return,
scroll release, reopening and the local motion preference.
The `/effects` route checks all nine Hover3D zones, exit, cancellation,
motion preferences, shine and pointer, keyboard and touch activation of
the child. It checks that Aura keeps its blur without expanding the
scroll area, clipping the wrapper or blocking the button. It also
checks a controlled timer, Swap, Carousel, 13 running animations
and cancellation on navigation. The site's upload example reverses
at 70% while the status and progress value change immediately.
Both motion opt-outs interrupt the fill and navigation cancels it.
Pair it with `npm run verify:controls` for
the TextRotate interval and listener checks in both delivery modes.
Run `npm run verify:site -- --csp` for the [Fade recipe](rfcs/0090-motion-and-lifecycle.md#fade-decision).
It exercises the actual feedback and member examples, including interruption
by editing a draft, a new selection and a runtime preference change.

## Control interactions

Run `npm run verify:controls` with the Dioxus CLI and Playwright Chromium.
It builds the same Web fixture with Cargo features and with fresh `dxui add`
copies under strict CSP. TextRotate checks count active intervals, ticks and
listeners during repeated mount and unmount, simultaneous instances, prop
changes, hover, simulated visibility changes and motion preferences.
ColorPicker checks controlled typing, paste, resets, invalid drafts, both
clear policies, preset clicks, native input and change events, and commit
counts across Enter and blur. With composing keys, the short hex
draft and the trailing decimal point must survive. At double text
in a 206 px grid, check the row and input scroll widths of all
five field sizes in Comfortable and Touch.
Join checks the selected button after a press 1 px inside a shared edge,
the single border and the Tab focus order. It covers vertical groups and
both horizontal text directions.
Touch checks sample the center, four edge midpoints and four corners of a
44 px target inset by 1 px, then tap each point for both ColorPicker sizes,
all three NumberInput sizes, enabled radios on both axes, short Toggle
and Toggle Group labels, Toolbar actions and toggles, and adjacent
Carousel indicators. Toggle covers both variants. Toggle Group and
Toolbar include a width override. Returning to Comfortable
restores their original size and removes the extra hit area.
The last and first dots must select their own
slides. Disabled radios still have to own their nine points and arrows
must skip them.
Chromium intercepts the native color click
before it opens an OS dialog.

Run `node scripts/controls-verify.mjs --audit-site` for a JSON report of
Touch hit tests on the component site. This survey reports misses without
clicking the candidates. See the [Touch audit](archive/touch-audit-m228.md)
for the method, limits and per-component findings.

## Feature Gate

Run after changes to `crates/dioxus-shadcn/Cargo.toml`, crate exports, or feature
gating:

```bash
scripts/feature-check.sh
```

This verifies:

- every public `dioxus-shadcn` feature compiles independently.
- all components in `independent` compile together without
  `dioxus-shadcn-primitives` in their normal dependency graph.
- all components in `with_primitives` compile together. The registry
  test checks that each component appears in exactly one list.
- all `dioxus-shadcn` features compile together.

To check the Web graph and builds, run
`CARGO_BUILD_TARGET=wasm32-unknown-unknown scripts/feature-check.sh`.
See [RFC 0174](rfcs/0174-optional-primitives.md) for the measurements.

This command invokes Cargo many times and is intentionally separated from the
default local gate.

## Isolated site examples

Run `npm run verify:example-installs` after changing a site example,
component export or Cargo feature. Fetch the workspace dependencies first.
Each module is copied into a separate temporary Rust 2024 library outside
the workspace with Dioxus 0.7 and a path dependency on the styled crate.
The check seeds each project with the workspace lockfile and runs
`cargo check --offline` on the host. Examples with a page script also
build for `wasm32-unknown-unknown`. No site-wide features are enabled.
By default a shared temporary target cache is removed on exit. An explicit
`CARGO_TARGET_DIR` keeps the build cache across runs.

The parser compares all declarations to the example files and catalog,
even in a focused run such as `npm run verify:example-installs -- dialog_form`.
An undeclared file, unknown feature, repeated or unsorted extra, or a page
without a demo fails before compilation. The site verifier also compares
the rendered module names and feature lists with these declarations.

Run `npm run verify:example-installs -- --clipboard` to test the three
Dialog and two DataTable examples from the built site. The command opens
both languages in Chromium under strict CSP, checks the bare install,
copies each dependency section and Rust source, and compares the clipboard
contents with the displayed text. It replaces the version requirement with
the local crate path before compiling the five projects. To try another
example, append its module name after `--clipboard`.

The two languages must have identical manifests, features and source.
For demos marked `(zh)` only the Chinese Web entry adds `zh: true`.
Both calls compile in isolation. The Web check runs the last recipe
copied, so it exercises the Chinese controls in Dialog and DataTable.

Use `npm run verify:example-installs -- --copy` for the source path.
It builds the local CLI and runs `dxui init` and `dxui add` in a separate
directory per example without any shadcn crate dependency. An unfiltered
run also checks each component and block on its own under Rust 2021.
The aggregate fixture checks an edition 2024 binary and an edition
2021 library. It checks the library on the host and on Wasm with and
without `--features dioxus/web`. The renderer feature expands `web!`
bodies such as the Avatar mount handler. These checks use the workspace
toolchain. Add `--clipboard` to the copy command for the bilingual
Dialog and DataTable clipboard check, including the exact CLI arguments.

For a focused source check, pass component or block slugs and demo
module names together. Each builds in a separate package on the host
and on Wasm with `dioxus/web` enabled. The check then runs `dxui doctor`
on each package. This uses the local registry to generate the manifest.
The 0.12 Data Table clipboard recipe omits the script dependencies
that CLI 0.11.0 needed.

```bash
npm run verify:example-installs -- --copy data-table dashboard files data_table_users data_table_states
npm run verify:example-installs -- --copy avatar landing
```

Run `npm run verify:example-installs -- --run` and
`npm run verify:example-installs -- --run --copy` to exercise the Dialog
form and DataTable users in four fresh Web apps. Each uses the copied
manifest, Web feature, demo and entry point. The check invokes the local
CLI from the app root and compiles its Tailwind input with the workspace
Tailwind v4 compiler. A minimal local HTML shell avoids external fonts.
Chromium checks applied styles, rename and focus return, sorting, filtering
and row selection under strict CSP. These checks use local packages and
cached dependencies. They do not verify a published tarball.

Use the playground check after editing the Button configurator, feedback
form or rename dialog. Run the two commands sequentially on the same ports.

```bash
npm run verify:example-installs -- --run --playground
npm run verify:example-installs -- --run --playground --copy
```

After checking the unedited bilingual examples, Chromium configures the
Chinese previews at 320 and 375 px with Tab and touch. Each copy must
report denied access, preserve the clipboard and succeed on retry.
The four runs per preview must produce identical code and control classes.
Button uses its own RSX with the Button-only dependencies from Variants.
The two forms use the original source plus the Web entry with the current
values and Touch density. Each command launches three isolated apps under
strict CSP and compares the preview with both viewport widths. It checks
the busy Button, corrects a validation error and saves a pending rename.

Use `--customize` on the standard Dialog and DataTable examples to
exercise a consumer edit after the clipboard comparison.

```bash
npm run verify:example-installs -- --run --customize
npm run verify:example-installs -- --run --customize --copy
```

The script adds `rounded-[13px] px-[19px]` to the app's Input and runs
`dxui theme add nord dracula`. The computed radius and padding must
survive both themes while the background changes. The test verifies
normal transitions and both opt-outs on the field, Dialog, checkboxes
and rows. The app then completes its original interactions with motion
off. Run one command at a time because the servers share ports.

## Example Smoke Gate

Run after changes to Web or Desktop examples, component demo output, or expanded
parity coverage:

```bash
scripts/example-smoke.sh
```

This verifies that both command-line demo crates expose representative states
for low-risk composition, form-specific, message, scroller, direction,
collapsible, and chart components. It is not a screenshot or visual parity gate.

## Web Preview Gate

Run after changes to the rendered Web preview shell:

```bash
node scripts/web-preview-verify.mjs
```

This verifies the Dioxus Web preview binary, Tailwind CSS v4 source input, stable
`data-preview-*` screenshot targets, and representative shared inventory output.
It is the structural prerequisite for browser screenshots.

For the Playwright screenshot procedure, see
`docs/components/web-preview-screenshot-verification.md`.

## Mobile Web Profile Gate

Run after changes to the rendered Web preview shell, Mobile verification docs,
or mobile-profile source markers:

```bash
node scripts/mobile-web-profile-verify.mjs
```

This verifies that the Web preview exposes the shared `mobile-profile` panel,
keeps the documented `390x844` mobile viewport target, and preserves
source-level markers for touch targets, hover alternatives, safe-area ownership,
reduced-motion policy, and visible status text.

This is not a native Mobile gate. It does not verify software keyboard behavior,
safe-area inset measurement, mobile assistive technology, or native WebView
gesture arbitration.

## Release Gate

Run before publishing:

```bash
npm install
npm run verify:release
```

The release aggregate expands to the required local release gates:

```bash
cargo check --workspace --all-features
cargo test --workspace --all-features
cargo test -p dioxus-shadcn-cli --test registry
cargo run -p dioxus-shadcn-cli -- list
npm run verify:cargo-workspace
npm run verify:cargo-publish-metadata
npm run verify:package-contents
npm run verify:publish-order
npm run verify:cargo-lock
npm run verify:pre-commit
npm run verify:scripts
npm run verify:gitignore
npm run verify:preview-state-metadata
npm run verify:mobile-browser-metadata
npm run verify:rendered-component-coverage
npm run verify:examples-metadata
npm run verify:css-inputs
npm run verify:registry
npm run verify:tailwind-static
npm run verify:tailwind-conflicts
npm run verify:class-merge-table
npm run verify:class-merge
npm run verify:preview-css
npm run verify:site-css
npm run verify:site-catalog
npm run verify:theme-presets
npm run verify
npm run verify:changelog
scripts/feature-check.sh
scripts/generated-fixture-smoke.sh
npm run verify:fullstack-hydration
npm run verify:csp
npm run verify:release-docs
npm run verify:package-scripts
npm run verify:package-lock
npm run verify:ci-docs
npm run verify:ci-plan
npm run verify:ci-workflow-template
npm run verify:browser-artifact-policy
npm run verify:repo-hygiene
npm run verify:semver
```

Use the smaller deterministic local alias before routine handoff when full
release checks are not needed:

```bash
npm run verify
```

The local alias does not require Playwright browser binaries and does not
replace feature, source-copy fixture, registry, or release documentation gates.
Future browser-rendered smoke commands should document
`npx playwright install chromium` separately.

`npm run verify` runs `npm run verify:smoke` and `npm run verify:docs`.

`npm run verify:release` runs Rust workspace checks, CLI registry/list smoke,
Cargo workspace metadata checks, Cargo lock metadata checks, pre-commit
metadata checks, script metadata checks, gitignore metadata checks, examples
metadata checks, CSS input metadata checks, `npm run verify`, component feature
checks, generated fixture smoke, release documentation consistency checks,
package script wiring checks, and CI browser documentation checks. It also
checks CI Plan documentation and repository hygiene.

`npm run verify:smoke` runs rendered preview structural checks and example smoke
output.

`npm run verify:preview` runs Web preview, Mobile Web profile, and Desktop
preview structural checks.

`npm run verify:web-preview` checks rendered Web preview screenshot
prerequisites without launching a browser.

`npm run verify:web-screenshot-smoke` starts the Web preview and checks
representative desktop and mobile screenshot targets in a real browser. It is
opt-in, requires Playwright Chromium or `DIOXUS_UI_BROWSER_EXECUTABLE`, and is
not part of default or release gates. It writes screenshots only when
`DIOXUS_UI_WEB_SCREENSHOT=1` is set, validates PNG metadata after capture, and
does not compare pixels, certify visual parity, update generated docs, change
component APIs, or edit templates.

`npm run verify:mobile-web-profile` checks source-level Mobile Web profile
coverage and fallback markers. It is not a native Mobile device or emulator
gate.

`npm run verify:desktop-preview` checks Desktop preview structural coverage
without launching a native WebView screenshot run.

`npm run verify:examples` runs the example smoke script for Web and Desktop demo
entry points.

`npm run verify:examples-metadata` checks that example Cargo manifests,
workspace membership, `examples/README.md`, preview verification scripts, and
example package aliases stay aligned. It is read-only and does not run examples,
compile generated fixtures, launch previews, install browser dependencies, or
rewrite documentation.

`npm run verify:css-inputs` checks that CLI default CSS and rendered preview CSS
inputs keep Tailwind CSS v4 syntax, the RFC 0051 semantic color token blocks,
required preview `@source` roots, everything the CLI stylesheet holds after its
import (the light and dark token blocks) copied verbatim into each preview
input, no redefined Tailwind palette variables, and no Tailwind CSS v3
directives. It is read-only and
does not compile Tailwind, inspect generated CSS output, launch previews, or
assert visual parity.

`npm run verify:docs` runs all docs metadata and Markdown drift checks. Use the
individual commands below when isolating a specific failure.

`npm run verify:docs-catalog` checks the docs-site catalog contract in memory
from registry entries, templates, component docs, crate features, and crate
modules. It also verifies every public component has static catalog grouping
metadata. It derives the install requirement from `workspace.package.version`,
compares every component's bare command and feature line and checks the
install versions in the README files and guides. Cargo dependencies use
the major and minor version. The CLI install command uses the full version
and `--locked`. The catalog check writes no artifacts.

`npm run verify:example-installs` checks that Cargo accepts the CLI version
using `--offline --list` in a temporary install root. With `--clipboard` or
`--run`, it also checks the command in both languages on the installation page.

`npm run verify:docs-catalog-page` checks that
`docs/components/catalog.md` matches the Markdown rendered from the shared
catalog builder, including grouped sections and the full flat index.

`npm run verify:docs-status` checks that `docs/components/component-status.md` matches
the local implementation status derived from registry entries, templates, docs,
crate features, crate modules, source preview metadata, and source-copy targets.
It verifies wiring coverage, not live upstream shadcn/ui parity or runtime
visual parity.

`npm run verify:docs-structure` checks that every public component docs page
keeps the required title, Source Copy, Crate Feature, API Surface, and
Accessibility Notes structure. It is read-only and does not score prose quality,
validate rendered HTML, or assert runtime visual parity.

`npm run verify:docs-routes` checks that `docs/components/routes.md` matches the
route manifest rendered from the shared catalog builder.

`npm run verify:docs-source-preview` checks that
`docs/components/source-preview.md` matches the source preview manifest rendered
from the shared catalog builder.

`npm run verify:rfcs` checks that RFC filenames, first headings, numbering, and
README index links remain aligned. It is read-only and does not review RFC
prose, decide acceptance status, validate implementation status, render docs,
or rewrite index files.

`npm run verify:changelog` checks project-owned changelog structure,
Unreleased section, Keep a Changelog and Conventional Commits references, and
stale template-link bans. It is read-only and does not generate release notes,
run git-cliff, derive changes from Git history, create tags, publish releases,
or rewrite commit history.

`npm run verify:readme` checks that README verification shortcuts mention the
primary local, docs, smoke, and release aliases, focused metadata aliases, and
the direct `verify:docs` command segments from package metadata. It is
read-only and does not execute commands, crawl external links, render the docs
site, or rewrite README prose.

`npm run verify:docs-index` checks that README and docs/README keep required
quality, release, CI, site, RFC, and TODO entry points discoverable. It also
checks that this document lists every verification alias and that the release
gate block matches direct `verify:release` command segments in order. It is
read-only and does not crawl external links, expand nested aliases, execute
release commands, or generate navigation artifacts.

`npm run verify:docs-links` checks that tracked Markdown files do not reference
missing local relative file targets. It is read-only and does not validate
external URLs, heading fragments, or generated docs runtime routes.

`npm run verify:docs-anchors` checks that local Markdown fragments point to
target document headings or explicit anchors. It is read-only and does not
validate external URL anchors, rendered HTML anchors, or generated docs runtime
routes.

`npm run verify:claude-plugin` checks `.claude-plugin/marketplace.json`,
`plugins/dioxus-ui/.claude-plugin/plugin.json`, `SKILL.md` frontmatter and
reference links, version synchronization with `Cargo.toml`, zero drift on the
generated `skills/dioxus-ui/references/{catalog,blocks,themes}.md` files (kept
in sync by `npm run claude-plugin:sync`), and that documented `dxui add`,
`dxui theme add`, and Cargo `features = [...]` examples reference real items in
the current release. It is read-only and does not execute Claude Code.

`npm run verify:release-docs` checks that release documentation still mentions
the local aggregate alias, the exact ordered expanded release gate block for
every direct `verify:release` command segment, source-copy fixture smoke,
feature checks, and opt-in browser smoke boundary. It is read-only and does not
generate release artifacts.

`npm run verify:registry` checks that registry entries have stable metadata,
existing sources, valid source-copy targets, known dependency references, and
well-formed asset mappings. It is read-only and does not execute CLI commands,
compile Rust crates, or replace CLI registry tests.

`npm run verify:tailwind-static` checks shipped Rust source and source-copy
templates for dynamic Tailwind utility token interpolation, for bare data
variants such as `data-disabled:`, which match any attribute value, and, since
M178, for Tailwind palette color utilities such as `bg-blue-600` outside test
modules; components use the RFC 0051 semantic tokens, and only the
`bg-black/50` modal overlay keeps a palette color. It is
read-only and does not compile Tailwind CSS, validate user-provided classes, or
assert visual parity.

`npm run verify:tailwind-conflicts` compiles each utility of the shipped class
functions with the Tailwind Node API, under the token stylesheet `dxui init`
writes so token colors such as `bg-primary` compile, and fails when a function
joins a base class with a state class, helper, or method class that sets the
same property under the same variant (see
[RFC 0044](rfcs/0044-tailwind-utility-conflicts.md)). It first checks its own
ground truth: `bg-primary` must conflict with `bg-accent`, and two names
Tailwind does not know must not conflict. A constant used as another
element's whole `class` is not paired with the base class. It does not
validate user-provided classes or conflicts between two state classes.

Run `npm run verify:class-merge-table` with the Chromium revision pinned
by Playwright. Clear `DIOXUS_UI_BROWSER_EXECUTABLE` when it points to
another version. The generator reads the browser's supported properties.
The check compares every pair of slot sets before and after compaction.
It fails when the class merge table in
`dioxus-shadcn-core` or the template copy differs from what
`node scripts/class-merge-table.mjs` generates from Tailwind, or when
Tailwind would generate a utility for a name in the copied helpers. `npm run
verify:class-merge` runs the RFC 0076 ground-truth gate on the shipped
`merge_classes`: it fails on a removal of a component utility the user class
does not replace, on a kept component utility that still wins over a user
utility the merge could classify, on a named Tailwind utility the merge
cannot classify, when Chrome disagrees with its cascade model, or when a
reverse merge passes (see
[RFC 0076](rfcs/0076-user-class-overrides.md#the-ground-truth-gate)).

`npm run verify:preview-css` compiles the preview stylesheet input and fails
when `examples/preview-states/assets/preview.generated.css`, which every
preview target links, differs from the result (see
[RFC 0049](rfcs/0049-compiled-preview-stylesheet.md)). Run
`npm run css:preview` to regenerate it after a class change.

`npm run verify:site-css` does the same for the component site
(see [RFC 0052](rfcs/0052-component-site.md)): it fails when
`site/assets/site.generated.css` differs from a fresh compile of
`site/assets/site.css`. Run `npm run css:site` to regenerate it.
`npm run verify:site-catalog` fails when `site/src/catalog.rs`, the site's
sidebar and page data, differs from what the docs catalog builder produces;
run `npm run site:catalog` to regenerate it. Both are read-only and do not
build or serve the site.

`npm run verify:theme-presets` checks the theme presets in
`crates/dioxus-shadcn-cli/themes/` and the default theme
([RFC 0057](rfcs/0057-theme-presets.md)): each preset sets exactly the default
theme's tokens under its `/* dxui theme: <name> */` marker and
`[data-theme="<name>"]` rule and keeps daisyUI's MIT notice, and every text
pair components render meets 4.5:1, computed from the OKLCH values. Run
`npm run theme:presets <daisyui themes dir>` to regenerate the presets.

`npm run verify:package-scripts` checks that `package.json` still exposes the
required verification aliases, that aggregate aliases reference the expected
focused commands, and that local `scripts/` targets exist. It is read-only and
does not execute release commands.

`npm run verify:package-lock` checks that committed `package-lock.json` root
metadata matches `package.json`, including package name, version, lockfile
version, and root devDependencies. It is read-only and does not run npm install,
contact the registry, or rewrite lockfiles.

`npm run verify:cargo-workspace` checks that committed Rust workspace package
metadata stays consistent across root and `crates/` manifests. It verifies
workspace inheritance and `cargo metadata` output without publishing crates,
packaging crates, contacting crates.io, or checking dependency freshness.

`npm run verify:cargo-publish-metadata` checks published crate
descriptions, shared README/keywords/categories metadata, example `publish =
false` boundaries, and release wiring. It is read-only and does not run
`cargo publish`, run `cargo package`, contact crates.io, replace repository URLs, or create package archives.

It also requires internal workspace dependencies to declare the workspace
version alongside their local paths, since published crates resolve them
from crates.io by that version.

[Public API Surface Inventory](public-api-surface-inventory.md) records the
component, primitive, core, feature, registry, and source-copy surfaces
accepted for first publish.

`npm run verify:package-contents` runs `cargo package --list` for each
publishable crate and checks that every package ships its manifest, README,
`LICENSE`, and entry point, and that the CLI package contains every registry entry and template the CLI embeds. It
lists package contents only; it does not build or compress package archives,
run `cargo publish`, or contact crates.io.

`npm run verify:publish-order` checks the planned crate publish order. It is
read-only and does not create package archives, run `cargo package`, run
`cargo publish`, contact crates.io, check registry ownership, inspect
credentials, change dependency versions, or authorize a release.

`npm run verify:cargo-lock` checks that committed `Cargo.lock` workspace package
entries match `cargo metadata --locked --no-deps` workspace members. It is
read-only and does not run `cargo update`, rewrite the lockfile, contact
crates.io, or check dependency freshness.

`npm run verify:pre-commit` checks that committed `.pre-commit-config.yaml`
local hook metadata and supporting config files remain wired. It is read-only
and does not install pre-commit environments, execute hooks, contact remote hook
repositories, or check remote hook freshness.

`npm run verify:scripts` checks committed script shebangs, executable bits, and
package-referenced script targets. It is read-only and does not execute scripts,
lint shell syntax, install dependencies, or rewrite file modes.

`npm run verify:gitignore` checks that `.gitignore` keeps required generated
directory, browser state, and screenshot artifact patterns aligned with
repository hygiene policy. It is read-only and does not delete files, inspect
ignored artifact contents, validate global excludes, or replace repository
hygiene tracking checks.

`npm run verify:preview-state-metadata` checks that the shared preview state
inventory, Web/Desktop preview binaries, structural preview verifiers, Tailwind
CSS v4 preview inputs, and release wiring stay aligned. It is read-only and
does not launch browsers, run `dx serve`, compile Tailwind output, inspect
screenshots, or assert visual parity.

`npm run verify:mobile-browser-metadata` checks that the opt-in mobile browser
smoke script, package alias, localhost target, `390x844` viewport, selector
contract, screenshot artifact pattern, browser environment variables, and CI
browser guidance stay aligned. It is read-only and does not launch Playwright,
start `dx serve`, install browsers, write screenshots, or validate rendered
output.

`npm run verify:rendered-component-coverage` checks stable rendered preview
target metadata for public components against the docs catalog and confirms
those `data-component-preview` ids are present in the shared preview state
source. It is read-only and does not start a server, launch a browser, write
screenshots, update generated docs, change component APIs, edit templates, or
claim visual parity.

`npm run verify:rendered-component-dom` starts the Web preview and checks every
rendered coverage target in a real browser DOM. It is opt-in, requires
Playwright Chromium or `DIOXUS_UI_BROWSER_EXECUTABLE`, and is not part of
default or release gates. It does not write screenshots or traces, assert
runtime interactions, update generated docs, change component APIs, edit
templates, or claim visual parity.

`npm run verify:runtime-interactions` starts the Web preview and exercises the
focused `data-interaction-*` fixture targets in a real browser. It is opt-in,
requires Playwright Chromium or `DIOXUS_UI_BROWSER_EXECUTABLE`, and is not part
of default or release gates. It checks representative click, keyboard, focus,
ARIA, visible text, and `data-state` transitions for disclosure, overlay,
selection, keyboard-visible state, and scroll-status behavior, plus real
Dialog, Alert Dialog, Popover, and Tooltip components. It checks Escape and
outside dismissal, initial focus, Tab wrap, focus restore and anchored
placement with flip. Toast and Sonner checks cover focus before the first
frame, focus moving between actions, hover, timeout after focus leaves,
dismiss reasons and viewport live regions. The Toast fixture checks
that an empty viewport lets clicks through and the Touch close button
accepts nine hit points without overlapping the title.
Select and Combobox checks cover
anchored listbox placement, arrow and typeahead navigation, and selection
with focus kept on the trigger or input. Before placement, send Arrow Down
and Escape to single and multiple Select. Verify the destination and
that both the highlight and active descendant clear on close.
The checks also cover a Date Picker
with Calendar: focus entry, day keyboard movement across months, Tab wrap,
and focus return; and real Dropdown and Context Menu components: focus entry,
wrapping navigation, typeahead, activation with focus return, and point
placement; and a real Menubar: roving trigger focus, Left and Right and hover
menu switching, and focus return to the open menu's trigger; and a real
Navigation Menu covering click toggling, top-level and content arrows,
composition, nested keyboard entry, hover over a nested link, opening
and closing delays, Escape, outside presses and focus-out dismissal. Real
Tabs, Radio Group, and Toggle Group components: one Tab stop, arrow movement
past disabled items, selection following focus in Tabs and Radio Group, and
Tabs trigger and panel id links. Accordion checks cover toggle reporting,
Up and Down movement with every enabled trigger in the Tab order,
input method composition and trigger and region ID links. The tests
also cover Tooltip hover delay, content hover, keyboard focus opening,
press closing and `aria-describedby`, plus Hover Card open and close
delays, custom link placement, card hover and focus, Escape from
a nested link, a single close request on Tab or scripted focus
transfer and presses that keep it open; and Command
click focus, caret placement, highlight movement, query resets, and
choosing from the input; and Left and
Right swapped under `dir="rtl"` in Tabs, Radio Group, Toggle Group, Menubar,
and Navigation Menu; and vertical, manually activated Tabs; and Combobox and
Command result status regions; and labelled Switch and Checkbox toggling by
click, Space, and label; and Button, Toggle, Input, and Textarea events and
passed attributes; and Slider keys, clamping, pointer press and drag, and
disabled guards; and Collapsible toggling and Native Select choices; and
Input OTP typing, filtering, and Backspace after a rejected character; and
Tags Input comma paste, duplicate suppression, composing Backspace
and Enter, provisional commas and both orders of the last input and
composition end ([RFC 0132](rfcs/0132-tags-input.md)), plus
Pagination keyboard focus in normal and forced colors, page changes
and disabled anchors ([RFC 0133](rfcs/0133-pagination.md)), Carousel slide changes and
arrow keys, Resizable keyboard focus in forced colors and drags along
both axes ([RFC 0164](rfcs/0164-resizable-handles-and-labels.md)), Diff grip bounds,
divider placement, forced colors and dragging ([RFC 0165](rfcs/0165-diff-divider-and-captions.md)),
Code Tabs wrapping, forced colors focus and independent panel scrolling
([RFC 0166](rfcs/0166-code-tabs-visibility.md)), Sidebar toggles and
items; and Radio Group, Progress, Select, and Combobox names; and dialog names
and page-wide id references; and tab list, toggle group, menu bar, navigation,
and calendar grid names; and the Checkbox mixed state and drawn marks; and
Select and Combobox list widths; and the Slider thumb
position, vertical sliders, disabled opacity and RangeSlider keyboard
focus in forced colors, all with compiled Tailwind and no conflicting
utilities in any rendered class list; and text contrast of at least WCAG AA
in the light and opt-in dark themes, measured on the RFC 0051 token colors,
with the Checkbox tick switching to its dark stroke under `.dark`; and a 375px
layout with no sideways scroll and no element outside its fixture card; and
action part callbacks and `FieldLabel` `for`; and no axe-core violation of the
WCAG 2.1 A and AA and best-practice rules at the first render, an open Dialog,
each open overlay, menu, and popup, and after the interactions in both themes,
with `landmark-unique` disabled because the preview repeats landmark components
([RFC 0054](rfcs/0054-automated-accessibility-audit.md),
[RFC 0055](rfcs/0055-open-state-accessibility-audit.md)). It does not
write screenshots or traces, update generated docs, change component APIs, edit
templates, certify full accessibility, verify native Desktop or Mobile
behavior, or claim visual parity.

`npm run verify:csp` runs the same checks on a `dx build` of the preview,
served by a static server under `script-src 'self' 'wasm-unsafe-eval'`
(RFC 0080) with the page's own inline scripts allowed by hash, and fails on
anything the browser refuses or any page error, naming the refused source.
It does not use `dx serve`, which in the release gate held the page request
until the run gave up. It runs in the release gate and
CI. The preview takes its title and `lang` from
`examples/web-demo/Dioxus.toml` and `index.html`, so what it reports is the
components'.

Use `npm run verify:csp -- --fat-binary` to check the WebAssembly build used
for Rust hot patching. This build retains type checks that can import extra
JavaScript symbols, so a successful compile alone cannot verify that the
browser can load the preview.

`npm run verify:fullstack-hydration` serves `examples/fullstack-hydration`
with `dx serve` and runs in the release gate. It checks localized Tabs,
CodeTabs and Accordion trigger and panel IDs in the original HTML, after
hydration and after reordering. It checks an Avatar image that fails
before hydration, then loads and fails again on source changes.
It also fails when three requests
write different element ids, or when, after hydration, ArrowRight does not
move focus between tabs or the Select list does not open under its trigger
([RFC 0075](rfcs/0075-render-scoped-element-ids.md)). It needs the
`wasm32-unknown-unknown` target. CI and Pages pin `dx` 0.7.12 with the
Dioxus 0.7.10 libraries. CLI patches ship separately from library releases.

`npm run verify:dioxus-next` is opt-in and outside release gates. It copies
the tree into a scratch worktree, pins `dioxus` and `dioxus-ssr` to the newest
Dioxus 0.8 version on crates.io, and runs the workspace tests, Clippy, the
generated fixture smoke, `verify:fullstack-hydration`, and
`verify:runtime-interactions` there, with a `dx` of the same version
(`DIOXUS_NEXT_DX` names one apart from the `dx` on `PATH`). It stops at the
first failing step and leaves the main tree unchanged.

`npm run verify:site` serves the static `dx build` output under the
strict script policy from the first navigation (see
[RFC 0052](rfcs/0052-component-site.md)) and visits the home, installation,
and theming pages and every catalog component page. It fails on a console
error, a route that renders the not found page or the wrong component, text
below the WCAG AA contrast minimum in the light or dark theme, an axe-core
violation of the WCAG 2.1 A and AA and best-practice rules in either theme
([RFC 0054](rfcs/0054-automated-accessibility-audit.md)), or a sideways
scroll at 320 or 375 px. Each component page must render exactly the examples
`site/src/examples/mod.rs` lists for it, each with a drawn preview and a Code
tab whose source defines the rendered demo component. Every catalog component must have at
least one example, and no example may name a component outside the catalog. It also checks that unknown
routes render the not found page,
that the header toggle switches the theme, and that the catalog menu opens and
navigates below `md`. It needs Playwright Chromium and is not part of the
release gate.

The site runs axe on block previews with all landmark rules enabled.
It checks the Field hints before and after editing, and verifies that all
Dashboard metrics fit at 320, 375, 768 and 1280 px. Run
`npm run verify:example-installs -- --copy --run dashboard landing` to
install each block in a separate Web app, check for one native `main` and
audit both themes under strict CSP.

Use `npm run verify:site -- --navigation` for the first Tab stop, the
skip link, the current page in both catalogs, and mobile theme, language
and Copy actions. On the home page it toggles a preference, cancels,
confirms and resets by keyboard and touch in both languages. It checks
the five dependencies and imports for each install mode and verifies
that Browse and the header reach the catalog. In the theme guide it
compares all local palettes with the reference swatches, switches density
and finish, then checks that the header selection and form draft survive.
It compares the clipboard with the displayed command and Rust code in
both install modes. The full Pages artifact check also measures text
contrast and runs axe-core on the form under every local preset.
It visits all 117 routes through client navigation at
320 and 375 px in both languages and checks for page overflow and Copy
buttons overlapping code. The code itself can scroll horizontally.
Check the DxCraft destination in the mobile sheet and header. Use
the 56 em container breakpoint from PR 43 for the external link and
72 em for the visible theme label. Keep the arrow with its label.
At 768, 896, 1024 and 1152 px check that the theme selector and
language control fit in both languages.
Include `--webkit-search` for the WebKit header check.

On Fab, open Create and tab through the three actions. Escape
must preserve the previous result. Choose an action with Enter
or Space and check the result and trigger focus. Reopen the
dial and switch languages. At 320 px with double text, check
both directions and tap the labels and icons. Run
`npm run verify:example-installs -- --run fab_speed_dial` and
repeat with `--copy`. For the shared component, also test an
editor taking focus and a controlled dial staying open with
`npm run verify:runtime-interactions -- --csp`.

On Filter, clear the selection with Enter and press Space to
select the first topic. Use the arrows to reach SSR, switch
languages and check the result. At 320 px with double text, check
both directions and all five targets. In forced colors, keep
the selection underline when focus moves to Clear. Run
`npm run verify:example-installs -- --run filter_pills` and repeat
with `--copy`. The runtime check also covers a controlled refusal,
a focus transfer and reordered options.

On Link, tab through all nine variants at 320 px with double
text. Check the underline on Badge styles and the arrow on
Status indicators. Switch languages and inspect the eight guide
URLs, the new tab notice and the keyboard outlines. Run
`npm run verify:example-installs -- --run link_variants` and
repeat with `--copy`.

On Code Tabs, select Touch at 320 px and double the text size.
Typst should be visible before any key press. Try Home, End and
both arrows. Select LaTeX and switch languages. Check that LaTeX
remains active and that you can reach the end of every line even
with right-to-left navigation. Run
`npm run verify:example-installs -- --run code_tabs_compare` and
repeat with `--copy`.

On Diff, try Home and End at 320 px with double text. Press the grip
center and check that the value stays put until the pointer moves.
Drag to the middle and check for 50%. Both labels and the percentage
must remain below the frame. Press Left after
End, change languages and check for 99% and a translated slider
name. Run `npm run verify:example-installs -- --run diff_compare`
and repeat with `--copy`.

On Resizable, select Touch and double the text size at 320 px.
Press Home and End and check each label against its own panel.
Press Left, switch languages and check that the split stays at 70%.
Verify the separator name and forced colors outline. Run
`npm run verify:example-installs -- --run resizable_panels` and
repeat with `--copy`.

On Slider, select Touch and double the text size at 320 px.
Check both orientations, the disabled value and the price limits.
Drag the lower thumb away from the upper one and switch languages.
The values must persist and both endpoints must fit in either
direction. Run
`npm run verify:example-installs -- --run slider_basic slider_range`
and repeat with `--copy`.

On Sonner, select Touch and double the text size at 320 px.
Start a deploy and Tab from Mark succeeded to Simulate failure.
After failure, Tab from Start deploy to Retry. Retry, mark the
deploy successful and Tab to Dismiss. Check focus after Space
and let a second success expire with focus elsewhere. Repeat
manual dismissal for all four variants. Check forced colors,
the empty viewport and both buttons with `npm run verify:scoped-css`.
Run `npm run verify:example-installs -- --run sonner_async sonner_variants`
and repeat with `--copy`.

On Toast, select Touch and double the text size at 320 px.
Tab from Archive message to Undo and Close. Check the focus
ring and the 2 px outline in forced colors, then press Space
and check the dismissal reason and restored focus. Repeat for
all four severity levels. `npm run verify:scoped-css` also checks
ToastAction and ToastClose without the example styles, including
the popover foreground fallback, a custom focus token and both
motion opt-outs.
Choose Top center and switch languages with a warning open.
Check the message stays centered and the same timer keeps running.
Close it and check focus returns to Warning. Let an archive notice
expire while a different trigger has focus. Run
`npm run verify:example-installs -- --run toast_undo toast_variants`
and repeat with `--copy`.

On File Input, pick a short name and then a long name with
two identically named files. Check both directions, clear the
picker, then switch languages with a new selection. Run
`npm run verify:example-installs -- --run file_input_upload`
and repeat with `--copy`.

For the dropzone, send mixed batches through both the picker
and drop area. Include a 10,000,000 byte PDF, a PNG one byte
over, a double extension and an empty JSON file. Check the
accepted order, the reason for each rejection and a disabled
drop. Verify the visible label's 2 px outline and gap while
its transparent input is focused. The outline disappears on
disable. Re-enable the picker, choose a valid file and check that
old errors clear. Change languages with an error and the area
disabled. Run `npm run verify:example-installs -- --run file_input_dropzone`
and repeat with `--copy`.

On Badge, compare both languages in the variants and status
previews. Keep the four size codes and check label bounds in both
directions at normal and double text. Run
`npm run verify:example-installs -- --run badge_variants badge_status`
and repeat with `--copy`. Both examples need only Badge.

For the composition example, select Touch. Check the count with
Enter and Space. Remove a middle tag, the last tag and the only
tag. Probe the next focus target before scrolling. Restore with
Space. Switch languages while one tag and the count are missing,
then restore both. Run
`npm run verify:example-installs -- --run badge_composition` and
repeat with `--copy`. This example also uses Button.

On Marker, check both sentences, the decorative icons and both
separator rules. Measure text in both directions at 320 and 1280 px
with normal and double text. Run
`npm run verify:example-installs -- --run marker_variants` and repeat
with `--copy` for a 206 px column in a standalone app.

On Indicator, check all three corners against their anchors and the
preview bounds in both directions. In Touch, probe the button under
the count as well as the central 44 px. Clear and restore the count
with Enter and Space. Switch languages while the badge is hidden.
Run `npm run verify:example-installs -- --run indicator_counts` and
repeat with `--copy` to exercise both standalone installs.

On Attachment, measure text inside each row and card at normal and
double text. In Touch, check each action at both sizes. In WebKit at
320 × 375, check that the header leaves Restore visible. Press Enter
to remove a middle file, the last file, the first file and the only
file. Check the newly focused button before scrolling. Tab to Restore
and back after the first removal. Verify the ring, forced-color outline
and all nine hit points. Restore with Space. Switch languages with one
file removed and restore it. Run `npm run verify:scoped-css` for the
standalone buttons, single-character Touch targets, custom focus color
and both ways to turn off transitions.
Run `npm run verify:example-installs -- --run attachment_states attachment_gallery`
and repeat with `--copy` to exercise the standalone examples.

On Dock at 320 px, Tab through all destinations. Check the inset
outline and nine hit points before each activation. Use Enter and
Space, then Shift+Tab. The short bar, current page and status must
agree after changing languages. Repeat with double text, reduced
motion and forced colors. Run `npm run verify:scoped-css` for the
fixed link and button above a simulated 34 px bottom inset.
Run `npm run verify:example-installs -- --run dock_phone` and repeat
with `--copy` to check both installs.

On Swap and Text Rotate at 320 px check all seven Touch targets.
In Chromium, Tab to Like in forced colors and check its outline.
Switch languages after pressing each toggle and pinning Mobile.
Verify the stable names, visible layers and each phrase by keyboard.
Check all layers at 200% text in both directions with reduced motion.
Run `npm run verify:example-installs -- --run swap_icons text_rotate_headline`
and repeat with `--copy`. Pin Mobile, hover over the phrase and verify
that Auto advances again.

At 320 px, test the three Item favorites in Touch. Change one by
keyboard, switch languages and undo it with Space. Check the names
and email addresses for clipping in both directions at double text.
On Kbd, keep Shift and Tab on one line with 0.12 em letter spacing.
Substitute PrintScreen for Enter and check the key and page widths.
Run `npm run verify:example-installs -- --run item_list kbd_shortcuts`
and repeat with `--copy` for the standalone examples.

On Navigation Menu and Progress, switch languages at 320 px with
double text. Open both menus, enter a category by keyboard, return
with Escape and verify the 15 enabled destinations against the site
routes. Increase the file count before switching languages. Compare
the ten RTL fill widths to their numeric ranges under reduced motion
and forced colors. Keep the file count and storage units in reading
order when the parent uses RTL. Check Touch at normal size. Run
`npm run verify:example-installs -- --run navigation_menu_basic navigation_menu_mega progress_upload progress_tones progress_steps`
and repeat with `--copy` for the five standalone recipes.

On Avatar and Mask check all five previews at 320 px with double
text in both languages and directions. Break the photo, check the
initials and restore it by keyboard. Match each presence label to
its name. Probe both sides of each painted half star. Run
`npm run verify:example-installs -- --run avatar_basic avatar_sizes avatar_group mask_shapes mask_shapes_gallery`
and repeat with `--copy` to verify the standalone recipes.

On Aura, keep the four tones behind both cards in each example.
At 320 px with double text check the two times and both pier states
in English and Chinese, in both directions. Run the same recipes via
`npm run verify:example-installs -- --run aura_spotlight aura_tones`
and repeat with `--copy`. Check the decorative layers, blur and
scroll bounds inside each installed app.

On Checkbox, RadioGroup and Switch pages the navigation check selects
Touch at 320 px. It probes nine points on every target in both languages,
including disabled controls, and checks that each target fits inside
the example without relying on the site's padding. It clicks the lower
edge of adjacent rows and verifies mixed state, selection, keyboard
focus and settings counts across language changes. For Switch, repeat
the hit checks at double text in both directions and check that labels
and descriptions fit. With `--webkit-search`, tap the upper edge
of the disabled Airplane mode switch in WebKit. Focus mode must
remain off. Run
`npm run verify:example-installs -- --run switch_basic switch_settings`
and repeat with `--copy`.

On Carousel, the same check probes all seven indicator targets and
clicks their centers. It follows both arrow axes, checks the visible
slide, buttons at the ends, looping status and translated names, then
returns to Compact. For standalone Touch installs, run
`npm run verify:example-installs -- --run carousel_basic carousel_vertical`
and repeat with `--copy`.

On Join, use 320 px and double root text size in Chromium and WebKit.
Check the field seams and four equal page targets in both directions.
Change density and language after entering a draft, moving to page two
and filtering the second list. Check the page boundary, keyboard order
and focus after Clear. Tab from the search field and check the
foreground ring, gap and stacking order. In Chromium, emulate
forced colors and check for a solid 2 px outline. For both standalone
examples check the RTL corners at desktop width and the full field
above its action at 320 px. On Button Group check the keyboard
ring above adjacent items and the forced colors outline. At 320 px
double the root text size and check both languages, three visible
alignment icons, accessible names, RTL seams and nine hit points
per icon. Undo, redo and start a new history branch. Run
`npm run verify:example-installs -- --run join_items join_vertical button_group_basic`
and repeat with `--copy` for the three standalone Touch examples.

On Button the navigation check activates all eight variants, compares
the Rust size and icon count across language changes and checks the
icon layout at 150% and 200% root font size with extra letter spacing
at 200%. It reads the downloaded file and changes language during a
save with reduced motion enabled.
Hover Primary, Secondary and Destructive in Abyss and Soft in Valentine.
Wait for color transitions to settle before checking the text. Check
the inner edge and the outline in Chromium forced colors. See
[RFC 0131](rfcs/0131-buttons.md) for the complete theme sweep.
Run `npm run verify:example-installs -- --run button_variants button_sizes button_icons`
and repeat with `--copy` to exercise the Chinese Touch entries and
their manifests under strict CSP.

On Input OTP, Tab out of the partially filled code and back in.
Check the group outline and the persistent active slot separately.
Fill all six slots and double the text at 320 px. Check the
digits and the outer 6 px on each side.
Run `npm run verify:example-installs -- --run input_otp_basic`
and repeat with `--copy`. Check the bare component, invalid and
disabled states with `npm run verify:scoped-css`.

On Tags Input, add short and unbroken values at 320 px, choose
Touch and double the root text size. Check label, description,
placeholder, remove names, singular and plural counts and retention
of the draft. Check nine points on each remove button in English
and again in Chinese with RTL layout. Delete to an empty list.
Run `npm run verify:example-installs -- --run tags_input_topics`
and repeat with `--copy` to check both Touch recipes under strict CSP.

On Pagination, press Enter on page 5 before the leading gap
appears. The same number must keep focus. At 320 px, check three
columns, nine points on each enabled Touch button, the pressed
page size and the last partial result page. Repeat with double
text and switch languages while on the second page of 25 results
per page. See [RFC 0133](rfcs/0133-pagination.md).
Run `npm run verify:example-installs -- --run pagination_basic pagination_summary`
and repeat with `--copy` for both standalone recipes.

On Separator, check the horizontal rule and two decorative vertical
lines in Chromium forced colors. At 320 px double the text, switch to
Chinese, increase letter spacing and check alignment in RTL. See
[RFC 0134](rfcs/0134-separator.md). Run
`npm run verify:example-installs -- --run separator_basic` and repeat
with `--copy` for the standalone bilingual recipe.

On Toggle, compare visible and accessible names, activate Bold and
Italic independently and clear all three sizes across language changes.
Run `npm run verify:example-installs -- --run toggle_basic toggle_sizes`
and repeat with `--copy` to check the Touch recipes.

On Toggle Group, check wrapping with larger fonts, focus without
selection, disabled items and clearing both groups. Switch languages
with multiple styles and again with no selection.
Run `npm run verify:example-installs -- --run toggle_group_single toggle_group_formatting`
and repeat with `--copy` to check the Touch entries and keyboard actions.

On Theme Controller, choose a preset in the header, move focus in the
picker and apply a scheme. Switch languages and reload the page. Check
that only one controller is mounted and that System remains selectable.
Run `npm run verify:example-installs -- --run theme_controller_picker`
and repeat with `--copy` to test storage without the site's context.

On Toolbar, undo a grid change and redo it using only the keyboard.
Change the snap position and scale, switch languages and undo twice.
Check the drawing, focus at both ends of the history, and that a new
change clears Redo. Check that larger text keeps the Touch area inside
each button. Run `npm run verify:example-installs -- --run toolbar_workbench`
and repeat with `--copy` for the two standalone entries.

On Command, click or tap the input, filter in both languages and switch
languages with a query and selection. Check the outer ring after
selection and the original shadow after Tab. Verify the input and
highlighted option in forced colors. See [RFC 0204](rfcs/0204-example-container-focus.md).
Open the install palette. Check
composition, Escape, focus return, a fresh query on reopen and a 320 px
square viewport with 200% text. Deny clipboard writes, compare the
manual fallback with the selected command and restore permission.
Check both empty lists and empty site search with axe.
Run `npm run verify:example-installs -- --run command_palette command_dialog`
and repeat with `--copy`. Both check the selected Touch recipe, real
input focus and the full example's `dxui add` command under strict CSP.

On Select and Native Select, change languages with three programming
languages, a fruit and a city selected. Clear every language and check
the empty trigger. In Menu, collapse a group after choosing Dialog.
Check its command across language changes. Use Shift+Tab with 200%
text to check that focus clears the sticky header. With forced colors
enabled, Tab from Setup to Themes to UI kit. The outline moves while
the short bar stays on Setup. Toggle the group with Space and Enter.
Check both arrow directions with reduced motion and with a
`data-dxui-motion="off"` ancestor.
Run `npm run verify:example-installs -- --run select_basic select_multiple native_select_basic menu_docs`
and repeat with `--copy`.

In Sidebar, collapse Mail and Inspector. Select the second icon,
then Tab to the third in both forced palettes. Check that the outline
moves while the bar stays on the second icon. At 320 px, open Mail
and press Escape. Verify visible focus on the trigger. Check the
Touch corners with `npm run verify:scoped-css` and both demos with
`npm run verify:example-installs -- --run sidebar_collapsible sidebar_right_rail`
and `--copy`.

For Combobox, switch languages after choosing a model and entering
`missing`. Reopen the search, check the empty hint and result counts,
choose Yew by keyboard and switch back. Check the open empty state
with axe. Run `npm run verify:example-installs -- --run combobox_search combobox_groups`
and repeat with `--copy`.

In Dropdown, pin a project, share it with the team and switch languages.
Remove and restore it. Check the disabled actions and the restored
settings. Verify that Ctrl+/ toggles the status bar only inside View
and that the minimap and panel placement survive a language switch.
Run `npm run verify:example-installs -- --run dropdown_actions dropdown_options`
and repeat with `--copy`.

In Menubar, create an empty note and add a line. Hide line numbers
with Ctrl+/. Open Orbit by keyboard, choose Grid and switch languages.
Check the note, disabled items, radio selection and visible files.
Reset the workspace. Run
`npm run verify:example-installs -- --run menubar_editor menubar_submenu`
and repeat with `--copy`.

In Context Menu, duplicate and star the file, change the light
and zoom the landscape. Switch languages and delete the copy.
Check keyboard and button activation, a second press, the right
mouse button, nested focus and text wrapping at 200%. Repeat the
press near the bottom edge by mouse in Chromium and touch in WebKit.
Verify the menu stays closed and the file has no copy. Run
`npm run verify:example-installs -- --run context_menu_basic context_menu_submenu`
and repeat with `--copy`.

For month grids, run `npm run verify:site -- --webkit-search`.
At 320 px, check both Calendar examples and open all three date
dialogs in both languages. At 100% show the entire week and keep
Touch triggers at least 44 px tall. At 200% fit seven days inside
each dialog, let the meeting time wrap on its trigger and
check text ranges for collisions, align weekdays with dates and
keep the entire focused button visible on entry, End, three Left
presses and Home. Close each popup with Escape and verify focus
returns to its opener. Sample the document width on animation
frames from opening until focus enters the dialog, including
the frame before the anchor coordinates arrive.

In both Calendar examples, Tab between the header controls. Move
from October 15 to 16 and back. In each forced palette the short bar
stays on the 15th while the outline follows focus. Tab between wheel
columns. Check the day outline at both scroll limits in each picker.
With `npm run verify:scoped-css` check Touch corners, motion settings,
Tab past a disabled date and the `--dxui-focus` override. See
[RFC 0196](rfcs/0196-calendar-focus.md).

In the four Touch picker examples, press Enter to open each dialog.
Tab between the month controls and press Escape. Check the outline on
the day, header and opener. Try February 29 in 2027 and 2028 in both
text fields. In both forced palettes only invalid fields have a dashed
border. Check the nine points on each 44 px button and native select.
Scoped CSS also covers invalid triggers, fallback dialog focus and
motion settings. See [RFC 0197](rfcs/0197-date-picker-focus.md).

In each typed example, start with February 29, 2028. Change the
year to 2027, then choose the highlighted day again. Check that
the 2028 value returns and the error clears twice in succession.
In the calendar, browse to March and press Escape first. The draft
must survive cancellation. See [RFC 0198](rfcs/0198-picker-reselection.md).

For CalendarWheel, DateTimeWheel and TimePicker, run
`npm run verify:site -- --navigation --webkit-search`. Measure the
selected row against its highlight in all eleven columns at normal
and double text size, then with custom spacing and column height.
Repeat with Home, End and ArrowDown and check both motion opt-outs.
At 320 px measure the selected digits inside each column at 100%,
150% and 200% in both languages. Confirm each date stays on one
line, each time stays on one line and the page fits. Center the
year wheel at double text and press ArrowDown in Default and Touch.
Check that replacing the month keeps the wheel under the pointer.
Test release after dragging, the last day in a month and leap day
changes. Run
`npm run verify:example-installs -- --run calendar_month calendar_wheel date_picker_basic date_picker_input date_time_picker_calendar date_time_picker_wheel`
and repeat with `--copy`. The wheel examples check width, selected
text and vertical alignment at double size.

On Card, run `npm run verify:site -- --navigation --webkit-search`.
At a 768 px viewport, test side cards with 201, 383, 384 and 548 px
inside the border. Check both writing directions and body overflow.
Test Primary and composite ImageFull over black and white with each
theme. The ordinary page contrast scan cannot see a sibling scrim.
Hover the filled actions in Autumn, Abyss and Winter. Verify that
the label gains an underline and the background stays opaque.
At 320 px and 200% text, use Tab to reach Save. Reject a blank
name, trim a saved one and restore it after editing. Select a
dashed card and save a print. Switch density and language before
checking the draft, pressed states, count and Touch targets. Run
`npm run verify:example-installs -- --run card_basic card_variants card_media`
and repeat with `--copy`. Check the side media at 768 px and 200%
text in the standalone app too.

On Timeline, run `npm run verify:site -- --navigation --webkit-search`.
Check the four list names and the 13 machine-readable dates and
times across a language change. At 320 px with normal and double
text, verify dates above descriptions, the marker axis and the ends
of each line in both directions. At desktop width check both layouts.
Make a date wrap in one horizontal item and compare marker heights.
Run
`npm run verify:example-installs -- --run timeline_release timeline_cards timeline_compact`
and repeat with `--copy`. Check the event counts, months, widths
and the extra `badge` feature only for the cards.

On Scroll Area, run `npm run verify:site -- --navigation --webkit-search`.
At 320 px, Tab into the version list with normal and double text.
Check the focus indicator, press Page Down and wait for a stable
positive scroll offset before pressing End. In Chrome 159 sending
End 125 to 195 ms after Page Down left the list on the first page
in 7 of 30 runs. Waiting for the offset to settle passed all 30.
The last tag must be visible without moving the page. Switch languages and
back. Check the heading, accessible name, scroll position and width.
Return to the first row with Home. In Chromium check the outline
with forced colors. Run
`npm run verify:example-installs -- --run scroll_area_tags` and
repeat with `--copy`. Each app should need only `scroll-area`.

On Hover 3D, run `npm run verify:site -- --navigation --webkit-search`.
Check the single card and the three presets at 320 px with normal
and double text. Switch to Chinese and tap the card. Move the mouse
to the upper left of each card. Check the angle, tilted bounds,
matching corner radii and reset on exit. Return to desktop width
and compare all three presets on one row. Run
`npm run verify:example-installs -- --run hover_3d_card hover_3d_intensity`
and repeat with `--copy` to check the standalone examples.
See [Motion](#motion) for the nine zones and both motion preferences.

On Tabs, run `npm run verify:site -- --navigation --webkit-search`.
At 320 px, check that horizontal lists stay on one row at normal
text size and wrap at double size. Check each button and list for
overflow. Follow the indicator to Releases and the focus ring to
Password. Tab into the panel and change languages. The name and
password drafts must survive. Billing stays disabled and linked to
its hidden panel. Check the corners of a short Touch label and the
line breaks in a long word. Run
`npm run verify:example-installs -- --run tabs_account tabs_vertical tabs_underline`
and repeat with `--copy` to exercise the three standalone recipes.

On Stat, run `npm run verify:site -- --navigation --webkit-search`.
Check that Revenue shows one, two and three complete amounts at
320, 530 and 1366 px respectively at normal text size.
At 320 px check both languages and text sizes. Arrow through both
horizontal groups, wait for each item to snap into view and check
that the vertical group fits. Each value should stay on one line.
Check that only the horizontal lists have a tab stop. The inset
outline should remain visible after each arrow press. Tab through
the actions and back before using the pointer. Verify focus moves
from list to button and back in forced colors at double text.
Check the focus token with `npm run verify:scoped-css`.
Check the three Touch targets
and tap to simulate and undo a payout.
Add credits, open Usage, simulate a payout and switch to Chinese
before undoing it. Run
`npm run verify:example-installs -- --run stat_revenue stat_vertical stat_actions`
and repeat with `--copy`, adding `dashboard` to the copy run.

On Color Picker and Number Input, run
`npm run verify:site -- --navigation --webkit-search`. At 320 px,
check row bounds and the full input value at normal and double
text sizes. Tap presets and steppers. Keep the Chinese weight unit
on one line. Compare short hex previews with applied colors, retain
an invalid draft across a language change and commit valid input on
blur. Check the four button names, composition, keyboard bounds,
decimal steps and the cart total. Type 9 and click Increase quantity.
At 10 press ArrowDown without refocusing. Expect 9. Tab to Weight
and check the outline in forced colors. `npm run verify:controls`
counts commits and checks rounded Touch targets in all three sizes.
Run
`npm run verify:example-installs -- --run color_picker_swatches number_input_cart`
and repeat with `--copy`. The published 0.11.0 picker still uses
"Preset colors" for the group name in both languages.

On Chart, run `npm run verify:site -- --navigation --webkit-search`.
Check all three SVG names, months, units and the ten grouped values
against the keyboard selection. Switch languages with May selected.
At 320 px and both text sizes, tap a month and check that numbers
stay on one line, the total clears the donut and no reading covers
the bars. At double size, add 0.12em of letter spacing to the
tables. Allow long names to wrap. Confirm the six months and dollar
amounts in Dashboard.
Run
`npm run verify:example-installs -- --run chart_revenue chart_traffic chart_bar`
and repeat with `--copy`, adding `dashboard` to the copy run.

On Steps, run `npm run verify:site -- --webkit-search`. Check all
three previews at 320 px with normal and double text, English and
Chinese, LTR and RTL. Measure the numbers, stage names, hit areas
and both preview and page widths. Use Enter and Space to reach
each boundary. Check focus, completion text and the current step
after changing languages. Run
`npm run verify:example-installs -- --run steps_checkout steps_descriptions steps_clickable`
and repeat with `--copy`. The published 0.11.0 component always
uses English for its hidden completion text.

On Skeleton, check that all 35 shapes stay visible and separate
at 320 px, including at 200% text size and in RTL. Check a normal
pulse and both the reduced motion and local motion opt-outs with
`npm run verify:site -- --webkit-search`. Show the profile, switch
languages and return to loading. Check status text, keyboard focus,
the busy state and the height of the profile. Run
`npm run verify:example-installs -- --run skeleton_card skeleton_list skeleton_table`
and repeat with `--copy`. For 0.11.0, run the same clipboard samples
with the published CLI and crate. Check both motion opt-outs again.
On a muted background, check the fill at the faintest point of the
pulse. See the [theme comparison](rfcs/0118-skeleton.md#muted-surfaces)
for the full set of surfaces and the 0.11.0 class override.

In Tree, expand all, select tree.rs with Space and switch languages.
Check the selected file path and both bulk actions. Keep the file
name together when it fits on the next line. Collapse all, reopen
and check the selected Tab stop. Repeat the layout check at double
text size. Run `npm run verify:example-installs -- --run tree_files`
and repeat with `--copy`.

In Rating, change both scores, switch density and language, then
change just the service score. Verify translated radio names,
the two rows of five at 320 px in Touch and the static average.
Move from five to six with ArrowDown and back with ArrowUp.
The outline follows the focused radio and disappears on blur.
In both forced palettes, check for solid and hollow stars in
each score. Use `npm run verify:scoped-css` to repeat the checks
without example styles and with disabled stars.
Run `npm run verify:example-installs -- --run rating_review` and
repeat with `--copy`.

In Breadcrumb, check the six absolute destinations and three
navigation names. Switch languages and check for a single current
page per trail. Test the nine points of each 44 px hit area and
check that each separator stays with a label at 200% text.
Repeat the corner checks with Pastel. Tab from Home to Catalog.
Verify the 2 px outline appears immediately. Test both motion
preferences and custom focus colors on ordinary and current links
with `npm run verify:scoped-css`. See [RFC 0200](rfcs/0200-breadcrumb-link-focus.md).
Run `npm run verify:example-installs -- --run breadcrumb_basic breadcrumb_custom`
and repeat with `--copy`.

Check the 2 px keyboard outline after toggling the Avatar photo,
copying a Tooltip link, tabbing to its manual fallback, choosing
a file action and dismissing the canvas menu with Escape. Override
`--dxui-focus` and verify the color. Only the photo toggle has a
2 px gap. See [RFC 0201](rfcs/0201-example-control-focus.md).
Run `npm run verify:example-installs -- --run avatar_basic tooltip_basic context_menu_basic context_menu_submenu`
and repeat with `--copy`.

Open Dependencies with Enter, change languages and close it
with Space. In both installation modes, Tab to each copy button
and check the clipboard against the adjacent code. Check focus
after selecting a framework and scrolling the regional metrics
table at 320 px with double text. Keep both indicators inside
the viewport in standalone apps, including forced colors.
See [RFC 0203](rfcs/0203-example-installation-focus.md).
Run `npm run verify:example-installs -- --run combobox_search table_striped`
and repeat with `--copy`.

On Input and Textarea, tab through Default, Soft and Ghost. Check
the foreground ring, a custom `--dxui-focus` and the system outline
in both forced palettes. Type 140 characters in Message and add one
more. The ring should now match the destructive border. Run
`npm run verify:scoped-css` without the example styles and
`npm run verify:example-installs -- --run input_states textarea_basic`
in both modes. See [RFC 0205](rfcs/0205-text-field-focus.md).

On the same pages, set Touch and 200% text at 320 × 568. Center
only the first field, then Tab forward and back. Check that the
field clears both the sticky header and the bottom edge by 4 px
before any pointer interaction. Use `--webkit-search` with the
site navigation checks to include WebKit. See
[RFC 0206](rfcs/0206-text-field-visibility.md).

On Select and Combobox, press Arrow Down in the opening frame.
Check that the highlight survives placement. With Escape before
or after placement, focus stays on the control, the highlight
clears and the selection stays put.
On Native Select, check the outline color on the first focused frame
in Chromium and WebKit. Run `npm run verify:scoped-css` without
the example styles, then `npm run verify:example-installs -- --run select_basic select_multiple native_select_basic combobox_groups`
and repeat with `--copy`. See [RFC 0207](rfcs/0207-selection-field-focus.md).

In Tooltip, read the copied guide URL, deny write permission,
verify the read-only fallback and retry. Toggle the right border.
Try B, I, U and M within the formatting group and B outside it.
Check language changes, composition, repeat and modifiers.
Run `npm run verify:example-installs -- --run tooltip_basic tooltip_sides tooltip_shortcut`
and repeat with `--copy`.
In Hover Card, compare the floating description with Project
details. Keep the native disclosure open while switching languages.
Check both touch targets and the link destination.
Focus the profile link and press Tab. At 320 × 380
the next stop is Project details. At 320 × 320 with 200% text in
Chromium, check the scrolling card in both forced palettes. End
must reach the last line and Escape must return focus to the link.
Check `--dxui-focus` with `npm run verify:scoped-css` and
`npm run verify:example-installs -- --run hover_card_profile`.
Repeat the install with `--copy`. See [RFC 0199](rfcs/0199-hover-card-focus.md).

In Popover, halve the column width and measure the guide. Try
empty, fractional, nonnumeric and out-of-range input. Check both
limits and the last valid width after Escape. Check every filter's
Touch area and verify that only Apply changes the list. Switch
languages with one row visible. Reset and Apply must show all three.
Run `npm run verify:example-installs -- --run popover_basic popover_filter`
and repeat with `--copy`.

Add `--webkit-search` to `--navigation` to repeat search in Playwright
WebKit. Both browsers open Select by click at 320 × 380 with 200% text
and Touch. Check trigger focus, axe, disabled item skipping, Home,
End, selection and reopening without moving the page.
At the same size, open the grouped Combobox by click and by keyboard.
Check focus, the last choice, prefix search and Space. Filter the
frameworks to `y`, clear the text and verify that the highlighted
option is the only element with its ID. Check composition keys,
native text editing and alignment after filtering. Tab out, confirm
that all five header controls fit and switch languages twice with
200% text. Check the full page width in both languages.
On Dropdown, open View at 320 × 380 in RTL with Touch and 200% text.
Check the mark, label, shortcut and both ends of the list. Open Share
with a long unbroken option. Check both panel edges and focus return
after ArrowLeft and Escape.
Hover Share before pressing ArrowRight and ArrowDown. Escape must
return to Share. A second click on Actions closes the root menu.
Check that Shift+Tab from the first item closes the menu on return
to its trigger.
On Menubar, check Touch targets at 320 × 380, text up to 200%,
RTL check marks and a long submenu option. Disable the Tab stop,
remove its replacement and restore both triggers. Verify a single
enabled Tab stop and unchanged focus after composition keys.
Scroll the workspace into view with the mouse parked over the future
position of Reset or Layout. Open Project immediately with ArrowDown.
Focus must stay on Open until the mouse moves. Check hover on both
the menu item and the adjacent trigger.
On Context Menu, try Shift+F10 during composition, with key code
229 and with Ctrl held. Each must leave the event untouched. Open
both panels with Shift+F10 in RTL at 320 × 380 with Touch and 200%
text. Check the mark inset, a long submenu filename, ArrowLeft
and focus return after each Escape.
Open each menu from its button with double text. Verify the 12 px
gap, then use End and Home to reveal the last and first enabled
items without scrolling the page. The panel height limit must
clear on a new right-click. See [RFC 0202](rfcs/0202-context-menu-button-clearance.md).
Open the file menu from the button and right-click the file at two
points within the same focusable tab panel. Check both coordinates,
retained focus, zero `hidden` changes and ordinary click dismissal.
On Popover, focus a field, send composition and key code 229 events,
then press Escape. Check trigger focus. Enlarge text to 200% with
the panel open in RTL. Keep its edges visible and its last control
reachable at 320 × 380. Moving to the density controls must dismiss
the panel and leave focus on the new control.
Use Space on Paused and click Reset. The panel must stay open with
no checked statuses. Escape returns to the trigger. Repeat with
Apply by mouse in Chromium and by touch in WebKit. Check all three
rows. Focusing the surrounding tab panel directly or clicking the
page background still closes the filter without refocusing its button.
On Breadcrumb, replace a link and then the current page with an
80-character word at 320 px. Both labels must fit the list and the
document without horizontal scrolling.
At 320 px and 200% root text size, check the entire Breadcrumb page
and the heading of each component in English and Chinese.
On Rating, check nine points on each Touch star at 320 px with normal
and double text sizes. Tap the bottom end of the fifth service star
and press ArrowDown. The sixth star must be checked and focused,
with six stars filled and the quality score unchanged. Check the
ring on six, move it to five with ArrowUp and blur the input.
Neither label should still have a ring.
On Tree, dispatch composing key events including key code 229.
Check the enabled Tab stop, a disabled parent, prefix search, RTL
branch keys and arrow orientation. Test nine points on Touch rows
and chevrons at 320 px, open a branch by tapping the chevron corner
and select a child with an 80-character name.
On Tooltip, tap an unfocused border button. Its first tap must
toggle the border and leave the tooltip closed. Then focus all
four sides at 320 × 380 and 200% text.
Check the reported side and the gap to the trigger. Replace each
description with a long word, check the vertical fallback and try
cancelled Escape, composition, normal Escape and immediate blur.
Tab onto a scrolling tooltip or the next button, then use Escape.
Focus must end on the corresponding trigger. Open File actions and
dispatch an outside press before the first placement. Check that it
closes and that a new right click still moves an open menu.
The runtime fixture checks a custom ID and an existing description
across hover, keyboard activation and dismissal.
On Hover Card, move the mouse off a focused link and wait past the
close delay. Check cancelled Escape and composition. At 320 × 380
in RTL with 200% text, the long description must wrap inside the
viewport while the link stays reachable. Escape keeps link focus.
Both browsers check the menu, search, theme and language
controls at 640 and 1024 px with 200% CSS zoom. The default Chromium
run covers Ctrl/Cmd+K, arrow keys, Escape
and focus return, editing, synthetic IME keys, a touch selection of a
Chinese block and a component slug. It verifies that theme, language and
install mode survive these transitions.

The layout check opens Dialog at 320, 360, 375, 390, 768 and 1280 px.
It renames a project, switches language, density and installation, copies
the matching entry point and follows the reference links. It also checks
an initial `#api` fragment and 200% CSS zoom at 640 px. The two
`verify:example-installs -- --run` modes now select Touch for `dialog_form`
and require the standalone trigger to respect the selected minimum height.
Focus Save during the opening frame and press Enter after initial focus
settles. Check that Save keeps focus until activation and focus returns
to the trigger. The site exercises the same timing on Cancel in the
Alert Dialog transfer form.

The navigation check exercises all nine Dialog, AlertDialog, Drawer and
Sheet demos. At 320 px it checks labels, focus, draft retention, action
results, typed confirmation, goal cancellation and filter counts across
language changes. The rename form also closes before the first focus
frame. Verify that focus returns to the opener unless it was explicitly
moved outside the panel. Both standalone installation modes repeat the
early close and check that no scroll lock remains.

Run `npm run verify:example-installs -- --run drawer_basic drawer_actions`
and repeat with `--copy`. In Touch at 320 px, check nine points on
each goal control at ordinary text size. Double the text size and
Tab through both drawers, including the last action and back to the
first. The entire goal value must still be visible when focus
returns to Decrease. Reverse to Cancel and use Enter to return to the opener.
Check the forced-color outline and verify that the panel needs no
horizontal scroll. The site repeats this at 375 px height in Acid
with Chromium and WebKit. `npm run verify:scoped-css` checks a direct
Close, nested Close and panel focus using only the `drawer` feature.

Run `npm run verify:example-installs -- --run sheet_side sheet_filter`
and repeat with `--copy`. In Touch at 320 px, check that all nine
points on each filter switch reach the intended control and the last
track clears the Apply button by at least 20 px. Double the
text size and check the headings fit within two lines. Tab from
Done to Close on each side. In Filters visit the field, all switches
and both actions before Close. Check that each focused control stays
inside the panel. Verify the focus outline, title clearance, all
nine Touch points, wrapping and focus return. The site repeats this
at 375 px height with Chromium and WebKit. `npm run verify:scoped-css`
also checks scrollbar clearance, a custom header and an explicit flex
layout with just `sheet`.

Run `npm run verify:example-installs -- --run dialog_form dialog_share dialog_scrollable command_dialog`
and repeat with `--copy`. In Rename and Share, use 200% text with
Touch at 320 px. Tab from the field through the action and Close,
wrap to the field and reverse back to Close. Verify the focus outline,
header clearance, all nine Touch points and Enter returning focus.
The site repeats this at 375 px height with WebKit and Chromium.
`npm run verify:scoped-css` checks the title and full-width description
with just `dialog`. The runtime check also opens Sharing in Settings
and requires the entire Popover to fit in the viewport before Escape.

Run `npm run verify:example-installs -- --run alert_dialog_confirm alert_dialog_input`
and repeat with `--copy`. Both examples use Touch. Tab from Cancel
to Delete, then back with Shift+Tab. In the transfer dialog at 200%
text, try the same keys before and after entering ` acme-prod `.
Check the focused target before scrolling by hand. Escape should
return to the trigger. The site repeats the checks in Chromium with
forced colors and in WebKit with `--webkit-search`. At 320 × 375,
Tab back to the field and verify that the entire input stays visible.

On Accordion, use Up to wrap to the last question and Enter to open
it. Open the CSP card, expand all steps and switch to Chinese. All
three examples should keep their open panels. Collapse all and open
the second step with the keyboard. At 320 px and double text, inspect
the open panels and both actions in LTR and RTL. The add-on cards on
Checkbox must leave room for the description and include the price
in each checkbox's accessible description.

On DataTable the test checks sort, selection, a filter with no results,
page boundaries, hidden columns and view changes. At double text size,
use ArrowRight on the release table to reach the last visible column
without scrolling the page sideways. The Table check verifies
localized captions, distinct member buttons and access to the last
column. It checks the release, invoice and member tables at 320 px
before any manual scroll. The Empty check exercises all three actions
and verifies focus after each reset. To check the isolated installs, run

```bash
demos=(
  accordion_faq accordion_multiple accordion_bordered checkbox_cards checkbox_basic
  dialog_form dialog_scrollable dialog_share alert_dialog_confirm alert_dialog_input
  drawer_basic drawer_actions sheet_side sheet_filter
  data_table_users data_table_states table_invoices table_striped table_status
  empty_projects empty_search empty_permission
)
npm run verify:example-installs -- --clipboard "${demos[@]}"
npm run verify:example-installs -- --copy --clipboard "${demos[@]}"
```

For the [Accordion and reflow regression](rfcs/0141-accordion-and-example-reflow.md),
also run the apps under strict CSP. The clipboard checks above cover
compilation. These commands exercise the controls in the browser.

```bash
demos=(accordion_faq accordion_multiple accordion_bordered data_table_states checkbox_cards checkbox_basic)
npm run verify:example-installs -- --run "${demos[@]}"
npm run verify:example-installs -- --copy --run "${demos[@]}"
```

Run `npm run verify:site-pages -- "$SITE_DIR"` on the actual Pages
directory after `npm run site:pages -- "$SITE_DIR"`. Use the output path
reported by the [Pages build](#ci-plan) with `--profile site-release`.
Repeat with `--base-path showcase` on the build to exercise a subdirectory.
The writer reads the prefix and follows the JS, WASM and stylesheet
references even if the directory still contains older hashed files.

Keep the three-layer mark at the site root in SVG and ICO. Every page
must resolve the same pair under the deployment prefix. Check the MIME
types, decode both assets and inspect the 16 and 32 px ICO frames on
light and dark backgrounds. The full diamond should remain visible at
both sizes.

The static check uses Chromium at 320 px without JavaScript for all
117 routes and a real HTTP 404. It checks escaping, titles, descriptions,
links, theme boot and preloads. With scripts on, it serves those files
under strict CSP and delays Wasm at 375 px. Compare the title, language,
summary and navigation before and after mount on Home, both guides,
the block index, a component, a block and a missing page. Cover explicit
language overrides, invalid tags, blocked storage and browser preferences.
Then check history, language switching, Dialog focus and a single
request each for JS, CSS and Wasm, including URLs with a query. Append
`--timings` for five cold and warm pairs at 1280 and 375 px, with gzip
bytes per asset. These local runs use no network or CPU throttling.

Use `npm run verify:site -- --csp` for just the Web script checks.
They verify the response policy and catch policy violations and page
errors across navigations. A separate page must reject an injected eval.
The static server has no dev server, so Playwright keeps only the debug
build's `/_dioxus` socket idle. Countdown must tick across a theme switch
and cancel its outstanding timeout on client navigation. Both a code block
and the Dialog share example write to the clipboard and announce a manual
fallback when Chromium denies writes. Test the standalone Web apps with
`npm run verify:example-installs -- --run countdown_sale dialog_share`,
then repeat with `--copy` after `--`.

For a focused theme regression run `npm run verify:site -- --contrast`.
It visits Badge twice and checks the visible `9+` label with every preset.
The full check covers all presets on eleven routes, including the
nine Link variants, selected label on Code Tabs, selected contact
on Item, tinted Attachment rows and the Info toast. Check the corners
of a Touch action at each preset radius. Each preset gets up to
three seconds for computed text and ancestor colors to settle. Two unchanged
frames after the last transition are required. A timeout reports the path,
theme, changed colors and pending transitions. A nested motion fixture
requires a real child transition, verifies detection of a persistent 1:1
contrast failure and exercises the timeout. Both commands use the same
contrast thresholds and axe rules.

`npm run verify:desktop-interactions` builds the Desktop preview and runs its
in-app self-test (RFC 0017). Ten scenarios cover the compiled preview
stylesheet (RFC 0049), the preview theme toggle (RFC 0050), the dialog focus
scope, anchored overlay, listbox, menu mode, toast timer, calendar focus following,
Menubar, and Navigation Menu inside the Desktop WebView. The command exits
with the self-test status. It opens a window, needs a GUI session, and is not
part of default or release gates.

`npm run verify:mobile-interactions` runs the same scenarios in an iOS
Simulator build of `examples/mobile-demo` (RFC 0018). It boots an iPhone
simulator on iOS 26 or older when none is running, and passes only when the
app console reports success. It needs Xcode and is not part of default or
release gates.

`npm run verify:android-interactions` runs the same scenarios in an Android
emulator build of `examples/mobile-demo` (RFC 0020). It boots the first AVD
headless when no emulator is running, requests the self-test through the
`debug.dioxus_shadcn.self_test` system property, and passes only when logcat
reports success. It reports an NDK install whose symbolic links were stored as
text files before building. It needs the Android SDK, NDK, and an AVD and is
not part of default or release gates.

`npm run verify:browser-local` runs the opt-in browser-backed checks serially:
mobile browser smoke, rendered component DOM verification, Web screenshot
smoke, and runtime interaction verification. It is not part of default or
release gates. Do not parallelize these Web preview browser commands; each
command starts and cleans up its own `dx serve` process, and parallel runs can
produce duplicate preview roots or duplicate component targets.

`npm run verify:repo-hygiene` checks that inactive workflow files, generated
directories such as `node_modules/`, `target/`, `dist/`, and `build/`, and known
generated artifacts are not committed. It is read-only and reports drift without
removing files.

`npm run verify:ci-docs` checks that the opt-in CI browser smoke guide and
workflow template still reference the current local verification aliases and do
not add an active browser smoke workflow.

`npm run verify:ci-workflow-template` checks that the documented browser smoke
workflow template, RFC 0009 activation policy, CI browser guide, package alias,
and active workflow absence stay aligned. It is read-only and does not create
workflow files, run GitHub Actions, install browsers, upload artifacts, or
change rollout policy.

`npm run verify:browser-artifact-policy` checks that CI browser artifact
guidance, workflow template upload fields, RFC 0009 artifact policy,
`.gitignore` screenshot patterns, repository hygiene boundaries, and release
wiring stay aligned. It is read-only and does not launch browser automation,
upload artifacts, delete local files, enforce remote retention, or validate
screenshot pixels.

## Mobile Browser Smoke Gate

Run only when Playwright Chromium has been installed:

```bash
npx playwright install chromium
npm run verify:mobile-browser
npm run verify:rendered-component-dom
npm run verify:web-screenshot-smoke
npm run verify:runtime-interactions
npm run verify:browser-local
```

For local machines with a supported Chrome executable, the command also accepts:

```bash
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:mobile-browser
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:rendered-component-dom
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:web-screenshot-smoke
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:runtime-interactions
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:browser-local
```

Optional local screenshot capture:

```bash
DIOXUS_UI_MOBILE_BROWSER_SCREENSHOT=1 npm run verify:mobile-browser
DIOXUS_UI_WEB_SCREENSHOT=1 npm run verify:web-screenshot-smoke
```

With an external Chrome executable:

```bash
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" DIOXUS_UI_MOBILE_BROWSER_SCREENSHOT=1 npm run verify:mobile-browser
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" DIOXUS_UI_WEB_SCREENSHOT=1 npm run verify:web-screenshot-smoke
```

The screenshot artifact uses the ignored
`dioxus-ui-mobile-browser-preview-*.png` pattern and should not be committed.
When screenshot capture is enabled, the script validates the generated PNG
signature, nonzero byte size, and dimensions against the mobile viewport lower
bound.

This opt-in command starts the rendered Web preview, uses a mobile browser
viewport, asserts the Mobile Web profile and representative preview panels, and
cleans up the preview server. It is not part of the release gate and remains
outside default release gates until CI or local release stability is proven.

The Web screenshot smoke command also remains outside default release gates. It
checks the rendered Web preview at `1280x900` and `390x844`, and screenshot
capture stays opt-in through `DIOXUS_UI_WEB_SCREENSHOT=1`.
For manual release-candidate screenshot review, see
`docs/components/release-screenshot-review-checklist.md`.
For screenshot cleanup and retention, see
`docs/components/screenshot-artifact-retention.md`; screenshot files are
temporary local review aids by default and should not be committed or uploaded
by normal local verification.
For copyable manual review evidence, use
`docs/components/release-screenshot-review-notes-template.md`.
For the full manual release-candidate browser review sequence, use
`docs/components/release-candidate-browser-review-runbook.md`.
For release aggregate failure isolation, use
`docs/release-gate-failure-triage-runbook.md`.

For CI setup, artifact upload, and non-blocking job policy, see
`docs/ci-browser-smoke.md` and `docs/ci-browser-workflow-template.md`. This
repository does not add a browser workflow until that workflow is reviewed
separately.

Manual release review:

- Tailwind CSS v4 input stylesheet remains `@import "tailwindcss";`.
- generated templates remain self-contained.
- component docs and registry entries remain in sync.
- accessibility contract changes are reflected in component docs.

## CI Plan

Pull requests run formatting, Clippy, the Rust version floor and these checks.

```bash
cargo check --workspace --all-features
cargo test --workspace --all-features
cargo test -p dioxus-shadcn-cli --test registry
scripts/generated-fixture-smoke.sh
npm run verify
npm run verify:ci-plan
npm run verify:site-css
npm run verify:site-catalog
npm run verify:site -- --pr
```

The site check needs `dx` 0.7.12, the `wasm32-unknown-unknown` target and
Playwright Chromium (`npx playwright install --with-deps chromium` on
Linux). It runs the strict CSP and clipboard checks, search, home, Dialog
and both languages at 320 and 375 px across the catalog. At 320 px,
every component page and its title must also fit with the root font
size set to 200%. Check each example preview separately on every
component page. Content can escape a preview without widening the
document. The [display checks](rfcs/0149-preview-reflow.md) also
measure text in both directions, keep the terminal keyboard accessible
and exercise all ring values and motion preferences. The test
also checks the [gallery](rfcs/0092-site-showcase.md), draft retention across theme
changes, one shared install choice and the Dialog trigger at 320 × 568.
The PR sample runs the more expensive light and dark audits, example tabs
and reference checks on home, Dialog, Data Table and the Dashboard block.

On pushes to `main`, `.github/workflows/ci.yml` runs the full local
release aggregate.

```bash
npm run verify:release
```

The release aggregate includes the feature gate, generated fixture smoke,
release documentation checks, package script wiring checks, and CI documentation
checks. The feature gate recompiles the same crate many times. Run it
independently with the following command.

```bash
scripts/feature-check.sh
```

The separate `.github/workflows/pages.yml` job builds for the root of the
custom domain. To reproduce, set `SITE_DIR` to the public directory
printed by the build. Run the remaining commands in the same checkout.

```bash
dx build --release --package dioxus-ui-site --platform web --profile site-release
for wasm in "$SITE_DIR"/assets/*.wasm; do
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals -o "$wasm" "$wasm"
done
npm run site:pages -- "$SITE_DIR"
npm run verify:site-pages -- "$SITE_DIR"
npm run verify:site -- --artifact "$SITE_DIR"
```

Upload uses this directory only after both checks pass. The first visits
the static HTML and real 404, then tests mounting, history and language.
The second serves those files directly under strict CSP and runs the full
interactive suite, including every example and the preset matrix.
`npm run verify:site` alone builds a debug site with SPA fallback.

Local elapsed time on 2026-12-27 with Chromium 149 and a warm Rust
cache was 61 s for the PR command, 3.9 s for the static check and
314 s for the full interactive check on the optimized directory.
The latter two exclude the release build. These are local costs, with
other tests running, and do not predict hosted runner times. Run debug
site builds sequentially when they share a target directory. A second
build can replace the JS and WASM during a navigation. See the
[failure cases](rfcs/0091-component-site.md#ci-controls).

The separate mobile preview screenshot smoke remains opt-in. See
`docs/ci-browser-smoke.md` and `docs/ci-browser-workflow-template.md`.

## Runtime Web Verification Gate

Run after changes to runtime verification fixtures or experimental Web runtime
adapters:

```bash
cargo test -p dioxus-ui-runtime-web-verification
cargo run -p dioxus-ui-runtime-web-verification
node scripts/runtime-web-verify.mjs
```

This currently verifies compile-checked runtime panel metadata and visible
fallback status output for focus, portal, timer, live-region, measurement,
scroll command, pointer, and gesture contracts. The Node command is the
separate expensive browser-assertion prerequisite check; it asserts stable
fixture output for focus, portal, timers, live-region, measurement, pointer,
gesture, and Message Scroller prerequisites before a real Web runtime browser
driver is promoted.

Do not promote runtime Web verification into the default release gate until the
fixture renders under a Web runtime and the browser assertions are stable.

## Runtime Desktop Verification Gate

Run after changes to Desktop runtime verification fixtures or Desktop-specific
runtime adapter plans:

```bash
cargo test -p dioxus-ui-runtime-desktop-verification
cargo run -p dioxus-ui-runtime-desktop-verification
```

This currently verifies compile-checked Desktop WebView smoke metadata and
visible fallback status output for focus, portal stacking, timers, live status,
measurement, pointer capture, and conservative gesture checks.

Do not promote runtime Desktop verification into the default release gate until
the fixture starts a real Desktop WebView and the smoke checks are stable.

## Desktop Preview Gate

Run after changes to the rendered Desktop preview shell:

```bash
node scripts/desktop-preview-verify.mjs
```

This verifies the Desktop preview binary, Tailwind CSS v4 source input, stable
`data-preview-*` selectors, and representative command-line Desktop smoke
output. Desktop WebView screenshot capture remains separate until repeatable.

## Desktop WebView Screenshot Feasibility

M39 probed local Desktop WebView screenshot capture and did not add a screenshot
smoke gate. macOS capture tooling is present, but the Desktop preview does not
currently produce a stable native window to select: `dx serve --platform
desktop` can build and launch before the macOS app exits with `SIGBUS`, and the
direct Cargo preview binary also exits without a repeatable window.

Do not add `scripts/desktop-webview-screenshot-smoke.sh` to local, CI, or
release gates until a local GUI session can launch the Desktop preview
consistently and select it by stable title, process name, or window id. Continue
to use `node scripts/desktop-preview-verify.mjs` as the supported Desktop gate.

## Runtime Mobile Verification Gate

Mobile verification now has a Mobile Web profile structural gate, but native
Mobile verification remains documentation-only until a repeatable device or
emulator command exists.

After changes to Mobile runtime plans, review:

```text
docs/components/mobile-web-profile-verification.md
docs/components/runtime-mobile-verification-checklist.md
docs/components/runtime-desktop-mobile-verification.md
docs/components/runtime-renderer-verification.md
```

Do not add Mobile runtime adapters or default component behavior until touch,
safe area, visual viewport, native scroll, reduced motion, and visible status
checks can be repeated and fallback states are visible.
