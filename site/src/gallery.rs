//! Static diagrams keep the catalog links free of interactive descendants.
use dioxus::prelude::*;
use dioxus_shadcn::{NativeSelect, NativeSelectOption};

use crate::Route;
use crate::catalog::CATEGORIES;
use crate::i18n::{self, SiteLang, use_site_lang};

#[component]
pub fn Gallery() -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;
  let mut category = use_signal(|| "all".to_string());
  let mut list = use_signal(|| false);
  let selected = category();
  let groups = CATEGORIES.iter().filter(|c| selected == "all" || selected == c.id);
  let count: usize = groups.clone().map(|c| c.components.len()).sum();
  let layout = if list() {
    "grid gap-x-4 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4"
  } else {
    "grid grid-cols-2 gap-x-3 gap-y-5 @max-[16rem]:grid-cols-1 sm:grid-cols-3 sm:gap-x-5 md:grid-cols-4 lg:grid-cols-5"
  };
  rsx! {
    div { class: "@container mt-8", "data-site-gallery": "",
      div { class: "flex flex-wrap items-center justify-between gap-3",
        h2 { id: "catalog", tabindex: "-1", class: "scroll-mt-20 text-2xl font-semibold tracking-tight @max-[12rem]:text-xl", "aria-live": "polite",
          if zh { "{count} 个组件" } else { "{count} components" }
        }
        div { class: "flex max-w-full flex-wrap items-center gap-3",
          NativeSelect {
            class: "h-10 w-40 max-w-full",
            "aria-label": if zh { "组件分类" } else { "Component category" },
            on_value_change: move |value| category.set(value),
            NativeSelectOption { value: "all", selected: selected == "all",
              if zh { "全部分类" } else { "All categories" }
            }
            for group in CATEGORIES {
              NativeSelectOption { key: "{group.id}", value: group.id, selected: selected == group.id,
                "{i18n::category_label(lang, group.id, group.label)}"
              }
            }
          }
          div { class: "flex rounded-lg bg-muted p-0.5",
            for (compact, label, path) in [
              (false, if zh { "网格视图" } else { "Grid view" }, "M2 2h6v6H2zM12 2h6v6h-6zM2 12h6v6H2zM12 12h6v6h-6z"),
              (true, if zh { "列表视图" } else { "List view" }, "M2 4h1M7 4h11M2 10h1M7 10h11M2 16h1M7 16h11"),
            ] {
              button {
                key: "{compact}",
                class: "grid size-9 place-items-center rounded-md hover:bg-background/50 aria-pressed:bg-background aria-pressed:shadow-sm focus-visible:outline-2",
                r#type: "button",
                title: label,
                "aria-label": label,
                "aria-pressed": if list() == compact { "true" } else { "false" },
                onclick: move |_| list.set(compact),
                svg { view_box: "0 0 20 20", class: "size-4", stroke: "currentColor", stroke_width: "1.8",
                  fill: "none", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
                  path { d: path }
                }
              }
            }
          }
        }
      }
      for group in groups {
        section { key: "{group.id}", class: "mt-6 mb-10",
          h3 { class: "mb-3 text-sm font-semibold text-muted-foreground", "{i18n::category_label(lang, group.id, group.label)}" }
          ul { class: layout,
            for component in group.components {
              li { key: "{component.slug}", class: "min-w-0",
                Link {
                  class: "group flex min-h-10 flex-col justify-center gap-2 rounded-lg text-sm font-medium underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-4",
                  to: Route::ComponentPage { slug: component.slug.into() },
                  if !list() {
                    if let Some((fill, lines)) = diagram(component.slug) {
                      span { class: "grid h-24 place-items-center rounded-xl bg-muted/70 group-hover:ring-2 group-hover:ring-foreground sm:h-28",
                        svg {
                          class: "h-16 w-full max-w-32 px-2", view_box: "0 0 96 56", "aria-hidden": "true",
                          path { d: fill, fill: "var(--site-ink)", fill_rule: "evenodd" }
                          path { d: lines, fill: "none", stroke: "currentColor", stroke_width: "2",
                            stroke_linecap: "round", stroke_linejoin: "round" }
                        }
                      }
                    }
                  }
                  "{i18n::component_title(lang, component.slug, component.title)}"
                }
              }
            }
          }
        }
      }
    }
  }
}

