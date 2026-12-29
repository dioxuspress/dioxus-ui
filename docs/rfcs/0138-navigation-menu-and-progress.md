# RFC 0138: Navigation Menu and Progress

- Baseline `25ff8306`, Dioxus 0.7.10 and published 0.11.0
- Work tracked in [M283](../../TODOs.md#m283-navigation-menu-and-progress)

## Progress

The [baseline](../roadmap.md#m283-baseline) has separate calculations
for the indicator and the accessible value. Normalize the range once.
For an invalid maximum, render an empty bar on the default 0–100 scale.
Treat NaN as zero and clamp values to the range, including infinities.
Check SSR with zero, negative, nonfinite and fractional inputs. Show
three of five files as 3 out of 5 and fill 60% from the inline start.
Keep all tones, sizes and overrides. Test forced colors, reduced motion
and local motion off. Keep Progress free of scripts and new dependencies.

## Navigation

In Chrome 159 and WebKit 26.5, open Solutions and leave the pointer on
Dashboards for 500 ms. The outer panel disappears. The nearest content
belongs to the inner menu. Keep the outer panel open while the pointer
is anywhere in its content. ArrowDown currently leaves focus on Solutions.
Enter the nested list and preserve its own arrow keys, native Tab order
and Escape return. Ignore keys during composition. Check pending hover
and focus requests after dismissal.

Keep disclosure buttons and plain links. Wrap the top row and let the
vertical list and panel stack when their combined width exceeds the
available space. Test long labels, RTL, Touch and visible keyboard focus.
Keep the crate and source templates in sync.

## Site and delivery

Use the existing theme, type scale and spacing. Keep destinations useful
in copied apps. Pair each progress track with a wrapping text row and
align amounts using tabular numerals. Preserve upload state on language
changes. Check all five examples in English and Chinese, both installation
modes, published 0.11.0 compatibility, scoped CSS, strict CSP and optimized
Pages. Repeat the [width survey](../roadmap.md#recheck-at-double-text-size).

## Component checks

Run `cargo test -p dioxus-shadcn --all-features --lib progress::tests`.
The baseline panicked at `clamp` for −1 and translated the indicator
by −39.999996% for 3/5. Both cases now pass. In the Web build, compare
the fill rectangle against the track width times the ARIA fraction.
Check the left edge in LTR and the right edge in RTL. All ten bars
matched within one pixel in Chrome 159 and WebKit 26.5. Both motion
opt-outs removed the width transition. Forced colors gave every track
a visible outline and a distinct fill.

Run `npm run verify:runtime-interactions` for the two navigation fixtures.
Before the change, Escape during composition hid Docs. After the change
the panel stayed open. Both browsers also kept Solutions open with the
pointer on Dashboards for 500 ms. ArrowDown moved to Web. Moving to
Mobile and entering with ArrowRight in LTR or ArrowLeft in RTL focused
the first link. Escape returned to Solutions.

A container query switches the horizontal panel to absolute positioning
at 28 rem. With containment alone, an inline flex parent gave the menu
zero width in both engines. An intrinsic size of 28 rem supplies 448 px
at the default font size and still lets a narrower parent constrain it.
The class merge check rejected the named container utility. The explicit
CSS shorthand also used by Timeline passed `npm run verify:class-merge`.

## Site checks

The [navigation check](../quality-gates.md#ci-plan) covers all five
previews. Resolve the example links against the optimized build by
replacing only the origin. Both engines opened all 15 destinations
in each language, including `#catalog`. In Touch, the old example
height overrode the minimum on the buttons. Probe the center and
offsets of ±21 px along each axis. The new targets passed all nine
points, including the short Chinese catalog link.

For each language and direction, check the two regular panels, the
three categories and the Progress page at 100%, 125%, 150%, 175% and
200% root font size. Use widths 320, 330, 360, 375, 390, 412, 440, 480,
568, 639, 640, 641, 740, 767, 768, 820, 960, 1023, 1024, 1110, 1200,
1280 and 1440 px. Each engine passed 2,760 layouts. Check the bounding
rectangles against both preview edges to catch RTL overflow. Also check
reading order. The file count and storage amounts use `dir="auto"`
to keep English numbers and units together inside an RTL parent.

## Delivery

Compile the Chinese clipboard examples with Tailwind and measure the
unminified stylesheet in bytes at gzip level 9. Compare the styles and
geometry of the same markup in 206 and 700 px containers, both directions
and normal and forced colors. Open the panels before capturing markup.
All three modes agree. Remove the component file from the scoped scan
and recompile. Each example now has a style or geometry difference.

| Example | Broad | Scoped | Source copy |
| --- | ---: | ---: | ---: |
| Product menu | 19,097 | 4,792 | 4,804 |
| Mega menu | 19,157 | 4,968 | 4,978 |
| File upload | 19,026 | 5,540 | 5,447 |
| Tones | 19,017 | 3,704 | 3,479 |
| Storage | 19,052 | 4,492 | 4,258 |

Both menu recipes require only `navigation-menu`. The tones example uses
only `progress`. Upload adds `button` and `label`. Storage adds `badge`.
The three optimized site assets together grew from 1,698,226 to 1,703,100
gzip bytes, including the copied example source and both translations.
These are whole-site sizes.

### Linked Web code

Use a fresh Web app with `default-features = false` for the component
crate. Render a named Progress at 3 of 5, a named NavigationMenu with
one Docs trigger and one Install link, or both as siblings. Enable the
other feature without rendering it as a control. Build each twice,
touching the entry source between runs to force another link. Use
Rust 1.101.0, `opt-level = "z"`, LTO and one codegen unit, then
wasm-bindgen 0.2.129 for Web, wasm-opt 134 with `-Oz` and esbuild
0.25.9 to bundle and minify reachable JS. Both links gave the same
gzip level 9 sizes for each case. CSS is measured separately above.

| Rendered | Enabled | Wasm bytes | JS bytes | Sum |
| --- | --- | ---: | ---: | ---: |
| Progress | Progress | 175,343 | 9,493 | 184,836 |
| Progress | Both | 175,302 | 9,493 | 184,795 |
| Navigation Menu | Navigation Menu | 199,316 | 11,328 | 210,644 |
| Navigation Menu | Both | 199,307 | 11,328 | 210,635 |
| Both | Both | 201,479 | 11,328 | 212,807 |

Enabling the unused feature changed the Wasm size by at most 41 bytes
and left the JS size unchanged. With both features enabled, adding
the menu cost 28,012 bytes and adding Progress cost 2,172 bytes.
These deltas depend on what the app already uses. A Progress-only
Cargo check still warns about the shared primitives dependency.
The linked sizes do not measure dependency compilation costs.

### Existing installations

In a published 0.11.0 Web app at 320 px with double text, entering Sales
needed 430 px. Setting `min-w-0` on the outer list reduced this to 320 px.
Changing only the inner list left it at 430 px. Keep the outer class in
the example while supporting that version. See the [menu](../components/navigation-menu.md#behavior)
and [progress](../components/progress.md#api-surface) guides for the
interaction and range fixes that require updated component code.

## Verification boundary

Run `npm run verify:site -- --artifact <pages-dir> --webkit-search`.
The optimized build passed 117 routes and 182 examples, with 33 presets
on six representative pages. Both changed pages also passed the 33
preset checks separately in English and Chinese. The focused browser
checks used Chrome 159 and WebKit 26.5. Touch and forced colors were
emulated. This pass did not cover Firefox, physical phones, native
WebViews or a screen reader. The local dx 0.7.12 tool reports a version
mismatch with Dioxus 0.7.10 and completed the builds.
