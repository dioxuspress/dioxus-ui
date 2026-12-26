# RFC 0088: Selective Delivery and CLI Diagnostics

- Status: Implemented in M231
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

## Repeatable measurements on the 0.11 line

Use separate manifests with the same app name and release profile. Time
Cargo separately from binding, optimization and CSS compilation. Start
with an empty target for native and reuse its dependency cache for the
remaining comparisons. Repeat after touching the app source so the second
sample includes a real link. An optional `--cold` run gives every row a
fresh target. Keep the registry cache warm in both cases.

Check reachability using three controls. Compare native with an unused
Button dependency, Button with an unused Dialog feature, and Button with
all features. Calibrate the separation using repeat variation and the
smaller of the two measured increases from actually rendering Swap or
Dialog. A run with overlapping controls is inconclusive and must fail.
Count CSS independently and check for both a Button class and a shared
Touch class. Removing the density input must fail that check.

On the post-M230 tree (`59238ad2`, rustc 1.101.0, Binaryen 134, esbuild
0.25.9), the two links agreed in all ten cases. Unused Button cost zero
compressed code bytes, unused Dialog added 54 and all features added 62.
Rendering Swap added 2492 and rendering Dialog added 30608. Clickable
Button cost 37800 more than the clickable native control. Copying Button
saved 869 code bytes and wrote six UI files totaling 130274 bytes.
The broad CSS was 14961 gzip bytes, the Button reference 3655 and the
copy 3629. Native compiled in 23.85 s cold and 3.28 s warm. Button and
all features took 5.13 and 16.86 s with a shared dependency cache, then
3.84 and 4.17 s warm. These are observations from one machine. Use
`--cold` for independent timing comparisons.

Repeating the baseline on `61b60b6f` with `--cold` reproduced all ten
bundle sizes and zero repeat variation. Native, Button, all features and
copied Button took 33.61, 37.49, 36.30 and 23.52 seconds cold, respectively,
and 5.88, 3.53, 4.31 and 3.61 seconds to relink. Other builds were running
on this machine. These times cannot establish a feature-count threshold.

## CLI proposal

The development CLI supports `--copy`, `--crate` and `--crate --scoped`.
Run `dxui doctor` to diagnose an existing app. By default
[`dxui init`](../../crates/dioxus-shadcn-cli/src/main.rs) detects crate mode
and writes a directory `@source`. Keep the current no-flag behavior.

| Invocation | Expected effect |
| --- | --- |
| `dxui init --copy` | Initialize local modules offline, even before Cargo resolves the workspace. Leave user dependencies alone. |
| `dxui init --crate` | Require a resolvable dependency, refresh the broad scan and skip empty copy scaffolding. |
| `dxui init --crate --scoped` | Select files for the resolved library features. Re-run after a feature, version, target or checkout path changes. |
| `dxui doctor` | Report mode, resolved package and features, missing modules or script crates, stale CSS and a repair command. Make no project edits. |

Reject conflicting mode flags. Keep `add`, `diff` and `theme add` behavior.
Explicit crate mode selects a normal dependency of the package at
`--root` by Cargo ID, including a renamed or inherited dependency. A
sibling package in the same workspace does not qualify. The automatic
path retains its workspace-wide lookup. Validate the stylesheet and module
destinations before creating either file. A mixed app can bootstrap copies
without touching crate scan lines, then refresh those lines independently.

Use a locked, offline metadata query for diagnostics where possible. If the
lockfile, cache or workspace selection is insufficient, explain the missing
input and exit nonzero. Never run a repair implicitly. Keep copy-only
projects usable without registry access.

### Read-only diagnosis

Use `cargo metadata --locked --offline` for the app and resolve its direct
normal dependency by ID. Require an app manifest and an up-to-date lock.
Inspect registered modules on disk as well as declarations to detect a
missing side of either pair. Allow edited copies. Check the scan against
the same source selection used by init. A virtual workspace root requires
`--root` pointing at the member. Compare the complete file tree before
and after success and failure, including projects with no lockfile.

## Scoped scan

For 0.11, `src/lib.rs` declares every component and helper in a separate
file under a single `cfg(feature)` or `cfg(any(...))` gate. Density is
unconditional. Match only this layout and check coverage against Cargo's
feature list. Resolve the normal app dependency and report the features
Cargo unified for its default build. Reject target-specific selection.
Revisit the reader when a new layout fails the full feature test.

