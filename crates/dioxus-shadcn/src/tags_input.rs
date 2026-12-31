//! Tags input: collects a list of short values, such as topics or email recipients,
//! shown as removable chips.

use crate::density::{density_control_class, use_density, with_density};
use dioxus::core::AttributeValue;
use dioxus::prelude::*;
use dioxus_shadcn_core::{UiDensity, classes, merge_classes};
use std::rc::Rc;

const TAGS_INPUT_BASE_CLASS: &str = "flex min-h-10 w-full min-w-0 flex-wrap items-center gap-1.5 rounded-md border bg-background px-2 py-1.5 text-sm transition-colors focus-within:ring-2";
const TAGS_INPUT_LIST_CLASS: &str = "flex max-w-full min-w-0 flex-wrap gap-1.5";
const TAGS_INPUT_TAG_CLASS: &str = "inline-flex max-w-full items-center gap-1 rounded-md bg-secondary py-0.5 ps-2 pe-1 text-xs font-medium text-secondary-foreground";
const TAGS_INPUT_REMOVE_CLASS: &str = "inline-flex size-4 shrink-0 items-center justify-center rounded-[min(var(--radius-sm),4px)] text-secondary-foreground hover:bg-background/60 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-secondary-foreground disabled:pointer-events-none";
const TAGS_INPUT_FIELD_CLASS: &str = "min-w-[min(6rem,100%)] flex-1 bg-transparent py-0.5 outline-hidden placeholder:text-muted-foreground disabled:cursor-not-allowed";

/// Classes for the field: base classes, the invalid or normal border and focus ring,
/// then `class` merged over them.
pub fn tags_input_class(invalid: bool, class: &str) -> String {
  let invalid_class = if invalid {
    "border-destructive focus-within:ring-destructive"
  } else {
    "border-input focus-within:ring-[color:var(--dxui-focus,var(--foreground))]"
  };

  merge_classes(classes([Some(TAGS_INPUT_BASE_CLASS), Some(invalid_class)]), class)
}

fn tags_input_add(tags: &mut Vec<String>, draft: &str) {
  let tag = draft.trim();
  if !tag.is_empty() && !tags.iter().any(|existing| existing == tag) {
    tags.push(tag.to_string());
  }
}

/// Typed or pasted text with commas: every segment before the last comma
/// becomes a tag, and the rest stays as the draft.
fn tags_input_commit(tags: &[String], text: &str) -> (Vec<String>, String) {
  let Some((complete, draft)) = text.rsplit_once(',') else {
    return (tags.to_vec(), text.to_string());
  };
  let mut next = tags.to_vec();
  for segment in complete.split(',') {
    tags_input_add(&mut next, segment);
  }
  (next, draft.trim_start().to_string())
}

fn tags_input_remove(tags: &[String], index: usize) -> Vec<String> {
  tags
    .iter()
    .enumerate()
    .filter(|(position, _)| *position != index)
    .map(|(_, tag)| tag.clone())
    .collect()
}

