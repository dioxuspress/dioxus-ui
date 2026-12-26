# RFC 0088: Selective Delivery and CLI Diagnostics

- Status: Proposed
- Created: 2026-12-26
- Baseline: `v0.10.1`, Dioxus 0.7.10
- Work: [M231](../../TODOs.md#m231-selective-delivery)

## What users pay for

Keep `default = []` and the current component features. A copied project
owns its requested modules and shared helpers. A crate consumer should be
able to scan just the enabled components for CSS. A release report should
distinguish source bytes, build work, reachable code and compiled CSS. The
[example's dependencies](0087-installable-examples.md) can include controls
that the component itself never needs.

## Release experiment

Each column gives bytes compressed separately with gzip level 9. Each row
is a standalone Web app. JS counts the minified bundle reachable from the
generated entry. The CSS column isolates library inputs with app scanning
disabled for the experiment.

| Render | WASM | JS | WASM + JS | CSS |
| --- | ---: | ---: | ---: | ---: |
| Native button | 142506 | 9493 | 151999 | 2043 |
| Native button with unused `button` feature, token CSS only | 142509 | 9493 | 152002 | 2043 |
| Native button with click handler | 163150 | 12763 | 175913 | 2043 |
| Crate Button | 200638 | 12763 | 213401 | 14907 |
| Crate Button with click handler | 200952 | 12763 | 213715 | 14907 |
| All 102 features, only Button rendered | 200706 | 12763 | 213469 | 14907 |
| Copied Button | 199751 | 12763 | 212514 | 3621 |
| Copied Button with diagnostic concatenation | 168322 | 12763 | 181085 | 3621 |
| Crate Button and Swap | 203121 | 12763 | 215884 | 14907 |
| Crate Button and Dialog | 229966 | 13938 | 243904 | 14907 |

Build each app for `wasm32-unknown-unknown` with release `opt-level = "z"`,
LTO, one codegen unit, `wasm-bindgen` 0.2.129 for Web, the Pages
`wasm-opt -Oz` flags and esbuild ESM bundling. Compile the same CLI stylesheet with
Tailwind v4 `source(none)`, explicitly scanning just the named sources, then
minify with Lightning CSS. Scanning the whole styled `src` gave 93930 raw CSS
bytes. Scanning the Button copy gave 14171. The Button and Dialog copies
together gave 4047 gzipped bytes. The empty scan still includes the base CSS.
A real app adds its own classes. The documentation site imports the catalog
and makes a poor proxy for a small consumer.

The full feature selection added only 68 compressed code bytes in this Button
build. Splitting 102 crates has no measured benefit here. The two clickable
buttons differ by 37802 code bytes. Of 130069 source bytes in six copied UI
files, 111300 belong to `class_merge_table.rs`. Replacing the merge with
concatenation saved 31429 compressed code bytes in the copy experiment and
broke [user overrides](0076-user-class-overrides.md). That measures the
cost of the whole path and gives no guarantee of recoverable savings.

## CLI proposal

The following switches and `doctor` are proposed additions. Today
[`dxui init`](../../crates/dioxus-shadcn-cli/src/main.rs) detects crate mode
and writes a directory `@source`. Keep the current no-flag behavior.

| Invocation | Expected effect |
| --- | --- |
| `dxui init --copy` | Initialize local modules offline, even before Cargo resolves the workspace. Leave user dependencies alone. |
| `dxui init --crate` | Require a resolvable dependency, refresh the broad scan and skip empty copy scaffolding. |
| `dxui init --crate --scoped` | Select files for the resolved library features. Re-run after a feature, version, target or checkout path changes. |
| `dxui doctor` | Report mode, resolved package and features, missing modules or script crates, stale CSS and a repair command. Make no project edits. |

Reject conflicting mode flags. Keep `add`, `diff` and `theme add` behavior.
Use a locked, offline metadata query for diagnostics where possible. If the
lockfile, cache or workspace selection is insufficient, explain the missing
input and exit nonzero. Never run a repair implicitly. Keep copy-only
projects usable without registry access.

## Scoped scan

1. Resolve the selected app and styled package IDs from Cargo metadata.
   Honor aliases, workspace inheritance and transitive features. Cargo may
   unify extra features. Report the resolved set. Support the default build
   first and require the matching selection for non-default builds.
2. Use the matching version's feature-gated modules and shared class sources.
   Verify the file selection against that crate's compiled fixtures. The CLI
   registry describes copies and cannot by itself prove crate coverage. In a
   path dependency test, ensure Tailwind's own automatic scan does not
   silently include the whole library. Preserve application source discovery
   per [Tailwind's scanning rules](https://tailwindcss.com/docs/detecting-classes-in-source-files).
3. Keep sorted directives inside a delimited, CLI-owned region. Replace
   only that region. If an older unmarked directory scan overlaps, show its
   location and migration instructions. Keep unrelated `@source` directives,
   tokens and custom CSS byte-identical. Validate all paths before writing
   and retain the CLI's symlink protections.
4. For an unknown library layout, unresolved target, ambiguous package or
   damaged markers, leave files untouched and name the broad scan fallback.
   Explicit broad mode replaces the managed region. Re-running either mode
   twice yields identical bytes. Never remove local copies during a switch.

## Decision tests

- Compare full and scoped CSS using the same fixture and toolchain. Require a
  smaller Button stylesheet, identical computed styles for reachable states,
  missing unrelated selectors and preserved app overrides. Cover Button,
  loading, Touch, Dialog open, DatePicker with Calendar, Swap and a block.
  Remove a used helper to turn the test red. Include default, feature change,
  upgrade, mixed mode, offline, nested workspace and moved checkout tests.
- Record release sizes and cold/warm build times separately. Change one thing
  per comparison. The proposed `npm run verify:delivery` compares paired
  builds, flags an intentionally retained unrelated component, and accepts
  an unused feature with only measured build noise. Establish noise by repeat
  builds before setting a numeric regression limit.
- Try a more compact generated merge table first. Keep it only if it shrinks
  both copied bytes and reachable release bytes beyond measured noise while
  `npm run verify:class-merge`, `npm run verify:class-merge-table`, parity,
  SSR and class override browser tests pass. Otherwise record the result and
  keep the implementation. Revisit packaging only if the delivery comparison
  shows unrelated retained code or a reproducible build cost.