In a Tailwind 4.3.3 path dependency trial the default scan included all
123 files even with one explicit Button input. An `@source not` for
the library directory followed by the explicit file reduced that to one
while preserving application discovery. Use that exclusion inside the
managed region and keep a broad switch for users with a different setup.

`npm run verify:scoped-css` measured the following gzip bytes with app
discovery enabled. Chromium matched computed styles for 38 SSR elements.
Removing density broke the 44 px Swap target. Button itself sets a 48 px
minimum in Touch, so the missing helper check specifically uses Swap.

| Consumer | Broad | Scoped |
| --- | ---: | ---: |
| Loading Button, Touch, app overrides | 15054 | 4160 |
| Open Dialog, Swap and DatePicker with Calendar | 15034 | 5209 |
| Button with a copied Login block | 15071 | 5640 |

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

## Compact merge experiment

The post-M231.4 Button copy still puts 111300 of its 130274 UI bytes in
the generated table. Test a single change to the 861 static utilities and
523 arbitrary property names. Keep reversed names sorted, concatenate
each dictionary and replace each pointer and length with two `u16` byte
offsets alongside the existing `u16` slot-set ID. Compute offsets once at
compile time. Validate the size bound during generation. Keep the lookup
allocation-free and logarithmic. Preserve unknown tokens, variant and
importance checks, partial overlap, and all functional-root logic.

Interleaving the two offsets and set ID cut 6315 raw WASM bytes for Button
but added 754 bytes after gzip. A separate compression check on the two
dictionaries alone measured 13953 gzip bytes interleaved and 10804 with
one shared boundary per adjacent pair and separate columns. The second
run used that layout in both release bundles.

Keep the separate columns. On the same toolchain as `61b60b6f` the two
Button consumers each kept 46870 raw JS bytes (12763 after gzip). The
six copied UI files fell from 130274 to 123726 bytes, including a table
of 104355 bytes. The scoped and copy CSS sizes stayed unchanged.

| Button consumer | WASM raw before | WASM raw after | WASM + JS gzip before | WASM + JS gzip after | Saved gzip bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Crate | 473269 | 464229 | 213397 | 210833 | 2564 |
| Source copy | 472290 | 463322 | 212528 | 210143 | 2385 |

Repeat variation was zero. Enabling all features added 54 gzip bytes to
Button. Rendering Swap or Dialog added 2420 or 30693 bytes. The clickable
Button still costs 35281 gzip bytes over its clickable native control.
The experiment supports keeping component features and limiting Tailwind
scans. It does not establish that the entire Button cost is avoidable.

All 1384 names round-tripped. `npm run verify:class-merge` found zero
false removals, lost classifiable overrides or dropped user tokens across
1044 component and 7854 user utilities. Chrome agreed on 43062 longhand
decisions. The existing 366 unclassified override cases remain outside the
guarantee in [RFC 0076](0076-user-class-overrides.md). The helper pair in
existing copies must stay together. Update both from the same CLI version.

## Decision tests

- Compare full and scoped CSS using the same fixture and toolchain. Require a
  smaller Button stylesheet, identical computed styles for reachable states,
  missing unrelated selectors and preserved app overrides. Cover Button,
  loading, Touch, Dialog open, DatePicker with Calendar, Swap and a block.
  Remove a used helper to turn the test red. Include default, feature change,
  upgrade, mixed mode, offline, nested workspace and moved checkout tests.
- Record release sizes and cold/warm build times separately. Change one thing
  per comparison. `npm run verify:delivery` compares paired
  builds, flags an intentionally retained unrelated component, and accepts
  an unused feature with only measured build noise. Establish noise by repeat
  builds before setting a numeric regression limit.
- Try a more compact generated merge table first. Keep it only if it shrinks
  both copied bytes and reachable release bytes beyond measured noise while
  `npm run verify:class-merge`, `npm run verify:class-merge-table`, parity,
  SSR and class override browser tests pass. Otherwise record the result and
  keep the implementation. Revisit packaging only if the delivery comparison
  shows unrelated retained code or a reproducible build cost.
