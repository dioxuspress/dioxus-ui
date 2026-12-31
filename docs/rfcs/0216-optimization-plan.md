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
