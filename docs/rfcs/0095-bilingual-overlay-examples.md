# RFC 0095: Bilingual Overlay Examples

- Status: Accepted for M240
- Baseline: `5b9dd26c` on the 0.11 development branch, Dioxus 0.7.10
- Work: [M240](../../TODOs.md#m240-bilingual-overlay-examples)

## Problem

In the M239 Pages build all 182 titles change when the reader switches to
Chinese. All nine examples on Dialog, AlertDialog, Drawer and Sheet retain
English controls. A reader who renames a project sees “Project” under a
Chinese title. Several close buttons expose only “×” to screen readers.
The install check requires identical Web entries in both languages, even
when the reader wants the Chinese preview in their application.

## Design for this version

Mark individual bilingual demos with `(zh)` in the existing example list.
Use one optional Boolean prop, defaulting to English. Pass it to the live
demo and print `DialogFormDemo { zh: true }` in the Chinese Web entry.
Keep `DialogFormDemo {}` in English, including when the reader chooses
a density. Keep one Rust file per demo, the same imports, the same feature
list and the same CLI commands in both languages. A consumer can select
the language without importing the site, a locale loader or any extra
component. Unmarked examples retain their zero-argument functions.

Keep control state independent of display text. For example, an action
selected in Chinese should have an English label after switching back.
Preserve the exact name, keyword, workspace identifier and URL. Never
key the example by language. Give icon-only buttons a localized accessible
name. Keep the existing component and CLI APIs.

A site-only dictionary would make pasted examples depend on the site.
There are two supported site languages today. Revisit the Boolean when
`sed -n '/^pub enum SiteLang {/,/^}/p' site/src/i18n.rs | grep -Ev '^  (En|Zh),' | grep -Eq '^  [A-Z]'`
exits zero. Review further demos using visible controls and their actual
meaning. A product name or sample data can be the same in both languages.

## Acceptance

1. Rename a project, switch language and density, and copy both installation
   modes. Check the terms and share flows, including copy feedback and
   accessible close buttons. Compile the copied examples independently.
2. Check deletion, cancellation and typed confirmation. Confirm that the
   action stays disabled for a wrong identifier. Switch languages after
   each outcome and verify the translated status.
3. Check all four Sheet edges, filtering, the daily goal and quick actions.
   Verify focus return, 320 px layouts, clipboard equality with the
   displayed text and source parity. Run both installation modes and the
   optimized site with strict CSP. Record cost and platform limits.

Use `npm run verify:site -- --navigation` for the interaction checks,
`npm run verify:example-installs -- --clipboard` with the module names
and again with `--copy` for the isolated installs. See the
[quality gates](../quality-gates.md#isolated-site-examples) for running
the pasted Web applications.

## Dialog findings

The original Chinese trigger lookup failed on the M239 Pages artifact.
In the first translated form, **复制** occupied two lines at 320 × 568
in Touch density. The page width still matched the viewport. The URL
field now shrinks before the button. The browser check measures text
lines both before and after copying, checks a 200-character project name,
and verifies translated fallback instructions when writes are denied.
With English defaults and explicit Chinese props the same source builds
in both modes. DataTable users serves as an unchanged example in the
clipboard comparison.
