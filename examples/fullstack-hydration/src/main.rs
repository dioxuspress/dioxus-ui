//! A server-rendered page that the browser hydrates, for
//! `scripts/fullstack-hydration-verify.mjs`: Tabs and Select take their element
//! ids from the render (RFC 0075), so each request writes the same ids and the
//! hydrated page finds its parts by them.

use dioxus::prelude::*;
use dioxus_shadcn::{
  Accordion, AccordionContent, AccordionItem, AccordionTrigger, Avatar, AvatarFallback,
  AvatarImage, CodeTabs, CodeTabsContent, CodeTabsList, CodeTabsTrigger, Dialog, DialogClose,
  DialogContent, DialogOverlay, DialogTitle, DialogTrigger, Filter, FilterOption, Select,
  SelectContent, SelectItem, SelectTrigger, SelectValue, Tabs, TabsContent, TabsList, TabsTrigger,
};

fn main() {
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  rsx! {
    Tabs { default_value: "one",
      TabsList {
        for tab in ["one", "two", "three"] {
          TabsTrigger { key: "{tab}", value: tab, "{tab}" }
        }
      }
      for tab in ["one", "two", "three"] {
        TabsContent { key: "{tab}", value: tab, "panel {tab}" }
      }
    }
    Select { default_value: "system",
      SelectTrigger { SelectValue { placeholder: "Theme" } }
      SelectContent {
        for theme in ["light", "dark", "system"] {
          SelectItem { key: "{theme}", value: theme, "{theme}" }
        }
      }
    }
    Filter {
      label: Some("Topic".to_string()),
      default_value: "wasm",
      options: vec![FilterOption::new("rust", "Rust"), FilterOption::new("wasm", "WASM")],
    }
    LocalizedGroups {}
    Profile {}
    Dialog {
      DialogTrigger { "Edit" }
      DialogOverlay {}
      DialogContent {
        DialogTitle { "Edit settings" }
        DialogClose { "Cancel" }
      }
    }
  }
}

#[component]
fn Profile() -> Element {
  let mut available = use_signal(|| false);
  let src = if available() {
    "data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20width='40'%20height='40'/%3E"
  } else {
    "data:image/png;base64,AA=="
  };
  rsx! {
    Avatar {
      AvatarImage { src, alt: "Ada Lee" }
      AvatarFallback { "AL" }
    }
    button { id: "replace", onclick: move |_| available.toggle(), "Replace photo" }
  }
}

#[component]
fn LocalizedGroups() -> Element {
  let mut reversed = use_signal(|| false);
  let mut keys = ["账户", "密码", "a b", "a-b", "a~20b", "a/b", "a:b", "🙂", "🙃"];
  if reversed() {
    keys.reverse();
  }
  rsx! {
    button { id: "reverse", onclick: move |_| reversed.toggle(), "Reverse groups" }
    div { id: "localized",
      Tabs { default_value: "账户",
        TabsList {
          for key in keys {
            TabsTrigger { key: "{key}", value: key, "{key}" }
          }
        }
        for key in keys {
          TabsContent { key: "{key}", value: key, "Panel {key}" }
        }
      }
      CodeTabs { default_value: "账户",
        CodeTabsList {
          for key in keys {
            CodeTabsTrigger { key: "{key}", value: key, "{key}" }
          }
        }
        for key in keys {
          CodeTabsContent { key: "{key}", value: key, "Panel {key}" }
        }
      }
      Accordion {
        for key in keys {
          AccordionItem { key: "{key}", value: key,
            AccordionTrigger { "{key}" }
            AccordionContent { "Panel {key}" }
          }
        }
      }
    }
  }
}