// In a 96 × 56 view box, draw the active part in color and the structure in ink.
#[rustfmt::skip]
fn diagram(slug: &str) -> Option<(&'static str, &'static str)> {
  Some(match slug {
    // Actions
    "button" => ("M26 14h44q6 0 6 6v16q0 6-6 6H26q-6 0-6-6V20q0-6 6-6M32 26h32v4H32Z", "M65 36l4 15 4-6 6-3z"),
    "button-group" => ("M34 15h28v26H34zM43 26h10v4H43z", "M34 15H14q-4 0-4 4v18q0 4 4 4h20M62 15h20q4 0 4 4v18q0 4-4 4H62M25 24l-4 4 4 4m46-8 4 4-4 4"),
    "command" => ("M18 25h60v10H18zM22 29h4v2h-4zM30 29h21v2H30Z", "M15 7h66v42H15zM15 21h66M29 13a3 3 0 1 1-6 0 3 3 0 1 1 6 0l3 4M39 14h23M23 41h3m6 0h15"),
    "fab" => ("M59 38a13 13 0 1 0 26 0 13 13 0 1 0-26 0M70 31h4v5h5v4h-5v5h-4v-5h-5v-4h5z", "M51 45H14V7h65v11M21 16h26M21 23h14"),
    "kbd" => ("M51 12h29v30H51zM59 20h3v7l7-7h4l-8 8 8 8h-4l-7-7v7h-3Z", "M16 12h29v30H16zM16 42v3h29v-3m6 0v3h29v-3M27 24h7v7h-7v-9a3 3 0 1 0-3 2h13a3 3 0 1 0-3-3v13a3 3 0 1 0 3-3H24a3 3 0 1 0 3 3z"),
    "swap" => ("M17 18h46V9l17 12-17 12v-9H17z", "M78 39H24m8-8-9 8 9 8"),
    "theme-controller" => ("M21 29a15 15 0 0 0 30 0 15 15 0 0 0-30 0M36 18a11 11 0 0 0 0 22Z", "M57 16h17v9H57zM57 33h17v9H57z"),
    "toggle" => ("M31 11h34v34H31zM42 18h8q11 0 6 9 7 11-6 11h-8zM46 22v4h5q4-2 0-4zM46 30v4h6q4-2 0-4z", "M36 49h24"),
    "toggle-group" => ("M10 15h24v26H10zM15 22h14v2H15zM15 27h9v2h-9zM15 32h14v2H15Z", "M39 23h16m-13 5h10m-13 5h16m11-10h16m-10 5h10m-16 5h16"),
    "toolbar" => ("M14 18h20v20H14zM18 27h12v2H18zm5-5h2v12h-2z", "M9 13h78v30H9zM41 20v16M50 24h10m-5 0v9m-4 0h8m11-9h9l-4.5 6z"),
    // Forms
    "calendar" => ("M26 20h8v6h-8zm12 0h8v6h-8zm12 0h8v6h-8zm12 0h8v6h-8zm-36 10h8v6h-8zm12-2h10v10H38zm12 2h8v6h-8zm12 0h8v6h-8zM26 40h8v4h-8zm12 0h8v4h-8z", "M19 8h58v42H19zM19 15h58M32 5v6M64 5v6"),
    "checkbox" => ("M13 18h20v20H13zM16 28l3-3 3 3 6-6 3 3-9 9z", "M42 25h39m-39 7h23"),
    "color-picker" => ("M19 10h43v36H19zM35 24a5 5 0 1 0 10 0 5 5 0 1 0-10 0M70 10h6v36h-6z", "M66 35h14M40 23v2"),
    "date-picker" => ("M16 20h15v16H16zM18 25h11v8H18Z", "M10 15h76v26H10zM39 28h19m10-3 5 5 5-5"),
    "date-time-picker" => ("M54 33a16 16 0 1 0 32 0 16 16 0 1 0-32 0M68 22h4v10l7 4-2 3-9-5Z", "M48 44H13V9h48v4M13 18h38m-29 9h5m7 0h5m-17 8h5m7 0h5M25 6v6M48 6v6"),
    "field" => ("M14 10h27v5H14zM14 44h50v2H14z", "M14 21h68v17H14zM21 26v7"),
    "file-input" => ("M12 18h30v20H12zM25 33v-7h-5l7-5 7 5h-5v7Z", "M8 14h80v28H8zM49 28h29"),
    "filter" => ("M11 18h36q10 10 0 20H11q-10-10 0-20M16 26h18v4H16Z", "M68 18h12a10 10 0 0 1 0 20H68a10 10 0 0 1 0-20M70 24l8 8m0-8-8 8"),
    "input" => ("M23 20h3v16h-3zM29 25h23v5H29Z", "M17 15h62q6 0 6 6v14q0 6-6 6H17q-6 0-6-6V21q0-6 6-6"),
    "input-group" => ("M62 14h24v28H62zM66 27h11l-4-4 2-2 7 7-7 7-2-2 4-4H66z", "M59 14H10v28h49M29 26a5 5 0 1 1-10 0 5 5 0 1 1 10 0l5 6M40 28h12"),
    "input-otp" => ("M13 28a4 4 0 1 0 8 0 4 4 0 1 0-8 0m20 0a4 4 0 1 0 8 0 4 4 0 1 0-8 0M57 21h2v14h-2z", "M9 16h16v24H9zM29 16h16v24H29zM50 16h16v24H50zM70 16h16v24H70z"),
    "label" => ("M16 15h36v7H16zM58 14h4v9h-4zm-3 3h10v3H55Z", "M16 40V29h64v11"),
    "native-select" => ("M63 24h14l-7 8Z", "M11 15h74v26H11zM21 28h24M56 15v26"),
    "number-input" => ("M35 18h26v20H35zM47 22h3v12h-3v-8l-3 1v-3z", "M11 15h74v26H11zM18 28h10m40 0h10m-5-5v10"),
    "radio-group" => ("M17 17a6 6 0 1 0 12 0 6 6 0 1 0-12 0", "M14 17a9 9 0 1 0 18 0 9 9 0 1 0-18 0M14 39a9 9 0 1 0 18 0 9 9 0 1 0-18 0M41 17h37M41 39h24"),
    "rating" => ("M22 16l4 8 9 1-7 7 2 9-8-5-8 5 2-9-7-7 9-1zM48 16l4 8 9 1-7 7 2 9-8-5-8 5 2-9-7-7 9-1z", "M74 16l4 8 9 1-7 7 2 9-8-5-8 5 2-9-7-7 9-1z"),
    "select" => ("M20 29h56v10H20zM25 33h22v2H25Z", "M17 6h62v15H17zM24 14h25m15-2 4 4 4-4M17 26v23h62V26M25 44h23m16-10 2 2 5-5"),
    "slider" => ("M10 25h42a10 10 0 1 1 0 6H10zM57 28a5 5 0 1 0 10 0 5 5 0 1 0-10 0", "M75 28h11"),
    "switch" => ("M39 14h18a14 14 0 1 1 0 28H39a14 14 0 1 1 0-28M47 28a10 10 0 1 0 20 0 10 10 0 1 0-20 0", "M32 28l3 3 6-7"),
    "tags-input" => ("M16 20h29v16H16zM21 26h12v4H21Z", "M9 14h78v28H9zM52 20h18v16H52zm6 5 6 6m0-6-6 6M77 22v12"),
    "textarea" => ("M22 18h51v4H22zm0 9h30v4H22z", "M14 10h68v36H14zM68 40l8-8m-2 8 2-2"),
    "validator" => ("M13 37h4v8h-4zm0 10h4v3h-4zm10-7h40v4H23z", "M12 9h72v21H12zM21 20h26m19-4 7 7m0-7-7 7"),
    // Overlays
    "alert-dialog" => ("M33 13l9 16H24zM32 20h2v5h-2zM54 35h16v7H54Z", "M17 7h62v42H17zM48 20h20M37 38h10"),
    "combobox" => ("M16 24h64v12H16zM25 29h29v2H25Z", "M13 5h70v46H13zM13 20h70M28 11a3 3 0 1 0-6 0 3 3 0 1 0 6 0l3 4M36 12h18M25 43h25m16-13 3 2 5-6"),
    "context-menu" => ("M43 16h40v35H43zM50 23h21v3H50zm0 9h14v3H50zm0 9h25v3H50z", "M37 45H9V7h55v4M24 17l3 16 4-6 7-3z"),
    "dialog" => ("M49 34h19v7H49zM27 16h22v4H27Z", "M20 9h56v38H20zM28 26h28m9-11 5 5m0-5-5 5M9 15v26M87 15v26"),
    "drawer" => ("M13 24h70v24H13zM39 28h18v3H39zM21 36h30v4H21Z", "M13 19V8h70v11M48 20v-7m-4 4 4-4 4 4"),
    "dropdown" => ("M23 5h50v14H23zM58 10h9l-4 5Z", "M23 24h50v27H23zM30 31h30M30 38h21M30 45h26"),
    "hover-card" => ("M16 8h64v27H16zM24 21a6 6 0 1 0 12 0 6 6 0 1 0-12 0M42 17h23v3H42zm0 6h30v3H42z", "M29 44h22m-22 4h22m8-9 1 12 5-5 6-2z"),
    "menubar" => ("M32 10h24v10H32zM36 14h15v2H36Z", "M8 7h80v16H8zM15 15h10m39 0h16M32 27v22h35V27M40 33h20M40 41h12"),
    "popover" => ("M28 41h40v11H28z", "M18 5h60v26H53l-5 6-5-6H18zM26 14h36M26 22h19"),
    "sheet" => ("M51 6h31v44H51zM56 12h16v4H56zm0 9h20v2H56zm0 5h13v2H56z", "M45 6H14v44h31m-6-22H25m5-5-5 5 5 5"),
    "tooltip" => ("M23 8h50v18H54l-6 7-6-7H23zM32 15h32v4H32Z", "M48 37a6 6 0 1 0 .01 0M48 42v4"),
    // Navigation
    "breadcrumb" => ("M66 24h22v8H66Z", "M8 28h12m9-5 5 5-5 5m12-5h8m5-5 5 5-5 5"),
    "code-tabs" => ("M15 9h28v12H15zM21 14h15v2H21Z", "M50 15h16M15 24h66v22H15zM39 30l-6 5 6 5m17-10 6 5-6 5m-6-11-5 12"),
    "dock" => ("M40 15h16v17H40zm5 28h6v3h-6z", "M37 22H10v17h76V22H60M19 30h9m41 0h8"),
    "link" => ("M30 26h36v4H30Z", "M40 20q-3-8-12-5L15 22q-10 7 0 16 5 4 12 1l10-5M56 36q3 8 12 5l13-7q10-7 0-16-5-4-12-1l-10 5"),
    "megamenu" => ("M12 7h23v7H12zM17 25h9v7h-9zm0 11h9v7h-9zM52 25h9v7h-9zm0 11h9v7h-9z", "M44 11h12m9 0h17M10 19h76v30H10zM31 28h12m-12 11h9m26-11h12m-12 11h9"),
    "menu" => ("M20 20h56v14H20zM28 26h24v3H28Z", "M28 12h34M28 42h26m10-18 4 3-4 3"),
    "navbar" => ("M15 21h14v14H15zM64 23h16v10H64Z", "M8 15h80v26H8zM35 28h8m5 0h8"),
    "navigation-menu" => ("M9 23h18v5H9zm0 12h25v3H9Z", "M31 24l3 3 3-3m6 2h13m4-2 3 3 3-3m7 2h12"),
    "pagination" => ("M37 17h22v22H37zM44 24l3-2h4v12h-3v-9l-4 2z", "M24 22l-6 6 6 6m48-12 6 6-6 6"),
    "sidebar" => ("M12 8h23v40H12Z M16 13h13v5H16zm0 11h11v2H16zm0 6h15v2H16zm0 6h8v2h-8z", "M40 8h44v40H40zM46 15h13m-13 8h31"),
    "steps" => ("M9 23a8 8 0 1 0 16 0 8 8 0 1 0-16 0m3 0 2-2 3 3 5-5 2 2-7 7zM40 23a8 8 0 1 0 16 0 8 8 0 1 0-16 0", "M29 23h7m24 0h7m4 0a8 8 0 1 0 16 0 8 8 0 1 0-16 0M11 40h12m19 0h12m19 0h12"),
    "tabs" => ("M14 17h23v21H14zM20 26h11v3H20Z", "M10 13h76v29H10zM45 28h12m9 0h12"),
    "tree" => ("M16 7h24v7H16zM32 23h31v7H32zM32 39h46v7H32z", "M21 18v25h6m-6-16h6"),
    // Layout
    "accordion" => ("M18 21h59v14H18zM25 26h26v3H25zM63 30l5-5 5 5Z", "M18 10h33m14 0 3 3 3-3m-53 34h23m24-1 3 3 3-3"),
    "aspect-ratio" => ("M26 39l14-18 10 12 6-7 14 13Z M58 19a4 4 0 1 0 8 0 4 4 0 1 0-8 0", "M15 9h66v38H15z"),
    "aura" => ("M34 28a14 14 0 1 0 28 0 14 14 0 1 0-28 0M39 28a9 9 0 1 0 18 0 9 9 0 1 0-18 0", "M29 28a19 19 0 1 0 38 0 19 19 0 1 0-38 0M23 28a25 25 0 0 1 25-25m25 25a25 25 0 0 1-25 25"),
    "card" => ("M25 12h46v14H25zM52 39h19v6H52Z", "M24 6h48q5 0 5 5v34q0 5-5 5H24q-5 0-5-5V11q0-5 5-5M26 32h26m-26 7h13"),
    "carousel" => ("M29 10h38v33H29zM36 37l10-13 5 5 4-4 7 12Z", "M23 15H9v23h14M73 15h14v23H73M40 49h1m5 0h5m5 0h1"),
    "collapsible" => ("M16 12h64v13H16zM22 17h27v3H22Z", "M65 17l4 4 4-4M23 33h44m-44 8h30"),
    "direction" => ("M58 10h21v34H58zm-6 15H27v-8L13 27l14 10v-8h25z", "M18 9h29M18 45h29"),
    "footer" => ("M12 34h72v13H12zM19 39h15v3H19zm28 0h10v3H47zm17 0h11v3H64z", "M12 29V9h72v20M20 17h28"),
    "hero" => ("M16 18h30v7H16zM16 34h20v6H16zM55 15h25v26H55Z", "M9 9h78v38H9zM17 29h22"),
    "indicator" => ("M58 13a8 8 0 1 0 16 0 8 8 0 1 0-16 0", "M52 13H28v34h38V26M38 30h17m-17 6h10"),
    "item" => ("M15 19h18v18H15z", "M9 13h78v30H9zM41 24h23m-23 8h16m16-8 4 4-4 4"),
    "join" => ("M58 15h26v26H58zM66 26h10v4H66Z", "M58 15H12v26h46M21 28h23"),
    "mask" => ("M48 6l20 11v22L48 50 28 39V17zM34 37l12-15 8 10 4-4 5 9Z", "M20 17V6h12m32 44h12V39"),
    "mockup" => ("M16 12h64v9H16zM20 15h3v3h-3zm6 0h3v3h-3zm6 0h3v3h-3z", "M12 8h72v40H12zM23 28l5 5-5 5m10 0h14"),
    "resizable" => ("M40 19h12v18H40zM44 23h4v10h-4z", "M12 9h72v38H12zM46 9v7m0 24v7M33 28H21l4-4m-4 4 4 4m34-4h12l-4-4m4 4-4 4"),
    "scroll-area" => ("M73 11h5v19h-5z", "M15 6h66v44H15zM22 15h37m-37 8h43m-43 8h26m-26 8h35"),
    "separator" => ("M12 26h72v4H12z", "M23 16h39M23 40h51"),
    "stack" => ("M21 8h54v29H21zM30 17h25v4H30zm0 8h37v3H30Z", "M26 42h44M32 48h32"),
    // Data display
    "avatar" => ("M28 28a20 20 0 1 0 40 0 20 20 0 1 0-40 0M41 22a7 7 0 1 0 14 0 7 7 0 1 0-14 0M36 39q12-15 24 0-12 10-24 0", "M73 16q7 12 0 24"),
    "badge" => ("M33 17h30a11 11 0 0 1 0 22H33a11 11 0 0 1 0-22M42 26h23v4H42Z", "M31 28h4"),
    "chart" => ("M23 28h10v14H23zm18-17h10v31H41zm18 8h10v23H59Z", "M14 9v38h68"),
    "countdown" => ("M13 14h29v28H13zM54 14h29v28H54zM21 20h13v16H21zM25 24h5v8h-5zM62 20h14v9H66v3h10v4H62v-10h10v-2H62z", "M48 23v1m0 8v1"),
    "data-table" => ("M13 8h70v10H13zM19 12h13v2H19zM63 11h10l-5 5zM13 31h70v6H13z", "M13 20v27h70V20M33 21v22M57 21v22M14 27h68"),
    "diff" => ("M14 10h31v36H14zM19 37l14-15 8 10v5Z", "M51 6v44M56 10h26v36H56m0-15 8-9 11 15H56"),
    "empty" => ("M23 31h16l5 6h9l5-6h15v14H23Z", "M23 26l10-13h30l10 13M48 18v10m-5-5h10"),
    "hover-3d" => ("M21 12l52-7v43l-52-6Z M30 19l28-3v4l-28 3zM30 28h21v3H30z", "M16 17v29l52 6"),
    "hover-gallery" => ("M23 10h40v36H23zM29 39l11-17 7 8 5-6 7 15Z", "M69 10h7v36h-7zM82 10h5v36h-5zM9 10h8v36H9Z"),
    "progress" => ("M15 24h42v8H15z", "M16 20h64a8 8 0 1 1 0 16H16a8 8 0 0 1 0-16"),
    "radial-progress" => ("M48 6a22 22 0 1 1-22 22h6a16 16 0 1 0 16-16z", "M42 32l12-9m-11 1h1m8 8h1"),
    "stat" => ("M15 21h32v14H15zM56 33l9-10 6 4 8-10v8l-8 9-6-4-9 10Z", "M16 13h17M16 42h27"),
    "table" => ("M14 9h68v9H14Z", "M14 20v27h68V20M35 20v27m22-27v27M14 28h68M14 37h68"),
    "text-rotate" => ("M33 20h41v16H33zM39 26h29v4H39Z", "M10 28h16m13-17h22M39 45h27m14-20 4 4 4-4"),
    "timeline" => ("M25 10a5 5 0 1 0 10 0 5 5 0 1 0-10 0M25 28a5 5 0 1 0 10 0 5 5 0 1 0-10 0M25 46a5 5 0 1 0 10 0 5 5 0 1 0-10 0", "M30 16v6m0 12v6M44 10h30M44 28h21M44 46h26"),
    "typography" => ("M15 10h26v5H31v24h-6V15H15Z", "M48 15h33M48 23h24M48 31h30M48 39h18"),
    // Feedback
    "alert" => ("M15 28a9 9 0 1 0 18 0 9 9 0 1 0-18 0M23 22h2v7h-2zm0 9h2v3h-2z", "M9 14h78v28H9zM40 24h23M40 32h37"),
    "loading" => ("M39 28a9 9 0 1 0 18 0 9 9 0 1 0-18 0", "M17 28a6 6 0 1 0 12 0 6 6 0 1 0-12 0M67 28a6 6 0 1 0 12 0 6 6 0 1 0-12 0"),
    "skeleton" => ("M13 28a12 12 0 1 0 24 0 12 12 0 1 0-24 0M43 19h38v7H43zm0 11h27v7H43z", "M50 35l9-14"),
    "sonner" => ("M19 22h58v25H19Z M27 29h21v4H27zm0 8h39v3H27Z", "M25 16h46M31 10h34"),
    "spinner" => ("M28 28a20 20 0 0 1 40 0h-6a14 14 0 0 0-28 0z", "M65 32a17 17 0 0 1-33 0"),
    "status" => ("M23 28a7 7 0 1 0 14 0 7 7 0 1 0-14 0", "M18 28a12 12 0 1 0 24 0 12 12 0 1 0-24 0M51 28h25"),
    "toast" => ("M34 28h52v20H34Z M40 33h21v3H40zm0 7h29v2H40Z", "M27 48H10V8h76v13M74 34l6 6m0-6-6 6"),
    // Messaging
    "attachment" => ("M23 16h16l6 6v18H23zM35 18v7h7Z", "M15 9h66v38H15zM51 25h20M51 33h12"),
    "bubble" => ("M20 11h56v29H37L20 48Z M30 20h34v4H30Z M30 28h22v4H30Z", "M81 17v28H42"),
    "marker" => ("M34 21h28v14H34zM40 27h16v2H40Z", "M9 28h20m38 0h20"),
    "message" => ("M10 17a8 8 0 1 0 16 0 8 8 0 1 0-16 0M32 21h51v23H32zM39 27h35v3H39zm0 7h21v3H39z", "M33 13h23m9 0h8"),
    "message-scroller" => ("M15 8h38v10H15zm28 15h38v10H43zm-28 15h26v10H15z", "M65 38v12m-5-5 5 5 5-5"),
    _ => return None,
  })
}
