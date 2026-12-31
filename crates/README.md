# dioxus-shadcn

shadcn/ui-style components for [Dioxus](https://dioxuslabs.com) 0.7, styled
with Tailwind CSS v4 and the shadcn/ui semantic color tokens. Copy component
source into your app with the `dxui` CLI and edit it freely, or depend on the
crate and enable only the components you use.

| Crate | What it is |
| --- | --- |
| [`dioxus-shadcn`](https://crates.io/crates/dioxus-shadcn) | The styled components, one Cargo feature per component |
| [`dioxus-shadcn-cli`](https://crates.io/crates/dioxus-shadcn-cli) | The `dxui` command, which copies component source into your project |
| [`dioxus-shadcn-primitives`](https://crates.io/crates/dioxus-shadcn-primitives) | Unstyled state and accessibility helpers the components build on |
| [`dioxus-shadcn-core`](https://crates.io/crates/dioxus-shadcn-core) | Shared conventions such as the `classes` composer |

Most apps need only `dioxus-shadcn-cli` or `dioxus-shadcn`.

For a complete demo, choose **Crate** or **Source copy** on the
[component site](https://ui.dioxuspress.dev/components/dialog/).
Expand **Dependencies** under the example for the full setup and Web entry point.

Each library crate follows semver on its whole public API, and every public
item has a doc comment. `dioxus-shadcn-primitives` makes the same promise as
`dioxus-shadcn`, so an app may depend on it directly, for example to
implement the runtime adapter traits; `dioxus-shadcn` re-exports the
primitive types its components take ([RFC 0079](https://github.com/dioxuspress/dioxus-ui/blob/main/docs/rfcs/0079-public-surface.md)).

## Copy the source

```bash
cargo install dioxus-shadcn-cli --version "0.12"
dxui init
dxui add button dialog
```

Use `dxui init --copy` to bypass Cargo entirely
and keep existing CSS. Use `dxui init --crate --root path/to/app` to check
a member's dependency (including aliases) and refresh the scan. The flags
are mutually exclusive. Plain `dxui init` retains the 0.11.0 behavior.

`dxui init` writes `assets/dioxus-shadcn.css` and `src/components/ui/mod.rs`,
which starts with `#![allow(dead_code, unused_imports)]`: an app uses a few
variants and props of each component, and without it a binary crate warns
about the rest.
`dxui add` copies each component, and the helper files it uses, into
`src/components/ui/` and declares its module; it keeps existing files unless
you pass `--overwrite`, and says which files it kept. `dxui diff [<name>...]`
shows how your copies, all of them unless you name some, differ from the
templates of the installed CLI.
`dxui list` prints the 102 components. Copies use `dioxus` directly
and need no `dioxus-shadcn` crates. If a component such as Dialog
copies `script.rs`, add `serde` and, for Wasm, `serde_json` and
`wasm-bindgen`. `dxui add` prints the missing Cargo entries.

`dxui add` also takes a block, a whole screen such as `login`: it copies the
block to `src/blocks/` with the components it uses. `dxui list blocks`
prints the blocks.

Declare the modules once:

```rust
// src/components/mod.rs
pub mod ui;

// src/main.rs
mod components;
use components::ui::button::{Button, ButtonVariant};
```

## Depend on the crate

```toml
[dependencies]
dioxus-shadcn = { version = "0.12", default-features = false, features = ["button", "dialog"] }
```

In 0.12, enabling just `button` skips
`dioxus-shadcn-primitives`. Adding `dialog` brings it in automatically.
Use `cargo tree -p dioxus-shadcn --edges normal --depth 1` in your
app to see the resolved dependencies. Version 0.11.0 always
includes the primitives crate.

```rust
use dioxus::prelude::*;
use dioxus_shadcn::{Button, ButtonVariant};

fn App() -> Element {
  rsx! {
    Button { variant: ButtonVariant::Outline, onclick: move |_| {}, "Save" }
  }
}
```

Run `dxui init` in the app's directory for the stylesheet (it skips creating
`src/components/ui/mod.rs` when `dioxus-shadcn` is already in `Cargo.toml`).
Tailwind generates only the classes it finds in scanned files, so `dxui init`
also writes an `@source` line for the crate's source, after the import, from
`cargo metadata`:

```css
@import "tailwindcss";
@source "/home/me/.cargo/registry/src/index.crates.io-…/dioxus-shadcn-0.12.0/src";
```

The path names one version, so run `dxui init` again after upgrading the
crate: it replaces the line that names the previous version and says so.
Without it Tailwind keeps scanning the old source and misses classes the new
version added. `dxui init` manages the line only in
`assets/dioxus-shadcn.css`; an app that compiles another stylesheet copies the
line from there.

A crate from Cargo's registry lives in a different place on each machine,
so the path does not carry over to a Docker image or a CI runner: run
`dxui init` there before Tailwind, as a build step, and it rewrites the line
for that machine. A crate inside the app's directory, such as one
`cargo vendor` placed in `vendor/` or a path dependency, gets a path relative
to the stylesheet (`@source "../vendor/dioxus-shadcn/src";`), which holds
wherever the app is checked out.

`dxui` writes only inside the app: it refuses to write through a symbolic
link under `--root`, such as a linked `src/components`, and names it.

### Scoped scanning

The published 0.12.0 CLI supports the 0.11 and 0.12 module layouts.
The development CLI also accepts the same validated layout on 0.13.
It can scan just the resolved component files,
including shared helpers and transitive features such as Calendar for
DatePicker. For the default build, after saving the app dependency run

```bash
cargo fetch
dxui init --crate --scoped
```

Check the printed feature list. Cargo can unify extra features from the
workspace. Use `--root path/to/member` to select an app. Refresh after a
feature change, checkout move or upgrade and before compiling CSS in CI.
Plain `dxui init` refreshes an existing managed scan in its current mode.
The development CLI resolves scoped scans offline with a locked graph.
If Cargo needs to update the lockfile, run `cargo fetch` first. Use
`cargo fetch --offline` when all dependencies are already cached.
After opting into scoped scanning, `dxui add` and `dxui theme add`
also refresh that region in the development CLI. If you only edited
Cargo.toml, run the commands above before compiling CSS.
Use `dxui init --crate` to return to a broad scan for other versions,
target-specific dependencies or non-default feature selections.

The CLI owns the lines between `/* dxui:begin */` and `/* dxui:end */`
in `assets/dioxus-shadcn.css`. Keep custom sources outside. To migrate an
old unmarked scan, review and remove the library directory directive named
in the diagnostic, then rerun the scoped command. If the markers are
damaged, move any custom rules outside and remove the malformed region
before reinitializing. Keep Tailwind's app discovery enabled. An explicit
`@source not` excludes the library directory from automatic discovery,
then the selected files are added back.

### Check a project

Run `dxui doctor --root path/to/app`. The default
root is the current directory. Pick a package in a workspace. Cargo metadata
runs locked and offline, so prepare the lockfile and dependency cache first
with `cargo fetch`. The command makes no repairs.

The report lists copy, crate or mixed mode, copied entries, resolved
features and the Tailwind scan. A missing helper, dependency or module
declaration, stale scan or incomplete graph exits nonzero with a suggested
repair. Copied scripts are checked for the Web target. Customized files
are allowed. Use `dxui diff` to compare their content, and `cargo check`
to validate your application code.

When updating an older copy to 0.12, keep
`src/components/ui/class_merge.rs` and `class_merge_table.rs` from the
same CLI version. The compact index changed their internal interface.
Review `dxui diff button` (or another installed component) and reconcile
both helpers together. The public `class` prop is unchanged.

## Theme

`assets/dioxus-shadcn.css` is a Tailwind v4 input stylesheet. It defines the
shadcn/ui tokens (`--background`, `--primary`, `--muted`, `--border`, `--ring`,
and the rest) and maps them to Tailwind colors, so `bg-primary` and
`text-muted-foreground` work in your own code too. To rebrand, redefine tokens
in `:root` and `.dark`. Add the `dark` class to a top-level element for the
dark theme.

`dxui theme list` prints 33 presets ported from daisyUI, such as `cupcake`,
`nord`, and `dracula`. `dxui theme add nord dracula` appends them to the
stylesheet; set `data-theme="nord"` on any element to theme its subtree.

## Components

Accordion, Alert, Alert Dialog, Aspect Ratio, Attachment, Aura, Avatar, Badge,
Breadcrumb, Bubble, Button, Button Group, Calendar, Card, Carousel, Chart,
Checkbox, Code Tabs, Collapsible, Color Picker, Combobox, Command, Context Menu, Countdown,
Data Table, Date Picker, Date Time Picker, Dialog, Diff, Direction, Dock,
Drawer, Dropdown, Empty, Fab, Field, File Input, Filter, Footer, Hero, Hover
3D, Hover Card, Hover Gallery, Indicator, Input, Input Group, Input OTP, Item,
Join, Kbd, Label, Link, Loading, Marker, Mask, Megamenu, Menu, Menubar,
Message, Message Scroller, Mockup, Native Select, Navbar, Navigation Menu,
Number Input, Pagination, Popover, Progress, Radial Progress, Radio Group,
Rating, Resizable, Scroll Area, Select, Separator, Sheet, Sidebar, Skeleton,
Slider, Sonner, Spinner, Stack, Stat, Status, Steps, Swap, Switch, Table, Tabs,
Tags Input, Text Rotate, Textarea, Theme Controller, Timeline, Toast, Toggle,
Toggle Group, Toolbar, Tooltip, Tree, Typography, and Validator.

Components are controlled: the app owns state such as `open` or `value` and
receives changes through callbacks such as `on_open_change`. Overlays handle
focus, Escape, outside clicks, and placement, and menus and listboxes handle
the keyboard.

## Status

This is a pre-1.0 release; breaking changes bump the minor version and come
with a migration note in the changelog. The Web renderer is tested in a
browser, including an axe-core accessibility audit. Desktop, iOS, and Android
run a self-test of the main overlays.

- [Component site](https://ui.dioxuspress.dev/)
- [Component docs](https://github.com/dioxuspress/dioxus-ui/tree/main/docs/components)
- [Changelog](https://github.com/dioxuspress/dioxus-ui/blob/main/CHANGELOG.md)
- [Repository](https://github.com/dioxuspress/dioxus-ui)

Licensed under the [MIT License](https://github.com/dioxuspress/dioxus-ui/blob/main/LICENSE).
