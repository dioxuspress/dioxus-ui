//! Live examples (RFC 0052). Each example is one file whose component the
//! component page renders and whose text, read with `include_str!`, the page
//! shows, so the shown source is the code that runs. The component is named
//! after the file, such as `CalendarMonthDemo` in `calendar_month.rs`, so
//! examples copied into one app keep distinct names.

use dioxus::prelude::*;

include!("../copy_imports.rs");

struct CopySetup {
  imports: &'static str,
  script: bool,
}

pub struct Example {
  pub module: &'static str,
  pub demo: &'static str,
  pub slug: &'static str,
  pub features: &'static [&'static str],
  web: &'static [&'static str],
  pub title: &'static str,
  pub source: &'static str,
  copy: CopySetup,
  pub bilingual: bool,
  pub render: fn(bool) -> Element,
}

/// These previews share their fields with the Web entry on the same card.
#[derive(Clone, Copy, PartialEq)]
pub enum FormDraft {
  Feedback { note: Signal<String>, attempted: Signal<bool>, submitted: Signal<Option<String>> },
  Rename { name: Signal<String>, draft: Signal<String> },
}

impl FormDraft {
  pub fn new(module: &str) -> Option<Self> {
    match module {
      "textarea_form" => Some(Self::Feedback {
        note: Signal::new(String::new()),
        attempted: Signal::new(false),
        submitted: Signal::new(None),
      }),
      "dialog_form" => Some(Self::Rename {
        name: Signal::new(dialog_form::PROJECT.to_owned()),
        draft: Signal::new(dialog_form::PROJECT.to_owned()),
      }),
      _ => None,
    }
  }

  pub fn render(self, zh: bool) -> Element {
    match self {
      Self::Feedback { note, attempted, submitted } => {
        textarea_form::feedback_form(zh, note, attempted, submitted)
      }
      Self::Rename { name, draft } => dialog_form::rename_dialog(zh, name, draft),
    }
  }

  pub fn reset(self) {
    match self {
      Self::Feedback { mut note, mut attempted, mut submitted } => {
        note.set(String::new());
        attempted.set(false);
        submitted.set(None);
      }
      Self::Rename { mut name, mut draft } => {
        name.set(dialog_form::PROJECT.to_owned());
        draft.set(dialog_form::PROJECT.to_owned());
      }
    }
  }

  pub fn props(self, props: &mut Vec<String>) {
    // Rust expressions keep braces in the values out of RSX interpolation.
    match self {
      Self::Feedback { note, attempted, submitted } => {
        if !note.read().is_empty() {
          props.push(format!("note: {:?}.to_string()", note.read().as_str()));
        }
        if attempted() {
          props.push("attempted: true".to_string());
        }
        if let Some(sent) = submitted.read().as_ref() {
          props.push(format!("submitted: {sent:?}.to_string()"));
        }
      }
      Self::Rename { name, draft } => {
        let name = name.read();
        let draft = draft.read();
        if *name != dialog_form::PROJECT {
          props.push(format!("name: {:?}.to_string()", name.as_str()));
        }
        if *draft != *name {
          props.push(format!("draft: {:?}.to_string()", draft.as_str()));
        }
      }
    }
  }
}

impl CopySetup {
  fn rewrite(&self, source: &str) -> String {
    // The catalog generator verifies exactly one flat component import.
    let Some((before, rest)) = source.split_once("use dioxus_shadcn::") else {
      unreachable!("the catalog checks the component import")
    };
    let Some((_, after)) = rest.split_once(';') else {
      unreachable!("the catalog checks the entire import statement")
    };
    format!("pub mod components {{\n  pub mod ui;\n}}\n\n{before}{}{after}", self.imports)
  }
}

pub fn settings_source(local: bool) -> String {
  let source = include_str!("../../../examples/web-demo/src/bin/visual/settings.rs");
  if local { copy_setup!(home_settings).rewrite(source) } else { source.to_string() }
}

impl Example {
  pub fn local_source(&self) -> String {
    self.copy.rewrite(self.source)
  }

