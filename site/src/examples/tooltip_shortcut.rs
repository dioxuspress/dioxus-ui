use dioxus::prelude::*;
use dioxus_shadcn::{
  ButtonSize, ButtonVariant, Kbd, KbdSize, Tooltip, TooltipContent, TooltipTrigger, button_class,
  use_density,
};

const TOOLS: [(&str, &str, &str); 4] = [
  ("B", "Bold", "加粗"),
  ("I", "Italic", "斜体"),
  ("U", "Underline", "下划线"),
  ("M", "Mono", "等宽"),
];

#[component]
pub fn TooltipShortcutDemo(#[props(default)] zh: bool) -> Element {
  let mut formats = use_signal(|| [false; 4]);
  let trigger_class = button_class(
    ButtonVariant::Outline,
    ButtonSize::Sm,
    use_density(),
    "max-w-full gap-1.5 px-2 aria-pressed:bg-primary aria-pressed:text-primary-foreground",
  );

  rsx! {
    div { class: "mx-auto grid max-w-lg grid-cols-1 gap-4 text-center",
      div {
        role: "group",
        "aria-label": if zh { "文字格式" } else { "Text formatting" },
        class: "flex flex-wrap justify-center gap-2",
        onkeydown: move |event| {
          if event.is_composing() || event.is_auto_repeating() || !event.modifiers().is_empty() {
            return;
          }
          if let Key::Character(key) = event.key()
            && let Some(index) = TOOLS.iter().position(|(letter, ..)| letter.eq_ignore_ascii_case(&key))
          {
            event.prevent_default();
            formats.write()[index] ^= true;
          }
        },
        for (index, (key, en, cn)) in TOOLS.into_iter().enumerate() {
          Tooltip { key: "{key}", delay_ms: 150,
            TooltipTrigger {
              class: "{trigger_class}",
              "aria-keyshortcuts": key,
              "aria-pressed": formats()[index].to_string(),
              onclick: move |_| formats.write()[index] ^= true,
              if zh { "{cn}" } else { "{en}" }
              span { "aria-hidden": "true", Kbd { size: KbdSize::Sm, "{key}" } }
            }
            TooltipContent {
              if zh { "按 {key} 切换{cn}" } else { "Press {key} for {en.to_lowercase()}" }
            }
          }
        }
      }
      p {
        class: "border-t border-border pt-4 text-xl wrap-anywhere",
        class: if formats()[0] { "font-bold" },
        class: if formats()[1] { "italic" },
        class: if formats()[2] { "underline" },
        class: if formats()[3] { "font-mono" },
        if zh { "文字预览" } else { "Type sample" }
      }
    }
  }
}