/// Tags as removable chips before a text input. Enter or a comma adds the
/// draft, Backspace in an empty input removes the last tag, and changes call
/// `on_tags_change`. Each remove button is named "{remove_label} {tag}".
/// After keyboard removal, focus returns to the input when the parent drops the tag.
/// While an IME is composing, the draft and editing keys stay with the IME.
/// Other attributes, such as `id`, `placeholder`, and `aria-label`, go to
/// the input.
#[component]
pub fn TagsInput(
  tags: Vec<String>,
  #[props(default)] disabled: bool,
  #[props(default)] invalid: bool,
  #[props(default = "Remove".to_string())] remove_label: String,
  #[props(default)] class: String,
  #[props(default)] on_tags_change: Option<EventHandler<Vec<String>>>,
  #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
  let class = tags_input_class(invalid, &class);
  let density = use_density();
  // The remove targets must occupy their own space when rows wrap.
  let remove_class = with_density(
    if density == UiDensity::Touch { "min-h-[48px] min-w-[48px]" } else { "" },
    TAGS_INPUT_REMOVE_CLASS,
  );
  let mut draft = use_signal(String::new);
  let mut composing = use_signal(|| false);
  let mut editor = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
  // Dioxus queues a mount per listener. Share one so the caller runs only once.
  let mut attributes = attributes;
  let caller = attributes
    .iter()
    .position(|attr| attr.name == "onmounted")
    .map(|index| attributes.remove(index).value);
  attributes.push(Attribute::new(
    "onmounted",
    AttributeValue::listener(move |event: Event<dioxus::html::PlatformEventData>| {
      editor.set(Some(Rc::new(event.data.as_ref().into())));
      if let Some(AttributeValue::Listener(handler)) = &caller {
        handler.call(event.into_any());
      }
    }),
    None,
    false,
  ));

  let mut keyboard = use_hook(|| CopyValue::new(false));
  let mut pending = use_hook(|| CopyValue::new(None::<String>));
  let mut cancel = move || {
    keyboard.set(false);
    pending.set(None);
  };
  // A parent can keep the tag, drop a different one or move focus elsewhere.
  let removed = pending.peek().as_ref().filter(|tag| !tags.contains(tag)).cloned();
  use_effect(use_reactive((&removed,), move |(removed,)| {
    if removed.is_none() || pending.take() != removed || disabled {
      return;
    }
    if let Some(input) = editor.cloned() {
      spawn(async move {
        let _ = input.set_focus(true).await;
      });
    }
  }));

  // Share one snapshot across all the remove handlers.
  let tags = Rc::new(tags);
  let emit = move |next: Vec<String>| {
    if let Some(handler) = on_tags_change {
      handler.call(next);
    }
  };
  let input_tags = tags.clone();
  let key_tags = tags.clone();
  let mut split_draft = move |text: &str| {
    let (next, rest) = tags_input_commit(&input_tags, text);
    if next.len() != input_tags.len() {
      emit(next);
    }
    draft.set(rest);
  };
  let mut finish_composition = split_draft.clone();

  rsx! {
    div { class,
      if !tags.is_empty() {
        ul { class: TAGS_INPUT_LIST_CLASS,
          onkeydown: move |event| {
            let activate = match event.key() {
              Key::Enter => true,
              Key::Character(key) => key == " ",
              _ => false,
            };
            keyboard.set(activate && !event.is_composing());
          },
          onpointerdown: move |_| cancel(),
          onfocusout: move |_| cancel(),
          for (index, tag) in tags.iter().enumerate() {
            li { key: "{tag}", class: TAGS_INPUT_TAG_CLASS,
              span { class: "min-w-0 wrap-anywhere", "{tag}" }
              button {
                class: "{remove_class}",
                r#type: "button",
                disabled,
                "aria-label": "{remove_label} {tag}",
                onclick: {
                  let tags = tags.clone();
                  move |_| {
                    if keyboard.replace(false) {
                      pending.set(Some(tags[index].clone()));
                    }
                    emit(tags_input_remove(&tags, index));
                  }
                },
                "×"
              }
            }
          }
        }
      }
      input {
        class: with_density(density_control_class(density), TAGS_INPUT_FIELD_CLASS),
        r#type: "text",
        autocomplete: "off",
        disabled,
        value: draft(),
        "aria-invalid": invalid.then_some("true"),
        oncompositionstart: move |_| composing.set(true),
        oncompositionend: move |event| {
          composing.set(false);
          // Some browsers send the final input before compositionend.
          let committed = event.data.data();
          if committed.contains(',') && draft.peek().contains(&committed) {
            let text = draft.cloned();
            finish_composition(&text);
          }
        },
        oninput: move |event| {
          let text = event.value();
          if *composing.peek() || !text.contains(',') {
            draft.set(text);
          } else {
            split_draft(&text);
          }
        },
        onkeydown: move |event| {
          if event.is_composing() || *composing.peek() {
            return;
          }
          match event.key() {
            Key::Enter => {
              // Adding a tag must not submit a surrounding form.
              event.prevent_default();
              let mut next = key_tags.to_vec();
              tags_input_add(&mut next, &draft.peek());
              if next.len() != key_tags.len() {
                emit(next);
              }
              draft.set(String::new());
            }
            Key::Backspace if draft.peek().is_empty() && !key_tags.is_empty() => {
              emit(tags_input_remove(&key_tags, key_tags.len() - 1));
            }
            _ => {}
          }
        },
        ..attributes,
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
  }

  fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
  }

  #[test]
  fn tags_input_focus_respects_state_and_color_overrides() {
    let normal = tags_input_class(false, "");
    assert!(normal.contains("focus-within:ring-[color:var(--dxui-focus,var(--foreground))]"));
    let invalid = tags_input_class(true, "");
    assert!(invalid.contains("focus-within:ring-destructive") && !invalid.contains("--dxui-focus"));
    let custom = tags_input_class(false, "focus-within:ring-destructive");
    assert!(custom.contains("focus-within:ring-2"));
    assert!(custom.ends_with("focus-within:ring-destructive") && !custom.contains("--dxui-focus"));
  }

  #[test]
  fn ssr_tags_are_a_list_with_named_remove_buttons() {
    fn app() -> Element {
      rsx! { TagsInput { tags: vec!["rust".to_string(), "ui".to_string()], "aria-label": "Topics" } }
    }
    let html = render(app);

    assert!(html.contains("<ul "));
    assert_eq!(html.matches("<li").count(), 2);
    assert!(html.contains("aria-label=\"Remove rust\""));
    assert!(html.contains("aria-label=\"Topics\""));
  }

  #[test]
  fn touch_reserves_space_for_each_remove_button_and_wraps_the_value() {
    fn app() -> Element {
      rsx! {
        crate::density::DensityProvider { density: dioxus_shadcn_core::UiDensity::Touch,
          TagsInput {
            tags: vec!["dioxuspress-component-library".into()],
            remove_label: "移除",
            disabled: true,
          }
        }
      }
    }
    let html = render(app);
    let button = html.split("<button ").nth(1).unwrap().split('>').next().unwrap();
    assert!(button.contains("min-h-[48px]") && button.contains("min-w-[48px]"));
    assert!(button.contains("disabled") && !button.contains("after:"));
    assert!(button.contains("aria-label=\"移除 dioxuspress-component-library\""));
    assert!(html.contains("wrap-anywhere"));
    assert!(html.contains("min-w-[min(6rem,100%)]"));
  }

  #[test]
  fn adding_skips_empty_and_duplicate_tags() {
    let mut tags = strings(&["rust"]);
    for draft in ["  ui ", "rust", "   ", " ui"] {
      tags_input_add(&mut tags, draft);
    }
    assert_eq!(tags, strings(&["rust", "ui"]));
  }

  #[test]
  fn commas_commit_every_segment_before_the_last() {
    let (tags, draft) = tags_input_commit(&strings(&["a"]), "b, c,a, d");

    assert_eq!(tags, strings(&["a", "b", "c"]));
    assert_eq!(draft, "d");
    assert_eq!(tags_input_commit(&[], "plain"), (Vec::new(), "plain".to_string()));
  }

  #[test]
  fn removing_drops_one_tag() {
    assert_eq!(tags_input_remove(&strings(&["a", "b", "c"]), 1), strings(&["a", "c"]));
    assert_eq!(tags_input_remove(&strings(&["a"]), 3), strings(&["a"]));
  }
}
