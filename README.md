# dioxus-shadcn

**English** · [简体中文](README.zh-CN.md)

`dioxus-shadcn` is a shadcn/ui-style component library for Dioxus 0.7:

- headless primitives for behavior, accessibility, state, and composition
- Tailwind CSS styled components as the default visual layer
- a CLI that copies component source into user projects
- a packaged crate for users who prefer dependency-based usage

It ships 102 components, the `dxui` CLI, and a
[component site](https://ui.dioxuspress.dev/). Version 0.13.0 is
on crates.io as [`dioxus-shadcn`](https://crates.io/crates/dioxus-shadcn) and
[`dioxus-shadcn-cli`](https://crates.io/crates/dioxus-shadcn-cli). For
commercial Arc-grade OKLCH skins, SaaS blocks, and complete Web + Desktop
application screens layered directly on top of unmodified `dioxus-shadcn`, see
[DxCraft](https://dxcraft.dev/).

## Product Direction

The library is not a pure Tailwind component package. Its shape is:

```text
Dioxus headless/primitive logic layer
+ Tailwind default style layer
+ CLI component source generator
```

This gives users two workflows:

1. Add source code into an app and customize it freely.
2. Depend on a crate and enable only the component features they need.

Both workflows use the same component API. Source copy suits apps that want to
edit components; the crate suits apps that want updates through Cargo.

## Repository Layout

```text
dioxus-ui/
├─ crates/
│  ├─ dioxus-shadcn-core/     # shared types, class merging, theme tokens
│  ├─ dioxus-shadcn-primitives/   # unstyled logic components
│  ├─ dioxus-shadcn/          # styled public components
│  └─ dioxus-shadcn-cli/      # dxui init / add / list
│     ├─ registry/            # component metadata embedded in the CLI
│     └─ templates/           # source templates copied by the CLI
├─ examples/
│  ├─ preview-states/         # preview fixtures shared by the demos
│  ├─ web-demo/
│  ├─ desktop-demo/
│  ├─ mobile-demo/
│  ├─ runtime-web-verification/
│  └─ runtime-desktop-verification/
├─ site/                      # component site (dx serve --package dioxus-ui-site)
└─ docs/
   └─ rfcs/
```

The published crates show [crates/README.md](crates/README.md) on crates.io;
it is the short guide for using them. This README documents development.

Example run commands are documented in [examples/README.md](examples/README.md).

## Usage

For a runnable example, open [Dialog](https://ui.dioxuspress.dev/components/dialog/),
choose **Crate** or **Source copy**, then expand **Dependencies** under
the form. Copy the setup, the Code tab and the Web entry point for that
example. Its button, input and label are optional for a bare Dialog.
The Chinese Web entry uses
`DialogFormDemo { zh: true }`. Omit `zh` to use English.

### Source-Copy Mode

```bash
cargo install dioxus-shadcn-cli --version "0.13.0" --locked

dxui init
dxui add button dialog input
```

Source copied by `dxui` 0.11.0 uses Rust 2024 let chains. Check that
the app's `Cargo.toml` uses `edition = "2024"`. Fresh 0.13 CLI
copies also compile with edition 2021. Running `dxui add` again keeps
the old syntax in existing files.

The CLI supports two explicit choices. `dxui init --copy` creates
local modules offline, even before Cargo can resolve the project.
`dxui init --crate` requires the app's dependency and refreshes its
Tailwind scan without creating empty modules. Both keep existing copies.
Use `dxui init` for automatic detection.

For smaller Tailwind builds, run `cargo fetch` and then
`dxui init --crate --scoped`. CLI 0.13 reads the locked dependency graph
offline. Repeat both steps after changing features.
See [scoped scanning](crates/README.md#scoped-scanning) for refresh and
migration steps.

Run `dxui doctor` to check the mode, resolved
features, copied modules and scan without editing the project. It needs
a current Cargo lockfile and cached dependencies.

When updating a source copy from 0.11.0, [update the two class merge
helpers together](crates/README.md#check-a-project).

`dxui add` keeps existing component files by default and reports each file
as written, unchanged, or kept because it differs from the template. Use
`dxui add button --overwrite` when you intentionally want to replace a
previously generated component file. `dxui diff button` prints a unified diff
from your copies to the current templates and exits with status 1 while any
copy differs or is missing, so CI can check that copies are current. Without
names, `dxui diff` checks every component and block declared in
`src/components/ui/mod.rs` and `src/blocks/mod.rs`, which shows what a new
CLI version changed in your copies.

Expected output in a Dioxus app:

```text
src/components/ui/mod.rs
src/components/ui/button.rs
src/components/ui/class_merge.rs
src/components/ui/class_merge_table.rs
src/components/ui/default_attribute.rs
src/components/ui/density.rs
src/components/ui/dialog.rs
src/components/ui/dialog_labels.rs
src/components/ui/element_id.rs
src/components/ui/input.rs
src/components/ui/modal_focus.rs
src/components/ui/overlay.rs
src/components/ui/overlay_root.rs
src/components/ui/root_state.rs
src/components/ui/script.rs
src/components/ui/utils.rs
assets/dioxus-shadcn.css
```

Every component uses `utils.rs`; Dialog also brings the helpers it uses,
each in its own file ([RFC 0074](docs/rfcs/0074-helper-templates.md)).
Components with a page script, such as Dialog, menus, Tabs, and Slider, copy
`script.rs`, which runs the script without eval on the web
([Content Security Policy](#content-security-policy)) and needs these crates
in the app's `Cargo.toml`; `dxui add` prints the lines the app lacks:

```toml
[dependencies]
serde = "1"

[target.'cfg(target_arch = "wasm32")'.dependencies]
serde_json = "1"
wasm-bindgen = "0.2"
```

For Tailwind CSS v4, `assets/dioxus-shadcn.css` should be an input stylesheet, not
a precompiled full Tailwind output:

```css
@import "tailwindcss";

@custom-variant dark (&:is(.dark *));

:root {
  --background: oklch(1 0 0);
  --foreground: oklch(0.141 0.005 285.823);
  --primary: oklch(0.21 0.006 285.885);
  --primary-foreground: oklch(0.985 0 0);
  /* ...the rest of the token set */
}

.dark {
  color-scheme: dark;
  --background: oklch(0.141 0.005 285.823);
  /* ... */
}

@theme inline {
  --color-background: var(--background);
  --color-primary: var(--primary);
  /* ... */
}
```

The user's Dioxus app build should produce the final CSS after scanning the app
source and generated component files.

The stylesheet defines the shadcn/ui semantic color tokens in the shadcn/ui
v4 layout ([RFC 0051](docs/rfcs/0051-semantic-color-tokens.md)):
`--background`, `--foreground`, `--card`, `--popover`, `--primary`,
`--secondary`, `--muted`, `--accent`, `--destructive`, each with a
`-foreground` pair where text sits on it, plus `--border`, `--input`,
`--ring`, `--chart-1` to `--chart-5`, the `--sidebar-*` group, and
`--radius`. On top of shadcn/ui it adds `--destructive-foreground` and the
`--success`, `--warning`, and `--info` status colors with their
`-foreground` pairs. `@theme inline` turns
each token into a Tailwind color, so `bg-primary` and `text-muted-foreground`
work in app code too. To rebrand, redefine a token in `:root` and `.dark`,
for example a blue `--primary` and `--ring`. Component classes use only the
tokens, plus `bg-black/50` for modal overlays.

The generated stylesheet also holds an opt-in dark theme. Add the `dark` class
to the app's top-level element to turn it on:

```rust
div { class: "dark min-h-screen bg-background text-foreground", App {} }
```

`.dark` redefines only the tokens, so your own palette classes, such as
`bg-white` or `text-zinc-600`, keep their colors there; use the token classes
for app surfaces that should follow the theme. The
`@custom-variant` line makes an app's own `dark:` utilities follow the same
class. To follow the system preference instead, wrap the `.dark` blocks in
`@media (prefers-color-scheme: dark)` and change their selector to `:root`.
The Web, Desktop, and Mobile previews have a "Dark theme" toggle in their
header that shows the components under the block.

For other palettes, `dxui theme add <name>...` appends theme presets ported
from daisyUI, and `dxui theme list` prints all 33 with their color scheme
([RFC 0057](docs/rfcs/0057-theme-presets.md)). A preset is one
`[data-theme="<name>"]` rule, so setting the attribute themes that element's
subtree, and dark presets set `color-scheme: dark` without the `dark` class:

```rust
div { "data-theme": "nord", class: "min-h-screen bg-background text-foreground", App {} }
```

Crate-mode apps get the same stylesheet by running `dxui init`, which writes
only `assets/dioxus-shadcn.css` (and skips creating `src/components/ui/mod.rs`
when `dioxus-shadcn` is already a Cargo dependency; `dxui add` still creates
it on demand). In an app that depends on the crate it also writes an `@source`
line for the crate's source after the import, from `cargo metadata`, since
Tailwind generates only the classes it finds in scanned files; rerun it after
upgrading the crate (see [crates/README.md](crates/README.md#depend-on-the-crate)).
The token blocks in `examples/web-demo/assets/preview.css`, after its
repository-relative `@source` lines, match the generated stylesheet;
`npm run verify:css-inputs` checks that.

#### Raised surfaces

Use the matching 0.13 crate or copies and the current `dxui init`
stylesheet. Put the switch on a wrapper inside the theme you want.

```rust
div { "data-dxui-surface": "raised",
  Card { class: "grid gap-4 p-6",
    Input { "aria-label": "Team", value: "Design" }
    Button { "Save" }
  }
}
```

Button, Badge, Card, Input, Switch, Dialog, Textarea, NativeSelect, Select
and Combobox share this scope. It also styles [popup and modal panels](docs/rfcs/0094-overlay-appearance-and-motion.md#m238),
including menus, pickers, Drawer and Sheet. Remove the attribute to
restore the original finish. Existing stylesheets keep their
defaults. In the raised scope, `UiDensity::Compact` uses 32 px for medium
buttons, icon buttons and single-line fields, including selection triggers.
Touch buttons are at least 48 px square.
To try the new look, copy the `Optional raised surfaces` block
from [the current input](examples/web-demo/assets/preview.css) into your
Tailwind input, refresh any copied components and rebuild CSS. `dxui init`
preserves existing token edits. See [RFC 0089](docs/rfcs/0089-control-behavior-and-visual-design.md).

#### Motion preferences

Button, Switch, Dialog, AlertDialog, Drawer, Sheet, TextRotate, Swap, Carousel, Hover3D, Skeleton,
Spinner, Loading and Sonner honor system reduced motion. To stop their
effects in one section, set `data-dxui-motion="off"` on an ancestor.
Status labels, keyboard actions and the app's clock remain available.
Rebuild Tailwind after updating crate or copy sources. Refresh
`modal_focus.rs` with copied dialogs. See [RFC 0090](docs/rfcs/0090-motion-and-lifecycle.md)
for timing variables, a copyable fade and measured cost.

### Crate Mode

```toml
[dependencies]
dioxus-shadcn = { version = "0.13", default-features = false, features = ["button", "input", "dialog"] }
```

```rust
use dioxus_shadcn::{Button, DialogContent, DialogTitle, Input};
```

### Claude Code Plugin

An official, maintainer-owned Claude Code plugin is bundled in this repository
under `plugins/dioxus-ui/` and exposed through `.claude-plugin/marketplace.json`.
It guides Claude Code through inspecting your installed `dioxus-shadcn` / `dxui`
version and mode, selecting components and blocks, configuring Cargo features or
non-destructive `dxui` commands, and customizing Tailwind CSS v4 themes.

```bash
claude plugin marketplace add dioxuspress/dioxus-ui
claude plugin install dioxus-ui@dioxuspress --scope user
```

See [plugins/dioxus-ui/README.md](plugins/dioxus-ui/README.md) for `user` /
`project` / `local` scopes, macOS / Linux / Windows instructions, updates,
uninstall, and release-version alignment.

## Compatibility

The crates need Rust 1.88 or newer (`rust-version`). Before 1.0, a minor
release may break the API, with a Migration note in the changelog. From 1.0,
1.x keeps the crate API, the templates, and the `dxui` commands; a new Dioxus
line comes in a new major version. See
[Compatibility](docs/release.md#compatibility).

## Content Security Policy

On the web the components run their page scripts as wasm-bindgen snippets
served from the app's origin, never by evaluating a string, so they work
under

```text
script-src 'self' 'wasm-unsafe-eval'
```

([RFC 0080](docs/rfcs/0080-page-scripts-without-eval.md));
`npm run verify:csp` checks each release against that policy. What else a
page needs comes from the app and Dioxus:

- `theme_init_script` returns an inline script; allow it by its hash or a
  nonce.
- `document::eval` and `document::Title` in app code go through eval in
  Dioxus 0.7 and need `'unsafe-eval'`. Set the page title with
  `[web.app] title` in `Dioxus.toml` instead.
- A fullstack server writes inline hydration scripts that change with every
  request and carry no nonce (Dioxus 0.7.10), so a fullstack page also needs
  `'unsafe-inline'` in `script-src`, or a proxy that adds a nonce.

## Security

What the components do with values an app passes from users or a server:

- Text and children render through Dioxus, which escapes them; no component
  sets `dangerous_inner_html`. Markup an app renders itself, such as a chat
  message's rich content, is the app's to sanitize.
- Props that take a link's URL (Breadcrumb, Dock, Hover Card, Menu,
  Navigation Menu, Pagination, and Sidebar links) keep relative URLs,
  fragments, and `http`, `https`, `mailto`, and `tel`, and render no `href`
  for any other scheme, such as `javascript:`. An `href` passed as a raw
  attribute through `..attributes` is not checked.
- The theme controller and `theme_init_script` apply a stored theme only
  when it is a theme name (letters, digits, `-`, and `_`), and
  `theme_init_script` escapes its storage key.
- Page scripts never evaluate strings on the web, so the components need no
  `'unsafe-eval'` ([Content Security Policy](#content-security-policy)).
- `Button` keeps the native `submit` type inside a form, as an HTML button
  does; pass `r#type: "button"` for one that should not submit.
- `dxui` writes only inside the app's root and refuses a path through a
  symbolic link.

## Component Scope

The 83 components are listed in
[docs/components/catalog.md](docs/components/catalog.md) and by `dxui list`.
Known pre-1.0 limitations are in
[docs/release.md](docs/release.md#known-pre-10-limitations).

## Tailwind Rule

Tailwind class names must appear as complete source tokens. Runtime selection is
allowed, but runtime class construction is not.

Use this:

```rust
match variant {
  ButtonVariant::Primary => "bg-primary text-primary-foreground hover:bg-primary/90",
  ButtonVariant::Secondary => "bg-secondary text-secondary-foreground hover:bg-secondary/80",
}
```

Avoid this:

```rust
format!("bg-{}-500", color)
```

## Component Site

On the component site, open **Theming** to compare the 33 presets
on one editable form. Try the draft in a bottom Drawer or a side Sheet.
Choose corners, density, finish and motion, then copy the theme command and
Rust component for your installation mode. Turn off **Raised** and
**Reduce motion** for 0.11.0. [RFC 0093](docs/rfcs/0093-raised-fields-and-theme-preview.md)
describes the component versions and browser checks.

`site/` is a Dioxus Web app that browses the catalog in the manner of the
shadcn/ui site: a sidebar grouped by category, a page per component with its
install commands and live examples (each with a Preview and a Code tab
showing the file that runs), installation and theming guides, a dark
theme toggle, and a menu of the theme presets
([RFC 0052](docs/rfcs/0052-component-site.md),
[RFC 0057](docs/rfcs/0057-theme-presets.md)). To add an
example, put a file under `site/src/examples/` with a component named after
it, such as `CalendarMonthDemo` in `calendar_month.rs`, and list it in `site/src/examples/mod.rs`. Run it locally with:

```bash
dx serve --package dioxus-ui-site
```

After changing classes the site uses, run `npm run css:site`; after changing
the registry, catalog, or theme presets, run `npm run site:catalog`. The release gate fails
when either generated file is stale, and `npm run verify:site` checks every
route in a browser.

On each push to `main`, `.github/workflows/pages.yml` builds and checks
the site for <https://ui.dioxuspress.dev/>. `npm run site:pages` writes
a static introduction for each route and a separate `404.html`.

## Documentation

- [Design Overview](docs/design.md)
- [Roadmap](docs/roadmap.md)
- [Workspace Specification](docs/workspace.md)
- [Component API Specification](docs/component-api.md)
- [Release and Package Strategy](docs/release.md)
- [Internal Trial Developer Guide](docs/internal-trial-developer-guide.md)
- [Release Gate Failure Triage Runbook](docs/release-gate-failure-triage-runbook.md)
- [Quality Gates](docs/quality-gates.md)
- [CI Browser Smoke Guide](docs/ci-browser-smoke.md)
- [CI Browser Workflow Template](docs/ci-browser-workflow-template.md)
- [Component Catalog](docs/components/README.md)
- [Documentation Site Plan](docs/site.md)
- [TODO Plan](TODOs.md)
- [RFC 0001: Project Architecture](docs/rfcs/0001-project-architecture.md)
- [RFC 0002: CLI Registry and Code Generation](docs/rfcs/0002-cli-registry-and-code-generation.md)
- [RFC 0003: Tailwind Styling Contract](docs/rfcs/0003-tailwind-styling-contract.md)
- [RFC 0004: Benchmark and CSS Output Strategy](docs/rfcs/0004-benchmark-and-css-output.md)
- [RFC 0005: Modules and Platform Profiles](docs/rfcs/0005-modules-and-platform-profiles.md)
- [RFC 0006: Focus and Portal Primitives](docs/rfcs/0006-focus-and-portal-primitives.md)
- [RFC 0007: Keyboard Navigation Primitives](docs/rfcs/0007-keyboard-navigation-primitives.md)
- [RFC 0008: Overlay Positioning and Portals](docs/rfcs/0008-overlay-positioning-and-portals.md)
- [RFC 0009: CI Browser Workflow Activation](docs/rfcs/0009-ci-browser-workflow-activation.md)
- [RFC 0010: Overlay Interaction Behavior](docs/rfcs/0010-overlay-interaction-behavior.md)
- [RFC 0011: Toast Timer and Live Region](docs/rfcs/0011-toast-timer-and-live-region.md)
- [RFC 0012: Listbox Overlay Behavior](docs/rfcs/0012-listbox-overlay-behavior.md)
- [RFC 0013: Date Picker and Calendar Keyboard Behavior](docs/rfcs/0013-date-picker-calendar-keyboard.md)
- [RFC 0014: Menu Keyboard Behavior](docs/rfcs/0014-menu-keyboard-behavior.md)
- [RFC 0015: Menubar Keyboard Behavior](docs/rfcs/0015-menubar-keyboard-behavior.md)
- [RFC 0016: Navigation Menu Interaction Behavior](docs/rfcs/0016-navigation-menu-interaction.md)
- [RFC 0017: Desktop Interaction Verification](docs/rfcs/0017-desktop-interaction-verification.md)
- [RFC 0018: Mobile Interaction Verification](docs/rfcs/0018-mobile-interaction-verification.md)
- [RFC 0019: Roving Group Interaction](docs/rfcs/0019-roving-group-interaction.md)
- [RFC 0020: Android Interaction Verification](docs/rfcs/0020-android-interaction-verification.md)
- [RFC 0021: Accordion Interaction](docs/rfcs/0021-accordion-interaction.md)
- [RFC 0022: Tooltip Hover And Focus Opening](docs/rfcs/0022-tooltip-hover-and-focus-opening.md)
- [RFC 0023: Hover Card Hover And Focus Opening](docs/rfcs/0023-hover-card-hover-and-focus-opening.md)
- [RFC 0024: Command Keyboard And Filtering](docs/rfcs/0024-command-keyboard-and-filtering.md)
- [RFC 0025: Right-To-Left Arrow Mirroring](docs/rfcs/0025-right-to-left-arrow-mirroring.md)
- [RFC 0026: Tabs Manual Activation And Vertical Orientation](docs/rfcs/0026-tabs-manual-activation-and-vertical-orientation.md)
- [RFC 0027: Combobox And Command Result Announcements](docs/rfcs/0027-combobox-and-command-result-announcements.md)
- [RFC 0028: Switch And Checkbox Change Events](docs/rfcs/0028-switch-and-checkbox-change-events.md)
- [RFC 0029: Button, Toggle, Input, And Textarea Events](docs/rfcs/0029-button-toggle-input-and-textarea-events.md)
- [RFC 0030: Slider Keyboard And Pointer Input](docs/rfcs/0030-slider-keyboard-and-pointer-input.md)
- [RFC 0031: Collapsible And Native Select Events](docs/rfcs/0031-collapsible-and-native-select-events.md)
- [RFC 0032: Input OTP Value Changes](docs/rfcs/0032-input-otp-value-changes.md)
- [RFC 0033: Pagination Page Changes](docs/rfcs/0033-pagination-page-changes.md)
- [RFC 0034: Carousel Slide Changes](docs/rfcs/0034-carousel-slide-changes.md)
- [RFC 0035: Control Label Overrides](docs/rfcs/0035-control-label-overrides.md)
- [RFC 0036: Resizable Handle Input](docs/rfcs/0036-resizable-handle-input.md)
- [RFC 0037: Sidebar Toggle And Items](docs/rfcs/0037-sidebar-toggle-and-items.md)
- [RFC 0038: Form Control Naming](docs/rfcs/0038-form-control-naming.md)
- [RFC 0039: Dialog Names](docs/rfcs/0039-dialog-names.md)
- [RFC 0040: Composite Widget Names](docs/rfcs/0040-composite-widget-names.md)
- [RFC 0041: Checkbox Indeterminate State](docs/rfcs/0041-checkbox-indeterminate-state.md)
- [RFC 0042: Slider Thumb Position And Vertical Orientation](docs/rfcs/0042-slider-thumb-position-and-vertical-orientation.md)
- [RFC 0043: Compiled Tailwind Browser Checks](docs/rfcs/0043-compiled-tailwind-browser-checks.md)
- [RFC 0044: Tailwind Utility Conflicts](docs/rfcs/0044-tailwind-utility-conflicts.md)
- [RFC 0045: Drawn Checkbox](docs/rfcs/0045-drawn-checkbox.md)
- [RFC 0046: Listbox Width Follows Trigger](docs/rfcs/0046-listbox-width-follows-trigger.md)
- [RFC 0047: Opt-in Dark Theme](docs/rfcs/0047-opt-in-dark-theme.md)
- [RFC 0048: Phone-width Preview Layout](docs/rfcs/0048-phone-width-preview-layout.md)
- [RFC 0049: Compiled Preview Stylesheet](docs/rfcs/0049-compiled-preview-stylesheet.md)
- [RFC 0050: Preview Theme Toggle](docs/rfcs/0050-preview-theme-toggle.md)
- [RFC 0051: Semantic Color Tokens](docs/rfcs/0051-semantic-color-tokens.md)
- [RFC 0052: Component Site](docs/rfcs/0052-component-site.md)
- [RFC 0053: Interactive Part Callbacks](docs/rfcs/0053-interactive-part-callbacks.md)
- [RFC 0054: Automated Accessibility Audit](docs/rfcs/0054-automated-accessibility-audit.md)
- [RFC 0055: Open State Accessibility Audit](docs/rfcs/0055-open-state-accessibility-audit.md)
- [RFC 0056: Published Crate Names](docs/rfcs/0056-published-crate-names.md)
- [RFC 0057: Theme Presets](docs/rfcs/0057-theme-presets.md)
- [RFC 0058: Status Variants](docs/rfcs/0058-status-variants.md)
- [RFC 0059: Display Components](docs/rfcs/0059-display-components.md)
- [RFC 0060: Input Components](docs/rfcs/0060-input-components.md)
- [RFC 0061: Mobile Navigation](docs/rfcs/0061-mobile-navigation.md)
- [RFC 0062: Multi-Select](docs/rfcs/0062-multi-select.md)
- [RFC 0063: Navigation Menu Submenus](docs/rfcs/0063-navigation-menu-submenus.md)
- [RFC 0064: Typed Date Input](docs/rfcs/0064-typed-date-input.md)
- [RFC 0065: Pie and Donut Charts](docs/rfcs/0065-pie-and-donut-charts.md)
- [RFC 0066: Template Parity](docs/rfcs/0066-template-parity.md)
- [RFC 0067: Menu Submenus](docs/rfcs/0067-menu-submenus.md)
- [RFC 0068: Modal Scroll Lock](docs/rfcs/0068-modal-scroll-lock.md)
- [RFC 0069: Off-Canvas Sidebar and Shortcut](docs/rfcs/0069-off-canvas-sidebar.md)
- [RFC 0070: Range Slider](docs/rfcs/0070-range-slider.md)
- [RFC 0071: Theme Controller](docs/rfcs/0071-theme-controller.md)
- [RFC 0072: Menu and Mockup](docs/rfcs/0072-menu-and-mockup.md)
- [RFC 0073: Blocks](docs/rfcs/0073-blocks.md)
- [RFC 0074: Helper Templates](docs/rfcs/0074-helper-templates.md)
- [RFC 0075: Render-Scoped Element Ids](docs/rfcs/0075-render-scoped-element-ids.md)
- [RFC 0076: User Class Overrides](docs/rfcs/0076-user-class-overrides.md)
- [RFC 0077: Component-Owned State](docs/rfcs/0077-component-owned-state.md)
- [RFC 0078: Touch Density](docs/rfcs/0078-touch-density.md)
- [RFC 0079: Public Surface](docs/rfcs/0079-public-surface.md)
- [RFC 0080: Page Scripts Without Eval](docs/rfcs/0080-page-scripts-without-eval.md)
- [RFC 0081: Overlay and Listbox Fixes](docs/rfcs/0081-overlay-and-listbox-fixes.md)
- [RFC 0082: Blocks and Block-Driven Components](docs/rfcs/0082-blocks-and-block-driven-components.md)
- [RFC 0083: Desktop Workstation Ergonomics and Fixes](docs/rfcs/0083-desktop-workstation-ergonomics-and-fixes.md)
- [RFC 0084: Reader Workstation Ergonomics and Fixes](docs/rfcs/0084-reader-workstation-ergonomics-and-fixes.md)
- [RFC 0085: Canvas Workbench Overlay and Input Ergonomics](docs/rfcs/0085-canvas-workbench-overlay-and-input-ergonomics.md)
- [RFC 0086: Color Picker and Toolbar Workbench Primitives](docs/rfcs/0086-color-picker-and-toolbar-workbench-primitives.md)
- [RFC 0087: Installable Examples in Both Modes](docs/rfcs/0087-installable-examples.md)
- [RFC 0088: Selective Delivery and CLI Diagnostics](docs/rfcs/0088-selective-delivery.md)
- [RFC 0089: Control Behavior, Density and Visual Design](docs/rfcs/0089-control-behavior-and-visual-design.md)
- [RFC 0090: Motion and Component Lifecycle](docs/rfcs/0090-motion-and-lifecycle.md)
- [RFC 0091: Find, Try and Install on the Component Site](docs/rfcs/0091-component-site.md)
- [RFC 0092: A Visual Catalog for Dioxus Components](docs/rfcs/0092-site-showcase.md)
- [RFC 0093: Raised Fields and a Local Theme Preview](docs/rfcs/0093-raised-fields-and-theme-preview.md)
- [RFC 0094: Overlay Appearance and Motion](docs/rfcs/0094-overlay-appearance-and-motion.md)
- [RFC 0095: Bilingual Overlay Examples](docs/rfcs/0095-bilingual-overlay-examples.md)
- [RFC 0096: Bilingual Data Examples](docs/rfcs/0096-bilingual-data-examples.md)
- [RFC 0097: Bilingual Forms and Tabs](docs/rfcs/0097-bilingual-forms-and-tabs.md)
- [RFC 0098: Bilingual Fields](docs/rfcs/0098-bilingual-fields.md)
- [RFC 0099: Bilingual Choices](docs/rfcs/0099-bilingual-choices.md)
- [RFC 0100: Bilingual Carousel](docs/rfcs/0100-bilingual-carousel.md)
- [RFC 0101: Bilingual Calendar](docs/rfcs/0101-bilingual-calendar.md)
- [RFC 0102: Joined Controls](docs/rfcs/0102-joined-controls.md)
- [RFC 0103: Bilingual Button Examples](docs/rfcs/0103-bilingual-button.md)
- [RFC 0104: Bilingual Toggle Examples](docs/rfcs/0104-bilingual-toggle.md)
- [RFC 0105: Theme picker and canvas toolbar](docs/rfcs/0105-theme-picker-and-toolbar.md)
- [RFC 0106: Command input and install palette](docs/rfcs/0106-command-input-and-install-palette.md)
- [RFC 0107: Select and Menu](docs/rfcs/0107-select-and-menu.md)
- [RFC 0108: Combobox](docs/rfcs/0108-combobox.md)
- [RFC 0109: Dropdown](docs/rfcs/0109-dropdown.md)
- [RFC 0110: Menubar](docs/rfcs/0110-menubar.md)
- [RFC 0111: Context Menu](docs/rfcs/0111-context-menu.md)
- [RFC 0112: Popover](docs/rfcs/0112-popover.md)
- [RFC 0113: Hover Card](docs/rfcs/0113-hover-card.md)
- [RFC 0114: Tooltip](docs/rfcs/0114-tooltip.md)
- [RFC 0115: Breadcrumb](docs/rfcs/0115-breadcrumb.md)
- [RFC 0116: Rating](docs/rfcs/0116-rating.md)
- [RFC 0117: Tree](docs/rfcs/0117-tree.md)
- [RFC 0118: Skeleton](docs/rfcs/0118-skeleton.md)
- [RFC 0119: Steps](docs/rfcs/0119-steps.md)
- [RFC 0120: Wheel selection](docs/rfcs/0120-wheel-selection.md)
- [RFC 0121: Calendar reflow](docs/rfcs/0121-calendar-reflow.md)
- [RFC 0122: Chart labels and reflow](docs/rfcs/0122-charts.md)
- [RFC 0123: Color and number fields](docs/rfcs/0123-picker-fields.md)
- [RFC 0124: Stat layout and actions](docs/rfcs/0124-stat.md)
- [RFC 0125: Tabs reflow](docs/rfcs/0125-tabs.md)
- [RFC 0126: Hover 3D reflow and motion](docs/rfcs/0126-hover-3d.md)
- [RFC 0127: Scroll Area reflow and keyboard focus](docs/rfcs/0127-scroll-area.md)
- [RFC 0128: Timeline reflow](docs/rfcs/0128-timeline.md)
- [RFC 0129: Join reflow and site navigation](docs/rfcs/0129-join.md)
- [RFC 0130: Card reflow and contrast](docs/rfcs/0130-card.md)
- [RFC 0131: Button hover and narrow groups](docs/rfcs/0131-buttons.md)
- [RFC 0132: Tags Input composition and Touch targets](docs/rfcs/0132-tags-input.md)
- [RFC 0133: Pagination ranges and narrow layouts](docs/rfcs/0133-pagination.md)
- [RFC 0134: Separator visibility and narrow layouts](docs/rfcs/0134-separator.md)
- [RFC 0135: Switch visibility and narrow layouts](docs/rfcs/0135-switch.md)
- [RFC 0136: Aura spread and bilingual examples](docs/rfcs/0136-aura.md)
- [RFC 0137: Avatar fallback and Mask halves](docs/rfcs/0137-avatar-and-mask.md)
- [RFC 0138: Navigation Menu and Progress](docs/rfcs/0138-navigation-menu-and-progress.md)
- [RFC 0139: Item and Kbd reflow](docs/rfcs/0139-item-and-kbd.md)
- [RFC 0140: Swap and Text Rotate](docs/rfcs/0140-swap-and-text-rotate.md)
- [RFC 0141: Accordion and example reflow](docs/rfcs/0141-accordion-and-example-reflow.md)
- [RFC 0142: Data Table source copies](docs/rfcs/0142-data-table-source-copies.md)
- [RFC 0143: Countdown and Collapsible](docs/rfcs/0143-countdown-and-collapsible.md)
- [RFC 0144: Megamenu navigation](docs/rfcs/0144-megamenu-navigation.md)
- [RFC 0145: Carousel reflow](docs/rfcs/0145-carousel-reflow.md)
- [RFC 0146: Empty reflow](docs/rfcs/0146-empty-reflow.md)
- [RFC 0147: Navbar and Footer reflow](docs/rfcs/0147-navigation-reflow.md)
- [RFC 0148: Message and Bubble reflow](docs/rfcs/0148-message-reflow.md)
- [RFC 0149: Preview reflow](docs/rfcs/0149-preview-reflow.md)
- [RFC 0150: Button label reflow](docs/rfcs/0150-button-label-reflow.md)
- [RFC 0151: Sidebar preview reflow](docs/rfcs/0151-sidebar-preview-reflow.md)
- [RFC 0152: Hero and Dock preview reflow](docs/rfcs/0152-hero-dock-preview-reflow.md)
- [RFC 0153: Attachment preview reflow and focus](docs/rfcs/0153-attachment-preview-reflow.md)
- [RFC 0154: Chat attachment focus](docs/rfcs/0154-chat-attachment-focus.md)
- [RFC 0155: Marker and Indicator reflow](docs/rfcs/0155-marker-indicator-reflow.md)
- [RFC 0156: Badge labels and removable tags](docs/rfcs/0156-badge-tags.md)
- [RFC 0157: File selection and drop feedback](docs/rfcs/0157-file-input-examples.md)
- [RFC 0158: Alert examples and keyboard focus](docs/rfcs/0158-alert-examples.md)
- [RFC 0159: Toast targets and dismissal focus](docs/rfcs/0159-toast-targets-and-focus.md)
- [RFC 0160: Slider focus and endpoint spacing](docs/rfcs/0160-slider-focus-and-spacing.md)
- [RFC 0161: Status and loading examples](docs/rfcs/0161-status-and-loading-examples.md)
- [RFC 0162: Fab speed dial](docs/rfcs/0162-fab-speed-dial.md)
- [RFC 0163: Filter keyboard navigation and reset](docs/rfcs/0163-filter-keyboard-and-reset.md)
- [RFC 0164: Resizable handles and panel labels](docs/rfcs/0164-resizable-handles-and-labels.md)
- [RFC 0165: Diff divider and captions](docs/rfcs/0165-diff-divider-and-captions.md)
- [RFC 0166: Code Tabs visibility](docs/rfcs/0166-code-tabs-visibility.md)
- [RFC 0167: Message Scroller jump](docs/rfcs/0167-message-scroller-jump.md)
- [RFC 0168: Link contrast and destinations](docs/rfcs/0168-link-contrast.md)
- [RFC 0169: Hover Gallery selection](docs/rfcs/0169-hover-gallery-selection.md)
- [RFC 0170: Stack alignment](docs/rfcs/0170-stack-alignment.md)
- [RFC 0171: Direction example](docs/rfcs/0171-direction-example.md)
- [RFC 0172: Aspect Ratio example](docs/rfcs/0172-aspect-ratio-example.md)
- [RFC 0173: Choice controls in forced colors](docs/rfcs/0173-forced-colors-choice-controls.md)
- [RFC 0174: Optional primitives](docs/rfcs/0174-optional-primitives.md)
- [RFC 0175: Toolbar in forced colors](docs/rfcs/0175-toolbar-forced-colors.md)
- [RFC 0176: Checkbox in forced colors](docs/rfcs/0176-checkbox-forced-colors.md)
- [RFC 0177: Native fields in forced colors](docs/rfcs/0177-native-field-forced-colors.md)
- [RFC 0178: Select and Combobox in forced colors](docs/rfcs/0178-select-combobox-forced-colors.md)
- [RFC 0179: Select keys before the first frame](docs/rfcs/0179-select-opening-keys.md)
- [RFC 0180: Command in forced colors](docs/rfcs/0180-command-forced-colors.md)
- [RFC 0181: Input Group focus](docs/rfcs/0181-input-group-focus.md)
- [RFC 0182: Number Input focus](docs/rfcs/0182-number-input-focus.md)
- [RFC 0183: Color Picker focus and selection](docs/rfcs/0183-color-picker-focus.md)
- [RFC 0184: Alert Dialog focus and reachability](docs/rfcs/0184-alert-dialog-focus.md)
- [RFC 0185: Dialog close focus and layout](docs/rfcs/0185-dialog-close-focus.md)
- [RFC 0186: Sheet close focus and layout](docs/rfcs/0186-sheet-close-focus.md)
- [RFC 0187: Drawer close focus and layout](docs/rfcs/0187-drawer-close-focus.md)
- [RFC 0188: Toast action focus](docs/rfcs/0188-toast-action-focus.md)
- [RFC 0189: Sonner action focus](docs/rfcs/0189-sonner-action-focus.md)
- [RFC 0190: Attachment action focus](docs/rfcs/0190-attachment-action-focus.md)
- [RFC 0191: Dock item focus](docs/rfcs/0191-dock-item-focus.md)
- [RFC 0192: Stat group focus](docs/rfcs/0192-stat-group-focus.md)
- [RFC 0193: Rating contrast](docs/rfcs/0193-rating-contrast.md)
- [RFC 0194: Menu focus](docs/rfcs/0194-menu-focus.md)
- [RFC 0195: Sidebar focus](docs/rfcs/0195-sidebar-focus.md)
- [RFC 0196: Calendar focus](docs/rfcs/0196-calendar-focus.md)
- [RFC 0197: Date picker focus](docs/rfcs/0197-date-picker-focus.md)
- [RFC 0198: Picker reselection](docs/rfcs/0198-picker-reselection.md)
- [RFC 0199: Hover Card focus](docs/rfcs/0199-hover-card-focus.md)
- [RFC 0200: Breadcrumb link focus](docs/rfcs/0200-breadcrumb-link-focus.md)
- [RFC 0201: Example control focus](docs/rfcs/0201-example-control-focus.md)
- [RFC 0202: Context Menu button clearance](docs/rfcs/0202-context-menu-button-clearance.md)
- [RFC 0203: Example installation focus](docs/rfcs/0203-example-installation-focus.md)
- [RFC 0204: Example container focus](docs/rfcs/0204-example-container-focus.md)
- [RFC 0205: Text field focus](docs/rfcs/0205-text-field-focus.md)
- [RFC 0206: Text field visibility](docs/rfcs/0206-text-field-visibility.md)
- [RFC 0207: Selection field focus](docs/rfcs/0207-selection-field-focus.md)
- [RFC 0208: Command input focus](docs/rfcs/0208-command-input-focus.md)
- [RFC 0209: File and tag input focus](docs/rfcs/0209-file-and-tag-input-focus.md)
- [RFC 0210: Tag removal focus](docs/rfcs/0210-tag-removal-focus.md)
- [RFC 0211: Input OTP focus](docs/rfcs/0211-input-otp-focus.md)
- [RFC 0212: Input OTP selection](docs/rfcs/0212-input-otp-selection.md)
- [RFC 0213: Input OTP caret](docs/rfcs/0213-input-otp-caret.md)
- [RFC 0214: Input OTP filtered edits](docs/rfcs/0214-input-otp-filtered-edits.md)
- [RFC 0215: Input OTP pointer placement](docs/rfcs/0215-input-otp-pointer.md)
- [RFC 0216: Adoption and site improvements after 0.12.0](docs/rfcs/0216-optimization-plan.md)

## Verification Shortcuts

The repository includes `package.json` metadata for Node-based verification
aliases and opt-in browser smoke tests.

`.github/workflows/ci.yml` runs on GitHub Actions: rustfmt, Clippy, and the
default CI set on pull requests, and `npm run verify:release` on pushes to
`main`. The browser smoke workflow (`browser-smoke.yml`) stays inactive by
policy (RFC 0009).

Install JavaScript dependencies:

```bash
npm install
```

Run the default deterministic local gate:

```bash
npm run verify
```

This wraps preview/example smoke plus docs metadata checks. It does not run full
Rust workspace tests, browser automation that needs an installed browser,
screenshots, or release-only gates.

Run the local release gate before publishing:

```bash
npm run verify:release
```

This runs Rust workspace checks, CLI registry/list smoke, the default local
gate, Cargo workspace metadata checks, Cargo lock metadata checks, pre-commit
metadata checks, script metadata checks, feature checks, generated source-copy
fixture smoke, release docs consistency checks, package script wiring checks,
and CI browser docs checks. It also checks CI Plan documentation while keeping
browser installation and screenshots opt-in, verifies browser artifact policy
metadata, then checks repository hygiene for forbidden generated
artifacts and an active browser smoke workflow file. It also
checks Cargo publish metadata for the library and CLI crates without
packaging or publishing them, published package contents, the publish order,
and changelog metadata. Rendered component coverage metadata is part of this gate
and stays read-only.

Run deterministic preview and example gates only:

```bash
npm run verify:smoke
```

This wraps existing local gates for Web preview, Mobile Web profile, Desktop
preview, and example smoke output. It does not require Playwright browser
binaries.

Verify the docs-site catalog metadata contract only:

```bash
npm run verify:docs
```

For focused debugging, the aggregate command expands to:

```bash
npm run verify:docs-catalog
npm run verify:docs-catalog-page
npm run verify:docs-status
npm run verify:docs-structure
npm run verify:docs-routes
npm run verify:docs-source-preview
npm run verify:rfcs
npm run verify:readme
npm run verify:docs-index
npm run verify:docs-links
npm run verify:docs-anchors
npm run verify:claude-plugin
```

This builds the catalog in memory from registry entries, templates, component
docs, crate features, and crate modules. The page check also verifies
`docs/components/catalog.md` matches the shared catalog builder output. The
status check verifies `docs/components/component-status.md` matches the local component
implementation surface. The structure check verifies public component docs keep
the required title, install, API, and accessibility sections. The route check
verifies site route metadata. The source preview check verifies template
metadata for the Code tab source previews. The README check verifies
verification shortcut command discoverability and summary coverage. The index
check verifies README and docs/README keep the required project entry points.
The link target check verifies tracked Markdown files do not reference missing
local files. The anchor check verifies local Markdown fragments match headings
or explicit anchors.

Verify focused metadata gates only:

```bash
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
npm run verify:rendered-component-dom
npm run verify:examples-metadata
npm run verify:css-inputs
npm run verify:rfcs
npm run verify:changelog
npm run verify:readme
npm run verify:release-docs
npm run verify:package-scripts
npm run verify:ci-workflow-template
npm run verify:browser-artifact-policy
npm run verify:repo-hygiene
```

These checks validate committed metadata and documentation wiring. They do not
replace command behavior checks such as Rust tests, source-copy fixture smoke,
or browser-rendered verification.

Verify README verification shortcuts only:

```bash
npm run verify:readme
```

This checks command discoverability and summary coverage in this README. It
does not execute the referenced commands, crawl external links, render docs, or
rewrite prose.

Verify changelog metadata only:

```bash
npm run verify:changelog
```

This checks project-owned `CHANGELOG.md` structure, the Unreleased section,
Keep a Changelog and Conventional Commits references, and stale template-link
bans. It does not generate release notes, run git-cliff, derive changes from
Git history, create tags, publish releases, or rewrite commit history.

Verify component implementation status only:

```bash
npm run verify:docs-status
```

This checks that the generated component status snapshot still matches local
registry, template, docs, crate feature, crate module, source preview, and
source-copy target metadata. The coverage matrix is local wiring status, not
runtime visual parity.

Verify public component docs structure only:

```bash
npm run verify:docs-structure
```

This checks required component docs sections and generated command/feature
snippets. It does not score prose quality or assert runtime visual parity.

Verify documentation index consistency only:

```bash
npm run verify:docs-index
```

This checks that the root README and docs README link the required quality,
release, CI, site, RFC, and TODO entry points. It also checks that every
`package.json` `verify` and `verify:*` alias is documented in
`docs/quality-gates.md`, and that the quality gate release block matches the
direct `verify:release` command segments in order.

Verify local Markdown link targets only:

```bash
npm run verify:docs-links
```

This checks local relative links in tracked Markdown files. It does not validate
external URLs or heading fragments.

Verify local Markdown anchors only:

```bash
npm run verify:docs-anchors
```

This checks same-file and relative Markdown fragments in tracked Markdown files.
It does not validate external URL anchors or generated docs runtime routes.

Verify release documentation consistency only:

```bash
npm run verify:release-docs
```

This checks that release docs still distinguish the local aggregate command,
cover every direct `verify:release` command segment in order, reject extra
expanded release gate commands, and keep the opt-in browser smoke boundary
explicit.

Verify registry metadata only:

```bash
npm run verify:registry
```

This checks registry entry names, descriptions, source mappings, source-copy
targets, dependency references, and asset mappings. It does not execute CLI
commands or replace the Rust registry tests.

Verify Tailwind static token safety only:

```bash
npm run verify:tailwind-static
```

This checks shipped Rust source and templates for dynamic Tailwind utility
tokens such as `bg-{...}` and for bare data variants such as `data-disabled:`,
which match any attribute value. It does not compile Tailwind CSS or assert
visual parity.

Verify that class functions never join conflicting Tailwind utilities:

```bash
npm run verify:tailwind-conflicts
```

This compiles each utility with the Tailwind Node API and fails when a class
function joins a base class with a state class that sets the same property
under the same variant, where the stylesheet order would pick the winner.

Verify that a user class replaces the component utilities it overrides and
nothing else ([RFC 0076](docs/rfcs/0076-user-class-overrides.md)):

```bash
npm run verify:class-merge-table
npm run verify:class-merge
```

The first fails when the generated merge table is stale. The second judges
the shipped merge against Tailwind's compiled output and Chrome.

Verify that the committed preview stylesheet matches the current classes:

```bash
npm run verify:preview-css
```

The Web, Desktop, and Mobile previews link
`examples/preview-states/assets/preview.generated.css`, compiled Tailwind for
the shared preview page. After changing a component or fixture class, run
`npm run css:preview` to regenerate it; this check fails until you do.

Verify npm verification alias wiring only:

```bash
npm run verify:package-scripts
```

This checks `package.json` script relationships and local script target
existence without executing Cargo, browser automation, generated fixture smoke,
or release commands.

Verify npm lockfile metadata only:

```bash
npm run verify:package-lock
```

This checks that committed `package-lock.json` root metadata matches
`package.json` without running npm install, contacting the registry, or
rewriting the lockfile.

Verify Cargo workspace metadata only:

```bash
npm run verify:cargo-workspace
```

This checks that `crates/` package manifests keep inheriting root workspace
package metadata and that `cargo metadata` resolves the same values. It does
not publish crates, package crates, contact crates.io, or check dependency
freshness.

Verify Cargo publish metadata only:

```bash
npm run verify:cargo-publish-metadata
```

This checks planned published crate descriptions, shared
README/keywords/categories metadata, example `publish = false` boundaries, and
release wiring, and that internal workspace dependencies declare the workspace
version alongside their local paths. It does not run `cargo publish`, run
`cargo package`, contact crates.io, replace repository URLs, or create package
archives.

Verify published package contents only:

```bash
npm run verify:package-contents
```

This runs `cargo package --list` for each publishable crate and checks that
every package ships its `LICENSE` and the CLI package contains every registry entry and template the CLI embeds. It does
not build package archives, run `cargo publish`, or contact crates.io.

Verify publish order metadata only:

```bash
npm run verify:publish-order
```

This checks the planned crate publish order across release docs and Cargo
publish metadata. It
does not create package archives, run `cargo package`, run `cargo publish`,
contact crates.io, check registry ownership, inspect credentials, change
dependency versions, or authorize a release.

Verify Cargo lockfile metadata only:

```bash
npm run verify:cargo-lock
```

This checks that committed `Cargo.lock` workspace package entries match Cargo
metadata without running `cargo update`, rewriting the lockfile, contacting
crates.io, or checking dependency freshness.

Verify pre-commit metadata only:

```bash
npm run verify:pre-commit
```

This checks committed `.pre-commit-config.yaml` local hook wiring and supporting
config files without installing hook environments, executing hooks, or checking
remote hook freshness.

Verify script metadata only:

```bash
npm run verify:scripts
```

This checks committed script shebangs, executable bits, and package-referenced
script targets without executing scripts, linting shell syntax, or rewriting
file modes.

Verify gitignore metadata only:

```bash
npm run verify:gitignore
```

This checks required generated directory, browser state, and screenshot artifact
patterns in `.gitignore`, plus the repository hygiene policy fragments that
reject tracked generated artifacts. It does not delete local files, inspect
ignored artifact contents, validate global Git excludes, or replace repository
hygiene tracking checks.

Verify preview state metadata only:

```bash
npm run verify:preview-state-metadata
```

This checks that the shared Web/Desktop preview state inventory, preview
binaries, structural preview verifiers, Tailwind CSS v4 source inputs, and
release wiring stay aligned. It does not launch browsers, run `dx serve`,
compile Tailwind output, inspect screenshots, or assert visual parity.

Verify mobile browser smoke metadata only:

```bash
npm run verify:mobile-browser-metadata
```

This checks the opt-in mobile browser smoke script, package alias, localhost
target, `390x844` viewport, selector contract, screenshot artifact pattern,
browser environment variables, and CI browser guidance. It does not launch
Playwright, start `dx serve`, install browsers, write screenshots, or validate
rendered output.

Verify rendered component coverage metadata only:

```bash
npm run verify:rendered-component-coverage
```

This checks `docs/components/rendered-coverage.json` against the docs catalog
and confirms `examples/preview-states` exposes stable
`data-component-preview` targets for every public component. It does not start
a server, launch a browser, write screenshots, update generated docs, change
component APIs, edit templates, or claim visual parity.

Verify rendered component browser DOM targets only:

```bash
npm run verify:rendered-component-dom
```

This opt-in Playwright command starts the Web preview and checks every
`data-component-preview` target from `docs/components/rendered-coverage.json`
in a real browser DOM. It requires Playwright Chromium or
`DIOXUS_UI_BROWSER_EXECUTABLE`, does not write screenshots or traces, and does
not claim visual parity or interaction coverage.

Verify Web preview screenshot smoke only:

```bash
npm run verify:web-screenshot-smoke
```

This opt-in Playwright command starts the Web preview and checks representative
desktop and mobile screenshot targets without writing screenshots by default.
It requires Playwright Chromium or `DIOXUS_UI_BROWSER_EXECUTABLE`, validates
stable preview panels, chart SVG output, fallback rows, overlay content,
interaction fixtures, and viewport dimensions, and does not compare pixels or
claim visual parity.

Verify runtime interaction fixtures only:

```bash
npm run verify:runtime-interactions
```

This opt-in Playwright command starts the Web preview and exercises the
`data-interaction-*` fixture targets for disclosure, overlay, selection,
keyboard-visible state, and scroll-status behavior, plus the real Dialog
and Alert Dialog components (Escape, overlay click, close and action buttons,
initial focus, Tab wrap, focus restore) the real Popover component
(anchored placement, flip near the viewport edge, Escape, outside click), and
the real Tooltip component (top placement, Escape, outside presses ignored),
real Toast and Sonner components (countdown dismissal, hover pause, dismiss
reasons, live region viewport), and real Select and Combobox components
(anchored listbox, arrow and typeahead navigation, selection), and a real
Date Picker with Calendar (focus entry, day keyboard movement, focus return),
real Dropdown and Context Menu components (menu navigation, activation,
point placement), a real Menubar (roving triggers, menu switching, focus
return), a real Navigation Menu (click, keyboard, and hover disclosure,
dismissal), real Tabs, Radio Group, and Toggle Group components (one Tab
stop, arrow movement, selection following focus), a real Accordion
(toggle reporting, trigger arrow movement, region links), Tooltip and
Hover Card hover and focus opening, a real Command (highlight movement,
query resets, choosing from the input), right-to-left arrow mirroring in
the roving groups and menus, vertical, manually activated Tabs, Combobox
and Command result status regions, Switch and Checkbox change events,
Button, Toggle, Input, and Textarea events, Slider keyboard and pointer
input, Collapsible and Native Select events, Input OTP typing, Pagination
page changes, Carousel slide changes, Resizable handle input, Sidebar
toggle and items, form control names, dialog names, composite widget names, the Checkbox mixed
state and drawn marks, Select and Combobox list widths, and Slider thumb position and vertical sliders, all with compiled
Tailwind, no conflicting utilities in any rendered class list, readable text contrast in the light and opt-in dark themes, the preview theme toggle, and a 375px layout with no sideways scroll. It requires Playwright
Chromium or `DIOXUS_UI_BROWSER_EXECUTABLE`, does not write screenshots or
traces, and does not claim full accessibility certification, native Desktop or
Mobile coverage, or visual parity.

`npm run verify:desktop-interactions` runs the same kinds of interactions in the
Desktop WebView. The Desktop preview runs an in-app self-test of ten
scenarios and exits with the result (RFC 0017). It opens a window and needs a
GUI session. `npm run verify:mobile-interactions` runs the same scenarios in an
iOS Simulator build (RFC 0018) and needs Xcode.
`npm run verify:android-interactions` runs them in an Android emulator
(RFC 0020) and needs the Android SDK, NDK, and an AVD.

Run all local browser smoke commands serially:

```bash
npm run verify:browser-local
```

This opt-in aggregate runs mobile browser smoke, rendered component DOM
verification, Web screenshot smoke, and runtime interaction verification in
order. It intentionally runs the browser commands serially because each command
starts its own Web preview server; do not parallelize these commands. The
aggregate keeps screenshots disabled by default and stays outside
`npm run verify` and `npm run verify:release`.

Verify repository hygiene only:

```bash
npm run verify:repo-hygiene
```

This checks that inactive browser workflow files, generated directories such as
`node_modules/` and `target/`, and known generated artifacts are not committed.
It reports drift but does not remove files.

Verify CI browser smoke documentation only:

```bash
npm run verify:ci-docs
```

This checks that the opt-in CI browser smoke guide and workflow template still
reference the current local gates without creating active workflow files.

Verify CI Plan documentation only:

```bash
npm run verify:ci-plan
```

This checks that the quality gate CI Plan still references the current PR,
release, and opt-in browser verification boundaries.

Verify CI browser workflow template metadata only:

```bash
npm run verify:ci-workflow-template
```

This checks the documented browser smoke workflow template, RFC 0009 activation
policy, CI browser guide, package alias, and absence of
`.github/workflows/browser-smoke.yml`. It does not create workflows, run GitHub
Actions, install browsers, upload artifacts, or change browser smoke rollout
policy.

Verify browser artifact policy metadata only:

```bash
npm run verify:browser-artifact-policy
```

This checks CI browser artifact guidance, workflow template upload fields, RFC
0009 artifact policy, `.gitignore` screenshot patterns, repository hygiene
boundaries, and release wiring. It does not launch browser automation, upload
artifacts, delete local files, enforce remote retention, or validate screenshot
pixels.

Browser-rendered Playwright smoke is opt-in and needs an explicit browser
install:

```bash
npx playwright install chromium
```

After Chromium is installed, run the opt-in mobile browser smoke:

```bash
npm run verify:mobile-browser
npm run verify:browser-local
```

Run the rendered component DOM verifier the same way:

```bash
npm run verify:rendered-component-dom
npm run verify:web-screenshot-smoke
npm run verify:runtime-interactions
npm run verify:site
```

If Playwright-managed Chromium is unavailable but local Chrome is installed,
use an explicit executable path:

```bash
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:mobile-browser
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:browser-local
```

For rendered component DOM verification with local Chrome:

```bash
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:rendered-component-dom
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:web-screenshot-smoke
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run verify:runtime-interactions
```

To save an ignored local mobile browser screenshot after the assertions pass,
add:

```bash
DIOXUS_UI_MOBILE_BROWSER_SCREENSHOT=1 npm run verify:mobile-browser
```

To save ignored local Web preview screenshots after the assertions pass, add:

```bash
DIOXUS_UI_WEB_SCREENSHOT=1 npm run verify:web-screenshot-smoke
```

For local Chrome plus screenshot capture:

```bash
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" DIOXUS_UI_MOBILE_BROWSER_SCREENSHOT=1 npm run verify:mobile-browser
DIOXUS_UI_BROWSER_EXECUTABLE="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" DIOXUS_UI_WEB_SCREENSHOT=1 npm run verify:web-screenshot-smoke
```

Screenshots use the ignored `dioxus-ui-mobile-browser-preview-*.png` pattern.
When screenshot capture is enabled, the smoke also validates the generated PNG
signature, byte size, and dimensions against the `390x844` mobile viewport
lower bound.
Web preview screenshots use the ignored `dioxus-ui-web-preview-*.png` pattern
and validate PNG signature, byte size, and dimensions against the desktop and
mobile viewport lower bounds.

For manual release-candidate screenshot review, use the
[Release Candidate Browser Review Runbook](docs/components/release-candidate-browser-review-runbook.md),
[Release Screenshot Review Checklist](docs/components/release-screenshot-review-checklist.md)
and copy review evidence into the
[Release Screenshot Review Notes Template](docs/components/release-screenshot-review-notes-template.md).

That browser smoke starts the Web preview, checks a mobile browser viewport, and
cleans up the server. It is not part of the release gate and is not part of
default release gates.

For CI setup options and non-blocking workflow policy, see the
[CI Browser Smoke Guide](docs/ci-browser-smoke.md) and
[CI Browser Workflow Template](docs/ci-browser-workflow-template.md).

## References

- Dioxus RSX and UI documentation: <https://dioxuslabs.com/learn/0.7/essentials/ui/rsx/>
- Dioxus components direction: <https://github.com/DioxusLabs/dioxus-components>
- Tailwind class detection: <https://tailwindcss.com/docs/detecting-classes-in-source-files>
- Tailwind v4 installation: <https://tailwindcss.com/docs/installation>
- Dioxus component macro docs: <https://docs.rs/dioxus/latest/dioxus/prelude/attr.component.html>
