# Roadmap

## Component experience after 0.10.1

The planning baseline is `v0.10.1` on Dioxus 0.7. M228 and M229 cover
the first round of interaction fixes and installable examples. Follow
[the active plan](../TODOs.md#active-plan) for current progress and the
next task. Release numbers, a Dioxus upgrade and the 1.0 candidate schedule
remain separate decisions.

A useful end-to-end test is a developer finding Dialog, trying a form and
installing it in a fresh app. They can start with the bare component,
add the controls the form uses, customize its appearance and disable motion.
They can see which files and bytes each choice adds. Use the same task for
both Cargo features and local source ownership.

| Order | Outcome | Proof | Design |
| --- | --- | --- | --- |
| M228 | Controls work with real input and repeated mounting | No timer left on navigation, unique localized IDs, intact color drafts and usable Touch targets | [Behavior](rfcs/0089-control-behavior-and-visual-design.md), [lifecycle](rfcs/0090-motion-and-lifecycle.md) |
| M229 | Every example installs on its own | Each displayed recipe compiles in isolation in both modes | [Examples](rfcs/0087-installable-examples.md) |
| M230 | Site interactions and checks are dependable | Settled contrast, strict CSP, keyboard skip, narrow layouts and block accessibility | [Site](rfcs/0091-component-site.md) |
| M231 | Users can account for the code they import | Paired release builds, a smaller scoped CSS fixture and safe CLI diagnostics | [Delivery](rfcs/0088-selective-delivery.md) |
| M232 | The default and the proposed finish can be evaluated side by side | Settings, toolbar and validation states reviewed under the same content, sizes and themes | [Visual design](rfcs/0089-control-behavior-and-visual-design.md) |
| M233 | Motion works as an enhancement | Same outcome with motion on, off, interrupted and unsupported | [Motion](rfcs/0090-motion-and-lifecycle.md) |
| M234 | Readers can find, try and share components | Bilingual keyboard search, working home example, preview-first pages and useful static links | [Site](rfcs/0091-component-site.md) |
| M235 | Verify the complete journey | Built Pages artifact and clean consumer apps pass, with cost and compatibility evidence | [Acceptance tasks](../TODOs.md#m235-end-to-end-verification) |

Keep the existing division of responsibilities. Pure primitives describe
behavior, styled components own Dioxus state and interaction, the CLI resolves
copy dependencies, and the site owns example composition. Preserve source
parity, semantic class overrides, SSR and CSP. Start with opt-in visual and
CSS changes so existing consumers can compare or roll back independently.

### Motion demand

M233 kept the entrance fade as a [CSS recipe](rfcs/0090-motion-and-lifecycle.md#fade-decision)
in two screens. The examples only share styling. A concrete
request or the [block criteria](rfcs/0082-blocks-and-block-driven-components.md#when-a-block-adds-a-component)
can justify a separate component proposal. Use this issue query from the
repository to reopen the discussion. Review each match for a real use case.

```bash
matches=$(gh issue list --state all --limit 1000 --json number,title,body \
  --jq '.[] | select([.title, .body] | join(" ") | test("\\b(animations?|motion|springs?|FLIP)\\b|动画|动效|弹簧"; "i")) | [.number, .title] | @tsv') &&
  test -n "$matches" && printf '%s\n' "$matches"
```

An empty result is meaningful only after a successful query. A request
justifies an experiment. A dependency still needs a reproducible interaction
that the CSS design cannot deliver and measured costs from M231. Keep
unrelated code out of the Button fixture.

## Earlier roadmap

Stages 0 to 10 are [archived](archive/roadmap-20261006-stages-0-10.md).
The dated measurements and original release targets below preserve the
reasoning behind the 1.0 criteria. In particular, `v0.7.0` has already shipped
on the Dioxus 0.7 line. The old Stage 14 version and Stage 15 tag condition
are historical and cannot authorize an upgrade or a release. See the
[changelog](../CHANGELOG.md) for shipped versions.

## Completed Stages

| Stage | Release | Result |
| --- | --- | --- |
| 0 to 5 | 0.1.0 | Workspace, CLI, registry, styled components, primitives, crate mode |
| 6 | 0.1.0 | Component site with live examples, theming guide, and API notes |
| 7 | 0.1.0 | Keyboard, focus, placement, dismissal, and live regions, verified in a browser |
| 8 | 0.2.0 | 33 theme presets, status variants, daisyUI components |
| 9 | 0.3.0 | Menus with submenus, scroll lock, Theme Controller, blocks, template parity |
| 10 | 0.4.0 to 0.4.2 | Helper templates, warning-free copies, `dxui diff`, render-scoped element ids |
| 13a | 0.6.4 to 0.6.6 | Eight more blocks, Tree, File Dropzone, copied calendar helpers, Context Menu from Shift+F10 (RFC 0082) |

## What 1.0 Means

1.0 promises that the public API of every crate and the source-copy templates
stay compatible within the 1.x series. Before making that promise, the API
must be the one the project wants to keep, and someone outside the project
must have used it. Measured on 2026-10-06 at `v0.4.2`:

- **Ergonomics.** Stateful components are fully controlled and their parts
  do not share state. A Select needs `open` passed twice, an `anchor_id`
  matched to the trigger id by hand, and `selected` computed per item; Tabs
  need `active` computed per trigger and per panel. 25 crate modules take
  `open: bool` and 25 take per-part `active`, `selected`, `checked`, or
  `pressed`.
- **Overrides.** A user class does not win by position (RFC 0076).
- **Density.** `UiDensity` is public and the design names it the platform
  strategy, but only Button uses it, 1 of 82 components.
- **Surface.** About 1,484 public items in `dioxus-shadcn` and 294 in
  `dioxus-shadcn-primitives`, some of them re-exported, so a primitives
  change can break the styled crate.
- **Dependency.** Props use Dioxus types such as `Element` and
  `EventHandler`, so moving from Dioxus 0.7 to 0.8 is a breaking change here.
  Dioxus 0.8 is at `0.8.0-alpha.1`.
- **Users.** 18 to 30 downloads per crate and no issues: no outside
  evidence yet that the API works for anyone else.

## Stage 11: 0.4.x Crate-Mode Setup and Theme Marks

Goal: fix the non-breaking defects found in the 0.4.2 review.

Deliverables:

- `dxui` writes and refreshes the crate's `@source` line from
  `cargo metadata`, so a crate upgrade cannot leave Tailwind scanning the
  previous version's source
- known limitations that match the release: the Checkbox mark limitation
  was stale, since the marks have followed `--primary-foreground` since 0.2.0

Exit criteria:

- a crate-mode app that bumps `dioxus-shadcn` gets the new path from one
  `dxui` command, which replaces the stale path
- the browser check and the preset contrast gate cover the Checkbox marks

## Stage 12: 0.5.0 Overrides, Owned State, and Density

Goal: make the component API the one 1.0 keeps. Every change here is
breaking and lands in one minor release with migration notes.

Deliverables:

- user classes that win by position, never removing a style they do not
  replace ([RFC 0076](rfcs/0076-user-class-overrides.md))
- compound components whose root owns state and shares it with its parts
  through context: uncontrolled with a default value, controlled with a
  value and a change callback, and element ids and anchors linked
  automatically; designed in an RFC on Select and Tabs before it spreads
- a measured decision on density: implemented through context for the
  interactive components, or removed from the public API

Exit criteria:

- the RFC 0076 ground-truth gate and browser check pass in the release gate
- the Select and Tabs doc examples need no hand-matched ids and no per-item
  state, and the site and every block use the new API
- the density decision records the touch target sizes it was based on
- 0.5.0 release notes list each breaking change with a migration note

## Stage 13: 0.6.0 Public Surface

Goal: commit to only the API users need.

Deliverables:

- an audit of every public item, kept or made `pub(crate)`
- primitives that the styled crate does not re-export kept out of its
  semver promise, or the re-exports removed

Exit criteria:

- every remaining public item has a docs page or doc comment that says what
  it is for
- `cargo-semver-checks` runs against the audited surface in the release gate

## Stage 13a: 0.6.4 and 0.6.5 Blocks (complete)

Goal: more whole screens, and only the components they need
([RFC 0082](rfcs/0082-blocks-and-block-driven-components.md)). Needs no
Dioxus release; if Stage 14 opens first, the task in progress finishes and
the rest ships as 0.7.x.

Deliverables:

- 0.6.4: the `signup`, `pricing`, `landing`, `inbox`, and `chat` blocks,
  built from the existing components
- 0.6.5: the Tree component and the `files`, `schedule`, and `checkout`
  blocks, then a measured decision on lifting form errors and a file drop
  area out of the blocks

Exit criteria:

- every block passes the block registry tests, compiles in the generated
  fixture, and has a docs page, a site page, and a site interaction check
- Tree passes its keyboard browser check, template parity, and `verify:csp`
- each lift decision is recorded with its line counts

Follow-up, 0.6.6: Context Menu opens from Shift+F10 at the focused element,
which the `files` block's keyboard delete needed, and the `schedule` block
gains the month Calendar that the copied calendar helpers made possible.

## Stage 14: 0.7.0 Dioxus 0.8

Historical target. See the [current plan](#component-experience-after-0101).

Goal: move to Dioxus 0.8 before 1.0, so 1.x does not start on a Dioxus line
that is about to be replaced.

Starts when `cargo search dioxus --limit 1 --color never | grep -qE '^dioxus = "0\.8\.[0-9]+"'`
exits 0.

Measured on 2026-10-07 at `v0.6.0` against `0.8.0-alpha.1`: the crates,
templates, blocks, site, and demos build and test without a source change,
and the browser interactions pass once `dx` 0.8's default hot-patching is
turned off. Before the release, the browser checks learn both `dx` lines, the
fullstack hydration check becomes a script in the release gate, and
`npm run verify:dioxus-next` reruns this measurement on each 0.8
pre-release (M215 in the [TODO Plan](../TODOs.md)).

Exit criteria:

- release gate, browser checks, Desktop and Mobile self-tests, and a
  fullstack hydration check pass on Dioxus 0.8

## Stage 15: 1.0

Historical prerequisites. Revisit the version baseline before planning an RC.

Goal: freeze the API after outside use.

Deliverables:

- `1.0.0-rc` releases that change only bugs and docs
- a call for feedback in the Dioxus community, with the issues it raises
  triaged

Exit criteria:

- Stages 11 to 14 are complete
- at least one app outside this repository has built on an `rc` and its
  issues are closed or deferred with a reason
- no breaking change was needed during the `rc` period

Measured on 2026-10-07 at `086e7de`: `verify:semver` treats `1.0.0-rc.1` to
`rc.2` as a major change and lets it break the API, no crate declares a Rust
floor, and there is no issue form for outside feedback. These are fixed before
Stage 14 ends; the `rc` releases start after `v0.7.0` (M217 to M219 in the
[TODO Plan](../TODOs.md)).

## Not Planned Before 1.0

Each item is re-evaluated by the command in the
[TODO Plan](../TODOs.md#deferred-re-evaluate-when):

- form state and validation, chart tooltips, swipe gestures, a DOM portal,
  editing an Input OTP slot in the middle, and
  right-to-left Slider, Resizable, and Calendar keys
- generating templates from the crate, while `CRATE_ONLY` in the parity test
  stays at 10 entries or fewer
- new components or blocks without an issue that asks for them, beyond
  RFC 0082's blocks and the components they need
