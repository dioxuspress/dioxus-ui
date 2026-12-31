//! Stack: visually stacks child elements on top of one another with subtle depth offsets.

use dioxus::prelude::*;
use dioxus_shadcn_core::{classes, merge_classes};

/// Direction in which stacked background items peek out behind the top item.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StackAlign {
  /// Stacked items peek below the top card (default).
  #[default]
  Bottom,
  /// Stacked items peek above the top card.
  Top,
  /// Stacked items peek toward the inline-start side.
  Start,
  /// Stacked items peek toward the inline-end side.
  End,
}

impl StackAlign {
  /// Child transform classes for the stacked layers behind the first child.
  /// Scaling from the exposed edge keeps the offset independent of card size.
  pub const fn class(self) -> &'static str {
    match self {
      Self::Bottom => concat!(
        "[&>*:nth-child(n+2)]:origin-bottom ",
        "[&>*:nth-child(2)]:translate-y-2 [&>*:nth-child(2)]:scale-95 ",
        "[&>*:nth-child(3)]:translate-y-4 [&>*:nth-child(3)]:scale-90"
      ),
      Self::Top => concat!(
        "[&>*:nth-child(n+2)]:origin-top ",
        "[&>*:nth-child(2)]:-translate-y-2 [&>*:nth-child(2)]:scale-95 ",
        "[&>*:nth-child(3)]:-translate-y-4 [&>*:nth-child(3)]:scale-90"
      ),
      // Inherit the nearest explicit dir, including one on Stack itself.
      // The Web bundler rewrites :dir() as a language test.
      Self::Start => concat!(
        "[[dir=ltr]:is(&,:has(&))]:[--dxui-stack-dir:1] [[dir=rtl]:is(&,:has(&))]:[--dxui-stack-dir:-1] ",
        "[&>*:nth-child(n+2)]:origin-[calc(50%-50%*var(--dxui-stack-dir,1))] ",
        "[&>*:nth-child(2)]:-translate-x-[calc(var(--spacing)*2*var(--dxui-stack-dir,1))] [&>*:nth-child(2)]:scale-95 ",
        "[&>*:nth-child(3)]:-translate-x-[calc(var(--spacing)*4*var(--dxui-stack-dir,1))] [&>*:nth-child(3)]:scale-90"
      ),
      Self::End => concat!(
        "[[dir=ltr]:is(&,:has(&))]:[--dxui-stack-dir:1] [[dir=rtl]:is(&,:has(&))]:[--dxui-stack-dir:-1] ",
        "[&>*:nth-child(n+2)]:origin-[calc(50%+50%*var(--dxui-stack-dir,1))] ",
        "[&>*:nth-child(2)]:translate-x-[calc(var(--spacing)*2*var(--dxui-stack-dir,1))] [&>*:nth-child(2)]:scale-95 ",
        "[&>*:nth-child(3)]:translate-x-[calc(var(--spacing)*4*var(--dxui-stack-dir,1))] [&>*:nth-child(3)]:scale-90"
      ),
    }
  }
}

const STACK_BASE_CLASS: &str = concat!(
  "inline-grid place-items-stretch [&>*]:col-start-1 [&>*]:row-start-1 ",
  "[&>*]:transition-transform [&>*]:duration-200 ",
  "[&>*]:motion-reduce:transition-none [&>*]:in-[[data-dxui-motion=off]]:transition-none ",
  "[&>*:nth-child(1)]:z-3 [&>*:nth-child(2)]:z-2 [&>*:nth-child(3)]:z-1 [&>*:nth-child(n+4)]:z-0 ",
  "[&>*:nth-child(2)]:opacity-90 [&>*:nth-child(3)]:opacity-70 [&>*:nth-child(n+4)]:opacity-0"
);

/// Classes for `Stack`, combining the stacked grid rules with `StackAlign`.
pub fn stack_class(align: StackAlign, class: &str) -> String {
  merge_classes(classes([Some(STACK_BASE_CLASS), Some(align.class())]), class)
}

/// Stacks child cards or elements on top of each other with subtle depth offsets.
#[component]
pub fn Stack(
  #[props(default)] align: StackAlign,
  #[props(default)] class: String,
  #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
  children: Element,
) -> Element {
  let class = stack_class(align, &class);

  rsx! {
    div { class, ..attributes, {children} }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dioxus_ssr::render_element;

  #[test]
  fn background_layers_scale_from_the_exposed_edge() {
    assert_eq!(StackAlign::default(), StackAlign::Bottom);
    for (align, edge) in [
      (StackAlign::Bottom, "bottom"),
      (StackAlign::Top, "top"),
      (StackAlign::Start, "[calc(50%-50%*var(--dxui-stack-dir,1))]"),
      (StackAlign::End, "[calc(50%+50%*var(--dxui-stack-dir,1))]"),
    ] {
      let class = stack_class(align, "");
      assert!(class.contains(&format!("[&>*:nth-child(n+2)]:origin-{edge}")));
      assert!(class.contains("[&>*:nth-child(2)]:scale-95"));
      assert!(class.contains("[&>*:nth-child(3)]:scale-90"));
    }
  }

  #[test]
  fn only_inline_offsets_follow_the_stacks_own_direction() {
    for (align, sign) in [(StackAlign::Start, "-"), (StackAlign::End, "")] {
      let class = stack_class(align, "");
      assert!(class.contains("[[dir=ltr]:is(&,:has(&))]:[--dxui-stack-dir:1]"));
      assert!(class.contains("[[dir=rtl]:is(&,:has(&))]:[--dxui-stack-dir:-1]"));
      for index in [2, 3] {
        assert!(class.contains(&format!("[&>*:nth-child({index})]:{sign}translate-x-")));
      }
    }
    for align in [StackAlign::Top, StackAlign::Bottom] {
      assert!(!align.class().contains("--dxui-stack-dir"));
    }
  }

  #[test]
  fn motion_preferences_and_caller_classes_survive_merging() {
    let overrides = format!("[&>*]:duration-{} w-64", 500);
    let class = stack_class(StackAlign::Top, &overrides);
    assert!(class.contains("[&>*:nth-child(2)]:-translate-y-2"));
    assert!(class.contains("[&>*]:motion-reduce:transition-none"));
    assert!(class.contains("[&>*]:in-[[data-dxui-motion=off]]:transition-none"));
    assert!(!class.contains("[&>*]:duration-200"));
    assert!(class.ends_with(&overrides));
  }

  #[test]
  fn stack_renders_children() {
    let html = render_element(rsx! {
      Stack { align: StackAlign::End, dir: "rtl",
        div { "First" }
        div { "Second" }
      }
    });
    assert!(html.contains("First"));
    assert!(html.contains("Second"));
    assert!(html.contains(r#"dir="rtl""#));
    assert!(html.contains("--dxui-stack-dir:-1"));
  }
}
