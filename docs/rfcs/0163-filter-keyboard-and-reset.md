# RFC 0163: Filter keyboard navigation and reset

- Baseline commit `db4d8a62`, Dioxus 0.7.10 and published 0.11.0
- Work in [M308](../../TODOs.md#m308-filter-keyboard-and-reset)

## Evidence

At 320 by 560 px on `/components/filter?lang=en`, press Right on
Rust. Chrome 159 and WebKit 26.5 keep Rust checked. Tab reaches
WASM and Space selects it. Pressing Enter on Clear filter leaves
focus on the document body two frames later. At 200% text the
group needs 151 px and has 142 px. The normal buttons are 32 px
tall. Switching to Chinese leaves both names and the result in
English.

## Decisions for this version

1. Share RadioGroup's existing arrow, Home, End and RTL handling.
   Keep one option in the Tab order and the clear button separately
   reachable. After removing a focused clear button, focus the
   first available option. Respect a refused reset and deliberate
   focus transfers. Preserve button semantics, controlled and
   uncontrolled values and the empty string reset. Allow long labels
   to wrap and keep keyboard focus visible in forced colors.
2. Translate the live example, the copied example and the guide.
   Keep the selected value when switching languages. Show and
   announce the topic name, and fit the controls at 200% text with
   at least 44 px targets.

Keep the single `filter` feature. Share only the roving helper and
its dependencies with source installs. Recheck that choice if
`npm run verify:example-installs -- --copy --run filter_pills`
fails under strict CSP or requires a second component. Check 0.11.0
separately and identify behavior that needs a newer build.

## Acceptance

Check the SSR markup, CLI template parity, generated fixtures,
`npm run verify` and `npm run verify:runtime-interactions -- --csp`.
Include a refusal, a focus transfer, wrapped navigation and a reset
after the options change. Exercise optimized Pages, localized copies,
scoped CSS, keyboard and touch in both directions and languages.
