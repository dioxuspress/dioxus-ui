# RFC 0142: Data Table source copies

- Baseline `7e153a8d`, Dioxus 0.7.10 and published CLI 0.11.0
- Work tracked in [M287](../../TODOs.md#m287-data-table-source-copies)

## Default copy

The [source survey](../roadmap.md#next-candidate-for-m287) found
63,251 bytes of avoidable Rust source in a clean Data Table install.
Only Data Table declares sibling components it never imports across
the 102 component templates. The crate already builds with just
`features = ["data-table"]` and defaults off.

Keep the existing resolver. Follow [RFC 0074](0074-helper-templates.md)
and compare dependencies against `super::` imports in both directions
for helpers and components. Blocks have separate imports and tests.
Make `utils` the only direct dependency. Check a fresh app with just
Dioxus and verify that `dxui doctor` accepts it. Request the four
optional components explicitly to recover the previous set. Check
that adding Data Table again preserves edits, module declarations
and the script dependency diagnostics for existing copies.

## Compatibility

Keep the site's example manifest usable with the CLI in the install
guide. For the 0.11 line, `dxui add data-table button` can still copy
`script.rs` via Command and Checkbox. The published CLI's output fails
to build without its direct dependencies. Keep the compatibility rule
in the site recipe only. Verify the local copy independently with
just Dioxus and keep Checkbox and Input explicit in the Users example.
Recheck when the guide moves past 0.11 by running both clipboard
installs against the new minimum supported CLI.

## Isolated installs

Allow the existing source installer check to select component and
block names alongside demo names. Check selected roots separately
on native and Wasm so that other components cannot supply a missing
dependency. Keep the unfiltered sweep and the Web runner's supported
screens unchanged. Verify Data Table, Dashboard and Files, run both
example installation modes, compare scoped and copied Tailwind output,
and exercise the published recipes from optimized Pages. Measure
generated Rust and compressed CSS separately.

## Registry and upgrade results

Run `cargo test -p dioxus-shadcn-cli --test registry` and
`cargo test -p dioxus-shadcn-cli --test setup data_table_copies`.
Before the change the first reported an unused Table dependency
and the second found 16 files. Both now pass. The test also edits
the four optional components. A targeted `dxui add data-table --overwrite`
keeps those edits. `dxui diff data-table` passes and the unfiltered
diff still reports them.

With Dioxus 0.7.10 and edition 2021, run `dxui init --copy` followed
by `dxui add data-table`. Include the generated UI module and run
`cargo check --offline` with and without `--target wasm32-unknown-unknown`,
then `dxui doctor`. All three passed. The five files total 126,520
bytes. The shared class merge table accounts for 104,355 of them.
Keep override behavior under the [delivery criteria](0088-selective-delivery.md#decision-tests).

Adding Table, Pagination, Checkbox and Command restores all 16 files
and 189,771 bytes. The doctor then reports all three missing script
dependencies. Adding them makes both builds and the doctor pass.
For an upgrade, copy with CLI 0.11.0, edit Checkbox, then run the
development CLI's default add again. A recursive diff showed no
changes. Those retained sources use let chains in the merge helper
and Pagination. Edition 2021 failed with six errors. Both targets
passed with edition 2024. The doctor checks wiring and dependencies,
so always compile the result.

After narrowing the registry, `npm run verify:site-catalog` failed
until the site kept the 0.11 script dependencies. Of 182 examples
only `data_table_states` needs the compatibility rule. Pointing the
builder at a temporary 0.12 workspace version removed that difference.

## Delivery measurements

Use the same local templates for both sets. For the previous set
add `table pagination checkbox command` to each demo command.
Compile the two Chinese Touch examples from the site with Tailwind v4.
The table shows bytes after gzip level 9.

| Example | Broad crate | Scoped crate | Previous copy set | New copy set |
| --- | ---: | ---: | ---: | ---: |
| Users | 19,039 | 5,353 | 6,178 | 5,303 |
| Releases | 19,085 | 5,396 | 6,785 | 5,321 |

Compare computed styles and geometry for 35 and 33 elements respectively
in Chromium. All four scans matched at 206 px with double text and at
700 px with regular text, in both directions with forced colors on and
off. Omitting `data_table.rs` from the scoped scan changed both layouts.

Separately build the Releases Web entry without the stylesheet link,
with `opt-level = "z"`, LTO and one codegen unit as in
`scripts/delivery-verify.mjs`. Use Rust 1.101.0, wasm-bindgen 0.2.129,
wasm-opt 134 and esbuild 0.25.9. Rewriting the entry and relinking
gave identical byte counts on the second run.

| Source set and manifest | UI files | Rust bytes | Wasm + JS gzip |
| --- | ---: | ---: | ---: |
| Previous set, site manifest | 17 | 197,235 | 225,691 |
| New set, site manifest | 7 | 136,337 | 225,687 |
| New set, only Dioxus | 7 | 136,337 | 225,680 |

The measurable benefits are fewer files to own and less CSS to load.
The Web code changed by only four bytes with the same manifest.

## Installation page reflow

At 320 px with 200% root text, `src/components/ui` extended past
the viewport. The English guide measured 348 px in Chrome 159 and
356 px in WebKit 26.5. Allow long words to wrap in the guide.
Keep code blocks scrollable and check the guide alongside component
pages in `npm run verify:site -- --pr`.

One Chromium 149 navigation run also reported a 322 px Slider page.
Repeat the [earlier zoom sequence](0141-accordion-and-example-reflow.md#additional-widths-found-by-the-site-check)
and inspect the elements past the viewport. The keyboard reference
table extended into the margin. Allow breaks inside long words in
component references and check their width separately at 200%.

## Isolated results

The focused command used to reject `data-table` as an unknown example.

```bash
npm run verify:example-installs -- --copy data-table dashboard files data_table_users data_table_states
```

It now checks five separate apps on native and Wasm, each with its
own Cargo manifest and a doctor check. The same comparison of the
previous and new copy sets includes both `src/blocks` and
`src/components/ui` for each block.

| Block | Previous files | New files | Previous Rust bytes | New Rust bytes |
| --- | ---: | ---: | ---: | ---: |
| Dashboard | 26 | 21 | 280,869 | 232,531 |
| Files | 29 | 25 | 270,067 | 239,232 |

Both demo names passed `--run` in crate and copy modes. Users also
passed `--copy --run --customize`. Run `--copy --run dashboard`
for the independent Dashboard. The Files check covers compilation.
The Web runner accepts Dashboard and Landing as block names.

Using CLI and crate 0.11.0 with site clipboard content, all eight apps
(two languages, two demos, two modes) ran under strict CSP in Chromium
and WebKit. The optimized site suite passed 117 routes, 182 examples
and 33 presets on seven pages. After the additional reflow changes,
the guide and Data Table both measured 320 px in Chrome and WebKit.
The 200% reference check passed in both languages after the zoom
sequence in Chromium.

## Web feature follow-up

While checking the block runner, `--copy --run dashboard landing`
passed Dashboard and stopped on two unsupported let chains in
`avatar.rs`. The Wasm target alone does not activate the Dioxus
`web!` macro body. Reproduce with `--features dioxus/web` on the
edition 2021 fixture and in named source installs. Keep the normal
Wasm build and exercise the enabled Web code as well. Replace the
chain with early exits in the styled crate and template. Keep the
hydration marker and source checks. Exercise failed images, recovery,
the Landing screen and SSR hydration.

## Web feature results

With the old Avatar template, the edition 2021 fixture passed its
plain Wasm check and failed with two let chain errors when Web was
enabled. The focused `--copy avatar landing` check exposed the same
failure. The updated handler keeps the image mounted, returning early
when there is no Web element or hydration marker. It still reselects
an existing source once on hydration.

The aggregate fixture now passes host, plain Wasm and Web checks.
Both focused commands in the [installation checks](../quality-gates.md#isolated-site-examples)
passed, including the five Data Table consumers. The Landing,
Dashboard and Avatar copies also ran under strict CSP. The fullstack
fixture exercised an error before hydration, a good replacement and
another failure. All 59 strict CSP fixtures passed. These checks
cover Web and native compilation. They do not exercise a device WebView.
