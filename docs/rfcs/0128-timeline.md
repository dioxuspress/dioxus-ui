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
