//! Local side-by-side review for RFC 0089.
use dioxus::prelude::*;
use dioxus_shadcn::{
  Badge, BadgeStyle, BadgeVariant, Button, ButtonSize, ButtonVariant, CardSurface, CardVariant,
  DensityProvider, Input, InputSize, InputVariant, Switch, SwitchSize, UiDensity,
};
// Exercise the exact copyable example under the motion checks.
#[path = "../../../../site/src/examples/progress_upload.rs"]
mod progress_upload;
#[path = "visual/settings.rs"]
mod settings;
use settings::NotificationSettings;

fn main() {
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  rsx! {
    document::Stylesheet { href: dioxus_ui_preview_states::PREVIEW_CSS }
    Router::<Route> {}
  }
}

#[derive(Routable, Clone, PartialEq)]
enum Route {
  #[route("/")]
  Settings {},
  #[route("/layers")]
  Layers {},
  #[route("/effects")]
  Effects {},
}

#[component]
fn Effects() -> Element {
  use dioxus_shadcn::{
    Aura, Carousel, CarouselContent, CarouselIndicator, CarouselItem, CarouselViewport, Countdown,
    Hover3D, Loading, LoadingVariant, Skeleton, SonnerIcon, SonnerTitle, SonnerToast,
    SonnerVariant, Spinner, Swap, SwapEffect,
  };
  let mut edits = use_signal(|| 0u64);
  let mut active = use_signal(|| false);
  rsx! {
    main { class: "mx-auto grid max-w-sm gap-6 p-8",
      Aura {
        Hover3D { class: "w-full",
          button {
            class: "h-24 w-full bg-card font-medium",
            onclick: move |_| edits += 1,
            "Add a minute"
          }
        }
      }
      Countdown { remaining: edits() * 60, "aria-label": "Reading time" }
      div { class: "flex justify-between",
        for effect in [SwapEffect::Fade, SwapEffect::Rotate, SwapEffect::Flip] {
          Swap {
            effect, active: active(), on_active_change: move |value| active.set(value),
            on: rsx! { "Stop" }, off: rsx! { "Start" }, "aria-label": "{effect:?}",
          }
        }
      }
      Carousel { count: 2, "aria-label": "Steps",
        CarouselViewport {
          CarouselContent {
            CarouselItem { index: 0, "Draft" }
            CarouselItem { index: 1, "Review" }
          }
        }
        div { class: "flex gap-3",
          for index in 0..2 {
            CarouselIndicator { index, "aria-label": "Step {index}" }
          }
        }
      }
      div { id: "busy", class: "grid gap-4",
        Skeleton { class: "h-4 w-32" }
        div { class: "flex justify-between",
          Spinner { label: "Saving" }
          for variant in [LoadingVariant::Spinner, LoadingVariant::Dots, LoadingVariant::Ring, LoadingVariant::Ball, LoadingVariant::Bars, LoadingVariant::Infinity] {
            Loading { variant, label: "Saving" }
          }
        }
        SonnerToast { variant: SonnerVariant::Loading, duration_ms: 0,
          SonnerIcon { variant: SonnerVariant::Loading }
          SonnerTitle { "Saving changes" }
        }
      }
      div { id: "upload", progress_upload::ProgressUploadDemo {} }
      Link { to: Route::Settings {}, "Back to settings" }
    }
  }
}

#[component]
fn Layers() -> Element {
  use dioxus_shadcn::{
    AlertDialog, AlertDialogCancel, AlertDialogContent, AlertDialogOverlay, AlertDialogTitle,
    AlertDialogTrigger, Dialog, DialogClose, DialogContent, DialogOverlay, DialogTitle,
    DialogTrigger, Drawer, DrawerClose, DrawerContent, DrawerOverlay, DrawerTitle, DrawerTrigger,
    Sheet, SheetClose, SheetContent, SheetOverlay, SheetSide, SheetSize, SheetTitle, SheetTrigger,
  };
  rsx! {
    main { class: "p-8",
      Dialog {
        DialogTrigger { "Edit alerts" }
        DialogOverlay {}
        DialogContent {
          DialogTitle { "Delivery schedule" }
          DialogClose { "Cancel" }
          Dialog {
            DialogTrigger { "Discard changes" }
            DialogOverlay {}
            DialogContent {
              DialogTitle { "Leave this page?" }
              DialogClose { "Keep editing" }
              Link { to: Route::Settings {}, "Leave" }
            }
          }
        }
      }
      div { id: "panels", class: "grid gap-4", "data-dxui-surface": "raised",
        section {
          AlertDialog {
            AlertDialogTrigger { "Delete draft" }
            AlertDialogOverlay {}
            AlertDialogContent {
              AlertDialogTitle { "Delete draft?" }
              AlertDialogCancel { "Cancel" }
            }
          }
        }
        section {
          Drawer {
            DrawerTrigger { "Preview" }
            DrawerOverlay {}
            DrawerContent {
              DrawerTitle { "Review changes" }
              DrawerClose { "Close" }
            }
          }
        }
        for side in [SheetSide::Left, SheetSide::Right, SheetSide::Top, SheetSide::Bottom] {
          section { key: "{side:?}",
            Sheet {
              SheetTrigger { "Open {side:?}" }
              SheetOverlay {}
              SheetContent { side, size: if side == SheetSide::Right { SheetSize::Md } else { SheetSize::Sm },
                SheetTitle { "Filters" }
                SheetClose { "Close" }
              }
            }
          }
        }
      }
      Link { to: Route::Settings {}, "Back to settings" }
    }
  }
}

