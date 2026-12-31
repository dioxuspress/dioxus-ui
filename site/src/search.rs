use dioxus::prelude::*;
use dioxus_shadcn::{
  Command, CommandEmpty, CommandInput, CommandItem, CommandList, CommandStatus, Dialog,
  DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogTitle, DialogTrigger,
  command_matches,
};

use crate::Route;
use crate::blocks::BLOCKS;
use crate::catalog::CATEGORIES;
use crate::examples::EXAMPLES;
use crate::i18n::{self, SiteLang, use_site_lang};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
function shortcut(event) {
  if (event.defaultPrevented || event.isComposing || event.keyCode === 229 ||
      event.repeat || event.altKey || event.shiftKey || !(event.ctrlKey || event.metaKey) ||
      event.key.toLowerCase() !== "k") return;
  const el = event.target;
  if (el.isContentEditable || el.closest?.('input, textarea, select, [role="textbox"]') ||
      document.querySelector('[aria-modal="true"]:not([hidden])')) return;
  event.preventDefault();
  // Preserve the element that invoked the shortcut for Dialog's focus return.
  document.getElementById("site-search")?.click();
}
export function listen() { document.addEventListener("keydown", shortcut); }
export function stop() { document.removeEventListener("keydown", shortcut); }
"#)]
extern "C" {
  fn listen();
  fn stop();
}

#[component]
pub fn Search() -> Element {
  let lang = use_site_lang()();
  let zh = lang == SiteLang::Zh;
  let mut open = use_signal(|| false);
  let label = if zh { "搜索组件和区块" } else { "Search components and blocks" };
  #[cfg(target_arch = "wasm32")]
  {
    use_effect(listen);
    use_drop(stop);
  }

  rsx! {
    Dialog { open: open(), on_open_change: move |value| open.set(value),
      DialogTrigger {
        id: "site-search",
        class: "inline-flex size-9 shrink-0 items-center justify-center gap-3 @max-[18em]/site:size-[44px] rounded-md text-sm hover:bg-accent hover:text-accent-foreground @[64em]/site:w-auto @[64em]/site:border @[64em]/site:border-border @[64em]/site:px-3",
        "aria-label": label,
        "aria-keyshortcuts": "Control+K Meta+K",
        svg {
          view_box: "0 0 24 24", class: "size-4", fill: "none", stroke: "currentColor",
          stroke_width: "2", stroke_linecap: "round", "aria-hidden": "true",
          circle { cx: "10", cy: "10", r: "7" }
          path { d: "m15 15 6 6" }
        }
        span { class: "hidden @[64em]/site:inline", if zh { "搜索" } else { "Search" } }
        kbd { class: "hidden font-mono text-xs @[64em]/site:inline", "⌘K" }
      }
      DialogOverlay {}
      DialogContent { class: "top-[12dvh] w-[calc(100%-2rem)] bottom-auto gap-0 overflow-hidden p-0",
        DialogTitle { class: "sr-only", "{label}" }
        DialogDescription { class: "sr-only",
          if zh { "用方向键选择，回车打开，Esc 关闭。" } else { "Move with arrow keys, open with Enter or close with Escape." }
        }
        if open() {
          Results { lang, on_choose: move |route: Route| {
            open.set(false);
            navigator().push(route);
            #[cfg(target_arch = "wasm32")]
            crate::focus_section("site-main");
          } }
        }
      }
    }
  }
}

#[component]
fn Results(lang: SiteLang, on_choose: EventHandler<Route>) -> Element {
  let zh = lang == SiteLang::Zh;
  let mut query = use_signal(String::new);
  let needle = query().trim().to_lowercase();
  let matches = |label: &str| command_matches(label, &needle);
  let mut hits = Vec::new();
  for category in CATEGORIES {
    for component in category.components {
      let slug = component.slug;
      let title = |lang| i18n::component_title(lang, slug, component.title);
      let group = i18n::category_label(lang, category.id, category.label);
      let localized = title(SiteLang::Zh);
      let exact = slug == needle
        || component.title.eq_ignore_ascii_case(&needle)
        || localized.ends_with(&format!(" {needle}"));
      let rank = if exact {
        0
      } else if matches(slug) || matches(localized) {
        1
      } else if matches(group)
        || EXAMPLES.iter().any(|e| {
          e.slug == slug
            && (matches(e.title) || matches(i18n::example_title(SiteLang::Zh, e.title)))
        })
      {
        2
      } else {
        continue;
      };
      hits.push((rank, "component", slug, title(lang), group));
    }
  }
  for block in BLOCKS {
    let title = |lang| i18n::block_title(lang, block.slug, block.title);
    if matches(block.slug) || matches(title(SiteLang::Zh)) {
      let rank = usize::from(block.slug != needle);
      hits.push((rank, "block", block.slug, title(lang), if zh { "区块" } else { "Block" }));
    }
  }
  hits.sort_by_key(|hit| hit.0);
  let count = hits.len();
  rsx! {
    Command {
      on_select: move |value: String| {
        if let Ok(route) = value.parse::<Route>() {
          on_choose.call(route);
        }
      },
      div { class: "flex border-b border-border",
        label { class: "min-w-0 flex-1",
          span { class: "sr-only", if zh { "搜索" } else { "Search" } }
          CommandInput {
            class: "h-12 text-base",
            placeholder: if zh { "搜索组件和区块…" } else { "Search components and blocks…" },
            value: query(),
            oninput: move |event: FormEvent| query.set(event.value()),
          }
        }
        DialogClose {
          class: "static me-1 inline-flex size-12 shrink-0 items-center justify-center rounded-[min(var(--radius),4px)] text-xl focus-visible:outline-hidden focus-visible:-outline-offset-2 focus-visible:ring-inset",
          span { class: "sr-only", if zh { "关闭搜索" } else { "Close search" } }
          span { "aria-hidden": "true", "×" }
        }
      }
      CommandStatus { if zh { "{count} 个结果" } else { "{count} results" } }
      if count == 0 {
        CommandEmpty { if zh { "没有匹配结果" } else { "No results" } }
      }
      CommandList { class: "@container max-h-[min(55dvh,24rem)] p-1",
        for (_, kind, slug, title, group) in hits {
          CommandItem {
            key: "{kind}-{slug}",
            id: "search-{kind}-{slug}",
            value: "/{kind}s/{slug}",
            class: "min-h-11 cursor-pointer flex-col items-start justify-between gap-x-3 gap-y-1 wrap-anywhere @[16em]:flex-row @[16em]:items-center",
            span { "{title}" }
            span { class: "text-xs @[16em]:text-end", "{group}" }
          }
        }
      }
    }
  }
}