  /// Component scripts need direct dependencies only in source-copy mode.
  /// Dependencies used by the demo itself apply in both modes.
  pub fn manifest(&self, crate_version: Option<&str>) -> String {
    let mut manifest = String::from("[dependencies]\ndioxus = \"0.7\"");
    let mut web = Vec::new();
    if let Some(version) = crate_version {
      manifest.push_str(&format!(
        r#"

[dependencies.dioxus-shadcn]
version = "{version}"
default-features = false
features = {:?}"#,
        self.features
      ));
    } else if self.copy.script {
      manifest.push_str("\nserde = \"1\"");
      web.extend([r#"serde_json = "1""#, r#"wasm-bindgen = "0.2""#]);
    }
    for &line in self.web {
      if !web.contains(&line) {
        web.push(line);
      }
    }
    if !web.is_empty() {
      manifest.push_str("\n\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\n");
      manifest.push_str(&web.join("\n"));
    }
    manifest
  }
}

macro_rules! examples {
  (@render $module:ident, $demo:ident) => { |_| $module::$demo() };
  (@render $module:ident, $demo:ident, zh) => { |zh| rsx! { $module::$demo { zh } } };
  ($($module:ident => $demo:ident $(($lang:ident))?, $slug:literal, $title:literal $(, [$($extra:literal),+])? $(, web = [$($web:literal),+])?;)*) => {
    $(mod $module;)*

    pub const EXAMPLES: &[Example] = &[
      $(Example {
        module: stringify!($module),
        demo: stringify!($demo),
        slug: $slug,
        features: &[$slug, $($($extra),+)?],
        web: &[$($($web),+)?],
        title: $title,
        source: include_str!(concat!(stringify!($module), ".rs")),
        copy: copy_setup!($module),
        bilingual: !stringify!($($lang)?).is_empty(),
        render: examples!(@render $module, $demo $(, $lang)?),
      },)*
    ];

    #[cfg(test)]
    #[test]
    fn demos_are_named_after_their_files() {
      $(assert_eq!(demo_name(stringify!($module)), stringify!($demo));)*
    }
  };
}

examples! {
  button_variants => ButtonVariantsDemo(zh), "button", "Variants";
  button_sizes => ButtonSizesDemo(zh), "button", "Sizes and states";
  button_icons => ButtonIconsDemo(zh), "button", "Icons, loading, and full width", web = ["gloo-timers = { version = \"0.3\", features = [\"futures\"] }"];
  button_group_basic => ButtonGroupBasicDemo(zh), "button-group", "Orientation";
  command_palette => CommandPaletteDemo(zh), "command", "Command palette";
  command_dialog => CommandDialogDemo(zh), "command", "Dialog command palette", ["button", "dialog"], web = ["wasm-bindgen = \"0.2\"", "wasm-bindgen-futures = \"0.4\""];
  kbd_shortcuts => KbdShortcutsDemo(zh), "kbd", "Shortcuts";
  menu_docs => MenuDocsDemo(zh), "menu", "Docs navigation";
  mockup_frames => MockupFramesDemo(zh), "mockup", "Browser, code, and phone";
  mockup_window => MockupWindowDemo(zh), "mockup", "Desktop window frame", ["badge"];
  theme_controller_picker => ThemeControllerPickerDemo(zh), "theme-controller", "System, light, and dark", ["toggle-group"];
  toggle_basic => ToggleBasicDemo(zh), "toggle", "Variants";
  toggle_sizes => ToggleSizesDemo(zh), "toggle", "Sizes and toolbar states";
  toggle_group_single => ToggleGroupSingleDemo(zh), "toggle-group", "Single selection";
  toggle_group_formatting => ToggleGroupFormattingDemo(zh), "toggle-group", "Multiple formatting";
  calendar_month => CalendarMonthDemo(zh), "calendar", "Month";
  calendar_wheel => CalendarWheelDemo(zh), "calendar", "Year/Month dropdown & wheel";
  checkbox_basic => CheckboxBasicDemo(zh), "checkbox", "States", ["label"];
  checkbox_cards => CheckboxCardsDemo(zh), "checkbox", "Selectable cards", ["badge", "label"];
  date_picker_basic => DatePickerBasicDemo(zh), "date-picker", "Date picker", ["label"];
  date_picker_input => DatePickerInputDemo(zh), "date-picker", "Typed date", ["label"];
  date_time_picker_calendar => DateTimePickerCalendarDemo(zh), "date-time-picker", "Calendar & time picker", ["button", "label"];
  date_time_picker_wheel => DateTimePickerWheelDemo(zh), "date-time-picker", "Full wheel & time input", ["label"];
  field_basic => FieldBasicDemo(zh), "field", "Description and error", ["input"];
  input_states => InputStatesDemo(zh), "input", "States", ["label"];
  input_icons => InputIconsDemo(zh), "input", "Leading icon and password toggle", ["button", "label"];
  input_validation => InputValidationDemo(zh), "input", "Live email validation", ["label"], web = ["wasm-bindgen = \"0.2\"", "web-sys = { version = \"0.3\", features = [\"Event\", \"HtmlInputElement\", \"ValidityState\"] }"];
  input_group_addons => InputGroupAddonsDemo(zh), "input-group", "Addons";
  input_otp_basic => InputOtpBasicDemo(zh), "input-otp", "Six digits", ["label"];
  label_basic => LabelBasicDemo(zh), "label", "Labels", ["input", "switch"];
  native_select_basic => NativeSelectBasicDemo(zh), "native-select", "Groups", ["label"];
  radio_group_basic => RadioGroupBasicDemo(zh), "radio-group", "Plan picker", ["label"];
  radio_group_cards => RadioGroupCardsDemo(zh), "radio-group", "Card option group", ["badge", "label"];
  radio_group_horizontal => RadioGroupHorizontalDemo(zh), "radio-group", "Horizontal alignment", ["label"];
  select_basic => SelectBasicDemo(zh), "select", "Select", ["label"];
  select_multiple => SelectMultipleDemo(zh), "select", "Multiple";
  slider_basic => SliderBasicDemo(zh), "slider", "Orientation and states", ["label"];
  slider_range => SliderRangeDemo(zh), "slider", "Price range", ["label"];
  switch_basic => SwitchBasicDemo(zh), "switch", "States", ["label"];
  switch_settings => SwitchSettingsDemo(zh), "switch", "Notification settings", ["badge", "label"];
  textarea_basic => TextareaBasicDemo(zh), "textarea", "Character count", ["label"];
  textarea_form => TextareaFormDemo(zh), "textarea", "Feedback form with validation", ["button", "label"];
  alert_dialog_confirm => AlertDialogConfirmDemo(zh), "alert-dialog", "Confirm deletion", ["button"];
  alert_dialog_input => AlertDialogInputDemo(zh), "alert-dialog", "Typed confirmation", ["button", "input", "label"];
  combobox_search => ComboboxSearchDemo(zh), "combobox", "Search", ["label"];
  combobox_groups => ComboboxGroupsDemo(zh), "combobox", "Grouped options and status", ["label"];
  context_menu_basic => ContextMenuBasicDemo(zh), "context-menu", "Right-click menu";
  context_menu_submenu => ContextMenuSubmenuDemo(zh), "context-menu", "Submenu and radio";
  dialog_form => DialogFormDemo(zh), "dialog", "Form in a dialog", ["button", "input", "label"];
  dialog_scrollable => DialogScrollableDemo(zh), "dialog", "Scrollable terms", ["button"];
  dialog_share => DialogShareDemo(zh), "dialog", "Share link with copy", ["badge", "button", "input", "label"], web = ["wasm-bindgen = \"0.2\"", "wasm-bindgen-futures = \"0.4\""];
  drawer_basic => DrawerBasicDemo(zh), "drawer", "Bottom drawer", ["button"];
  drawer_actions => DrawerActionsDemo(zh), "drawer", "Action sheet", ["button"];
  dropdown_actions => DropdownActionsDemo(zh), "dropdown", "Actions menu", ["button"];
  dropdown_options => DropdownOptionsDemo(zh), "dropdown", "View options", ["button"];
  hover_card_profile => HoverCardProfileDemo(zh), "hover-card", "Profile card";
  menubar_editor => MenubarEditorDemo(zh), "menubar", "Editor menus";
  menubar_submenu => MenubarSubmenuDemo(zh), "menubar", "Submenus and radio choices";
  popover_basic => PopoverBasicDemo(zh), "popover", "Form in a popover", ["button", "input", "label"];
  popover_filter => PopoverFilterDemo(zh), "popover", "Filter panel", ["badge", "button", "checkbox", "label"];
  sheet_side => SheetSideDemo(zh), "sheet", "Sides", ["button"];
  sheet_filter => SheetFilterDemo(zh), "sheet", "Filter drawer", ["badge", "button", "input", "label", "switch"];
  tooltip_basic => TooltipBasicDemo(zh), "tooltip", "Tooltip", web = ["wasm-bindgen = \"0.2\"", "wasm-bindgen-futures = \"0.4\""];
  tooltip_sides => TooltipSidesDemo(zh), "tooltip", "Four sides", ["button"];
  tooltip_shortcut => TooltipShortcutDemo(zh), "tooltip", "With keyboard shortcut", ["button", "kbd"];
  breadcrumb_basic => BreadcrumbBasicDemo(zh), "breadcrumb", "Collapsed path";
  breadcrumb_custom => BreadcrumbCustomDemo(zh), "breadcrumb", "Icons and custom separators", ["badge"];
  navigation_menu_basic => NavigationMenuBasicDemo(zh), "navigation-menu", "Product menu";
  navigation_menu_mega => NavigationMenuMegaDemo(zh), "navigation-menu", "Mega menu";
  pagination_basic => PaginationBasicDemo(zh), "pagination", "Pages";
  pagination_summary => PaginationSummaryDemo(zh), "pagination", "Item range and page size", ["button"];
  sidebar_collapsible => SidebarCollapsibleDemo(zh), "sidebar", "Collapsible";
  sidebar_right_rail => SidebarRightRailDemo(zh), "sidebar", "Right sidebar with rail";
  code_tabs_compare => CodeTabsCompareDemo(zh), "code-tabs", "Three-way syntax comparison";
  tabs_account => TabsAccountDemo(zh), "tabs", "Account settings", ["input", "label"];
  tabs_vertical => TabsVerticalDemo(zh), "tabs", "Vertical sidebar tabs";
  tabs_underline => TabsUnderlineDemo(zh), "tabs", "Underline and badges", ["badge"];
  tree_files => TreeFilesDemo(zh), "tree", "Project files", ["button"];
  accordion_faq => AccordionFaqDemo(zh), "accordion", "FAQ";
  accordion_multiple => AccordionMultipleDemo(zh), "accordion", "Multiple open items", ["button"];
  accordion_bordered => AccordionBorderedDemo(zh), "accordion", "Bordered cards", ["badge"];
  aspect_ratio_basic => AspectRatioBasicDemo(zh), "aspect-ratio", "One image, two crops";
  card_basic => CardBasicDemo(zh), "card", "Form card", ["button", "input", "label"];
  card_variants => CardVariantsDemo(zh), "card", "Border, dash, and sizes", ["button"];
  card_media => CardMediaDemo(zh), "card", "Media, side, and overlay", ["button"];
  carousel_basic => CarouselBasicDemo(zh), "carousel", "Slides";
  carousel_vertical => CarouselVerticalDemo(zh), "carousel", "Vertical looping slides";
  collapsible_basic => CollapsibleBasicDemo(zh), "collapsible", "Show more";
  direction_rtl => DirectionRtlDemo(zh), "direction", "Arrow keys and reading direction", ["tabs"];
  item_list => ItemListDemo(zh), "item", "People", ["button"];
  resizable_panels => ResizablePanelsDemo(zh), "resizable", "Two panels";
  scroll_area_tags => ScrollAreaTagsDemo(zh), "scroll-area", "Tags";
  separator_basic => SeparatorBasicDemo(zh), "separator", "Orientation";
  avatar_basic => AvatarBasicDemo(zh), "avatar", "Image and fallback";
  avatar_sizes => AvatarSizesDemo(zh), "avatar", "Sizes and shapes";
  avatar_group => AvatarGroupDemo(zh), "avatar", "Avatar group and status";
  badge_variants => BadgeVariantsDemo(zh), "badge", "Variants";
  badge_status => BadgeStatusDemo(zh), "badge", "Status";
  badge_composition => BadgeCompositionDemo(zh), "badge", "Dots, counts, and removable", ["button"];
  stat_revenue => StatRevenueDemo(zh), "stat", "Revenue";
  stat_vertical => StatVerticalDemo(zh), "stat", "Vertical KPI stack";
  stat_actions => StatActionsDemo(zh), "stat", "Stats with figures and actions", ["badge", "button"];
  timeline_release => TimelineReleaseDemo(zh), "timeline", "Release history";
  timeline_cards => TimelineCardsDemo(zh), "timeline", "Card entries", ["badge"];
  timeline_compact => TimelineCompactDemo(zh), "timeline", "Activity feed";
  steps_checkout => StepsCheckoutDemo(zh), "steps", "Checkout", ["button"];
  steps_descriptions => StepsDescriptionsDemo(zh), "steps", "Detailed milestones", ["badge"];
  steps_clickable => StepsClickableDemo(zh), "steps", "Clickable onboarding", ["button"];
  indicator_counts => IndicatorCountsDemo(zh), "indicator", "Counts and presence", ["avatar", "badge", "button", "status"];
  mask_shapes => MaskShapesDemo(zh), "mask", "Geometric shapes";
  mask_shapes_gallery => MaskShapesGalleryDemo(zh), "mask", "Shape gallery and halves";
  stack_cards => StackCardsDemo(zh), "stack", "Stacked cards";
  hover_gallery_product => HoverGalleryProductDemo(zh), "hover-gallery", "Product angles";
  hover_3d_card => Hover3dCardDemo(zh), "hover-3d", "3D tilt card", ["card"];
  hover_3d_intensity => Hover3dIntensityDemo(zh), "hover-3d", "Tilt intensity comparison", ["card"];
  text_rotate_headline => TextRotateHeadlineDemo(zh), "text-rotate", "Rotating headline", ["button"];
  aura_spotlight => AuraSpotlightDemo(zh), "aura", "Sunrise and sunset", ["card"];
  aura_tones => AuraTonesDemo(zh), "aura", "Pier status", ["card"];
  status_presence => StatusPresenceDemo(zh), "status", "Service health";
  status_sizes => StatusSizesDemo(zh), "status", "Sizes and accessible labels";
  radial_progress_usage => RadialProgressUsageDemo(zh), "radial-progress", "Sizes and labels", ["button"];
  countdown_sale => CountdownSaleDemo(zh), "countdown", "Sale timer", web = ["gloo-timers = { version = \"0.3\", features = [\"futures\"] }"];
  diff_compare => DiffCompareDemo(zh), "diff", "Design comparison";
  rating_review => RatingReviewDemo(zh), "rating", "Review";
  number_input_cart => NumberInputCartDemo(zh), "number-input", "Quantity and weight", ["label"];
  tags_input_topics => TagsInputTopicsDemo(zh), "tags-input", "Topics", ["label"];
  file_input_upload => FileInputUploadDemo(zh), "file-input", "Documents", ["label"];
  file_input_dropzone => FileInputDropzoneDemo(zh), "file-input", "Drag-and-drop dropzone", ["badge", "button", "label"];
  swap_icons => SwapIconsDemo(zh), "swap", "Icons and text";
  dock_phone => DockPhoneDemo(zh), "dock", "Phone tabs";
  fab_speed_dial => FabSpeedDialDemo(zh), "fab", "Speed dial";
  chart_revenue => ChartRevenueDemo(zh), "chart", "Area and line";
  chart_traffic => ChartTrafficDemo(zh), "chart", "Donut";
  chart_bar => ChartBarDemo(zh), "chart", "Bar chart with tooltip", ["button"];
  data_table_users => DataTableUsersDemo(zh), "data-table", "Filter, sort, and select", ["checkbox", "input"];
  data_table_states => DataTableStatesDemo(zh), "data-table", "Pagination and states", ["button"];
  empty_projects => EmptyProjectsDemo(zh), "empty", "No projects", ["button"];
  empty_search => EmptySearchDemo(zh), "empty", "No search results", ["badge", "button"];
  empty_permission => EmptyPermissionDemo(zh), "empty", "Access restricted", ["button"];
  progress_upload => ProgressUploadDemo(zh), "progress", "Upload", ["button", "label"];
  progress_tones => ProgressTonesDemo(zh), "progress", "Semantic tones and sizes";
  progress_steps => ProgressStepsDemo(zh), "progress", "Multi-metric storage quota", ["badge"];
  table_invoices => TableInvoicesDemo(zh), "table", "Invoices";
  table_striped => TableStripedDemo(zh), "table", "Striped and compact";
  table_status => TableStatusDemo(zh), "table", "Users with avatars and actions", ["avatar", "badge", "button"];
  typography_article => TypographyArticleDemo(zh), "typography", "Article";
  alert_variants => AlertVariantsDemo(zh), "alert", "Variants";
  alert_status => AlertStatusDemo(zh), "alert", "Status";
  alert_actions => AlertActionsDemo(zh), "alert", "With icons and actions", ["button"];
  skeleton_card => SkeletonCardDemo(zh), "skeleton", "Loading profile", ["button"];
  skeleton_list => SkeletonListDemo(zh), "skeleton", "Feed and list placeholders";
  skeleton_table => SkeletonTableDemo(zh), "skeleton", "Table placeholder";
  sonner_variants => SonnerVariantsDemo(zh), "sonner", "Variants", ["button"];
  sonner_async => SonnerAsyncDemo(zh), "sonner", "Loading and status updates", ["button"];
  spinner_sizes => SpinnerSizesDemo(zh), "spinner", "Sizes";
  toast_undo => ToastUndoDemo(zh), "toast", "Undo action", ["button"];
  toast_variants => ToastVariantsDemo(zh), "toast", "Severity and placement", ["button"];
  attachment_states => AttachmentStatesDemo(zh), "attachment", "Upload states";
  attachment_gallery => AttachmentGalleryDemo(zh), "attachment", "Sizes and vertical cards";
  bubble_chat => BubbleChatDemo(zh), "bubble", "Variants";
  bubble_reactions => BubbleReactionsDemo(zh), "bubble", "Variants and reactions";
  marker_variants => MarkerVariantsDemo(zh), "marker", "Variants";
  message_thread => MessageThreadDemo(zh), "message", "Thread", ["bubble"];
  message_scroller_chat => MessageScrollerChatDemo(zh), "message-scroller", "Follow new messages", ["button"];
  filter_pills => FilterPillsDemo(zh), "filter", "Filter pills";
  link_variants => LinkVariantsDemo(zh), "link", "Link variants";
  loading_variants => LoadingVariantsDemo(zh), "loading", "Loading variants";
  join_items => JoinItemsDemo(zh), "join", "Joined controls", ["button", "input"];
  join_vertical => JoinVerticalDemo(zh), "join", "Vertical stack and filter bar", ["button", "input"];
  navbar_slots => NavbarSlotsDemo(zh), "navbar", "Navbar slots", ["button"];
  navbar_search => NavbarSearchDemo(zh), "navbar", "Search and avatar", ["avatar", "badge", "input"];
  navbar_surface => NavbarSurfaceDemo(zh), "navbar", "Primary and subtle surfaces", ["button"];
  hero_showcase => HeroShowcaseDemo(zh), "hero", "Hero showcase", ["button"];
  hero_split => HeroSplitDemo(zh), "hero", "Split with visual", ["badge", "button"];
  hero_auth => HeroAuthDemo(zh), "hero", "Hero with sign-in card", ["button", "card", "input", "label"];
  footer_columns => FooterColumnsDemo(zh), "footer", "Footer columns";
  footer_centered => FooterCenteredDemo(zh), "footer", "Centered social footer";
  footer_newsletter => FooterNewsletterDemo(zh), "footer", "Newsletter subscription", ["button", "input", "label"];
  megamenu_columns => MegamenuColumnsDemo(zh), "megamenu", "Megamenu columns";
  validator_states => ValidatorStatesDemo(zh), "validator", "Validation states", ["input"], web = ["wasm-bindgen = \"0.2\"", "web-sys = { version = \"0.3\", features = [\"Event\", \"HtmlInputElement\", \"ValidityState\"] }"];
  color_picker_swatches => ColorPickerSwatchesDemo(zh), "color-picker", "Swatches and hex input";
  toolbar_workbench => ToolbarWorkbenchDemo(zh), "toolbar", "Workbench controls";
}

#[cfg(test)]
fn demo_name(module: &str) -> String {
  let mut name: String = module
    .split('_')
    .map(|word| {
      let mut chars = word.chars();
      chars
        .next()
        .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
        .unwrap_or_default()
    })
    .collect();
  name.push_str("Demo");
  name
}