#[component]
fn Settings() -> Element {
  let mut palette = use_signal(|| "light".to_string());
  let mut zh = use_signal(|| false);
  let language = if zh() { "zh-CN" } else { "en" };
  rsx! {
    style { {include_str!("../../../../site/assets/themes.css")} }
    main {
      class: "min-h-screen bg-background wrap-anywhere text-foreground",
      class: if palette() == "dark" { "dark" },
      "data-theme": palette(),
      div { class: "mx-auto max-w-6xl px-4 py-8 sm:px-10 sm:py-14",
        header { class: "mb-8 flex flex-wrap items-center justify-between gap-4 border-b border-border pb-5",
          h1 { class: "text-2xl font-semibold tracking-tight", "Notification settings" }
          div { class: "flex flex-wrap items-center gap-4 text-sm",
            select {
              id: "palette",
              class: "rounded-md border border-input bg-background px-3 py-2",
              "aria-label": "Palette",
              onchange: move |event| palette.set(event.value()),
              for name in ["light", "dark", "acid", "nord"] {
                option { value: name, "{name}" }
              }
            }
            button { id: "language", onclick: move |_| zh.toggle(), if zh() { "English" } else { "中文" } }
          }
        }
        div { class: "grid gap-8 lg:grid-cols-2",
          for (id, title) in [("plain", "Default"), ("raised", "Raised")] {
            section { class: "min-w-0",
              h2 { class: "mb-3 text-sm font-medium text-muted-foreground", "{title}" }
              div { id, lang: language, "data-dxui-surface": (id == "raised").then_some("raised"),
                NotificationSettings { zh: zh() }
                ControlStates {}
              }
            }
          }
        }
        div { id: "inspectors", class: "mt-10 grid gap-8 border-t border-border pt-6 lg:grid-cols-3",
          "data-dxui-surface": "raised",
          for density in [UiDensity::Compact, UiDensity::Comfortable, UiDensity::Touch] {
            DensityProvider { density, Inspector { density } }
          }
        }
      }
    }
  }
}

#[component]
fn Inspector(density: UiDensity) -> Element {
  let mut guides = use_signal(|| [false, true, false]);
  let mut values = use_signal(|| ["16".to_string(), "24".to_string(), "32".to_string()]);
  rsx! {
    section { class: "@container min-w-0", "data-density": "{density:?}",
      h2 { class: "mb-4 font-semibold", "{density:?}" }
      div { class: "toolbar flex flex-wrap items-center gap-2",
        for size in [ButtonSize::Xs, ButtonSize::Sm, ButtonSize::Md, ButtonSize::Lg] {
          Button { size, variant: ButtonVariant::Outline, "{size:?}" }
        }
      }
      div { class: "my-4 flex flex-wrap items-center gap-3",
        for size in [ButtonSize::IconSm, ButtonSize::Icon, ButtonSize::IconLg] {
          Button { size, "aria-label": "Add layer ({size:?})",
            svg { width: 16, height: 16, view_box: "0 0 16 16", "aria-hidden": "true",
              path { d: "M8 2v12M2 8h12", stroke: "currentColor", stroke_width: 2 }
            }
          }
        }
      }
      div { class: "grid gap-2 text-sm",
        for (index, (label, size, switch)) in [
          ("Margin", InputSize::Sm, SwitchSize::Sm),
          ("Padding", InputSize::Md, SwitchSize::Md),
          ("Gap", InputSize::Lg, SwitchSize::Lg),
        ].into_iter().enumerate() {
          div { class: "flex flex-wrap items-center gap-3 @[14rem]:flex-nowrap",
            span { class: "w-full shrink-0 @[14rem]:w-16", "{label}" }
            Input {
              size, class: "min-w-0 flex-1", "aria-label": "{label} in pixels",
              value: values()[index].clone(),
              on_value_change: move |value| values.write()[index] = value,
            }
            div { class: "flex w-13 shrink-0 justify-center",
              Switch {
                size: switch, "aria-label": "Show {label} guides",
                checked: guides()[index],
                on_checked_change: move |value| guides.write()[index] = value,
              }
            }
          }
        }
      }
    }
  }
}

#[component]
fn ControlStates() -> Element {
  use ButtonVariant::*;
  rsx! {
    div { class: "states @container mt-8 grid gap-5 border-t border-border pt-6",
      div { class: "tones flex flex-wrap items-center gap-3",
        for tone in [Primary, Secondary, Destructive, Outline, Soft, Dash, Ghost, Link] {
          Button { variant: tone, "{tone:?}" }
        }
      }
      div { class: "flex flex-wrap items-center gap-3",
        Button { loading: true, "Saving" }
        Button { disabled: true, "Disabled" }
        Button { class: "custom rounded-none shadow-none px-2", "Custom" }
      }
      div { class: "flex flex-wrap items-center gap-2",
        for tone in [BadgeVariant::Default, BadgeVariant::Secondary, BadgeVariant::Success, BadgeVariant::Info, BadgeVariant::Warning, BadgeVariant::Destructive, BadgeVariant::Outline] {
          Badge { variant: tone, "{tone:?}" }
        }
        Badge { pill: true, style: BadgeStyle::Dash, "Draft" }
      }
      div { class: "grid gap-3 text-sm",
        label { class: "grid gap-1.5", "Team name" Input { value: "Design" } }
        label { class: "grid gap-1.5", "Contact email" Input { invalid: true, value: "demo@" } }
        for variant in [InputVariant::Soft, InputVariant::Ghost] {
          Input { variant, value: "{variant:?}", "aria-label": "{variant:?} field" }
        }
      }
      div { class: "grid grid-cols-1 gap-3 text-sm @[14rem]:grid-cols-2",
        for variant in [CardVariant::Border, CardVariant::Dash, CardVariant::Muted, CardVariant::Primary] {
          CardSurface { variant, class: "p-4", "{variant:?}" }
        }
      }
    }
  }
}
