# Component Catalog

This page is generated from the docs catalog builder. Update it by running:

```bash
node scripts/docs-catalog-markdown.mjs
```

The catalog is derived from registry entries, templates, component docs,
crate features, and crate modules. It intentionally does not include visual
preview routes, screenshot artifacts, or generated JSON metadata.

Public components: 102

## Groups

### Actions

- [Button](button.md): Button component with variants, sizes, and density-aware spacing.
- [Button Group](button-group.md): Button Group component for grouped command buttons.
- [Command](command.md): Command list whose root links the input to the list and highlights options.
- [Fab](fab.md): Styled floating action button with an optional speed dial.
- [Kbd](kbd.md): Styled keyboard shortcut hint.
- [Swap](swap.md): Styled toggle button that swaps between two elements.
- [Theme Controller](theme-controller.md): Applies, follows, and remembers the color theme on the document root.
- [Toggle](toggle.md): Toggle component for controlled pressed button states.
- [Toggle Group](toggle-group.md): Toggle Group whose root owns the pressed item, or items.
- [Toolbar](toolbar.md): Accessible composite toolbar with roving arrow-key focus and semantic separators.

### Forms

- [Calendar](calendar.md): Calendar components backed by pure date grid primitives.
- [Checkbox](checkbox.md): Checkbox component with checked and disabled states.
- [Color Picker](color-picker.md): Compact hex color input with native swatch trigger and preset swatches.
- [Date Picker](date-picker.md): Date Picker trigger, value, and popover content parts for composing Calendar.
- [Date Time Picker](date-time-picker.md): Date Time Picker with calendar+time columns, standalone TimePicker, and full-wheel DateTimeWheel.
- [Field](field.md): Form field layout composition parts.
- [File Input](file-input.md): Styled native file input that passes the change event through.
- [Filter](filter.md): Radio-style filter pill bar with automatic reset button when an option is selected.
- [Input](input.md): Input component with disabled and invalid states.
- [Input Group](input-group.md): Input Group component for addons, controls, and actions around inputs.
- [Input OTP](input-otp.md): One-time code input whose root owns the code.
- [Label](label.md): Label component for associating text with form controls.
- [Native Select](native-select.md): Styled native select, optgroup, and option components.
- [Number Input](number-input.md): Styled number field with stepping buttons and spinbutton keys.
- [Radio Group](radio-group.md): Radio Group whose root owns the checked value.
- [Rating](rating.md): Styled star rating built on a native radio group.
- [Select](select.md): Select components backed by primitive configuration types.
- [Slider](slider.md): Adjust a value or a range with horizontal or vertical sliders.
- [Switch](switch.md): Switch component with checked and disabled states.
- [Tags Input](tags-input.md): Styled tag list with removable chips and a text input.
- [Textarea](textarea.md): Textarea component with disabled and invalid states.
- [Validator](validator.md): Declarative form validation wrapper and accessible hint message.

### Overlays

- [Alert Dialog](alert-dialog.md): Alert dialog confirmation components backed by dialog primitive configuration.
- [Combobox](combobox.md): Controlled searchable selection parts backed by popover primitive configuration.
- [Context Menu](context-menu.md): Controlled context menu parts backed by dropdown primitive configuration.
- [Dialog](dialog.md): Dialog overlay components backed by primitive configuration types.
- [Drawer](drawer.md): Mobile-oriented bottom drawer components backed by dialog primitive configuration.
- [Dropdown](dropdown.md): Dropdown menu components backed by primitive configuration types.
- [Hover Card](hover-card.md): Controlled rich preview content backed by popover primitive configuration.
- [Menubar](menubar.md): Controlled menubar parts backed by dropdown primitive configuration.
- [Popover](popover.md): Popover content components backed by primitive configuration types.
- [Sheet](sheet.md): Side sheet overlay components backed by dialog primitive configuration.
- [Tooltip](tooltip.md): Tooltip content component backed by primitive configuration types.

### Navigation

- [Breadcrumb](breadcrumb.md): Semantic breadcrumb navigation composition parts.
- [Code Tabs](code-tabs.md): Underlined code comparison tabs with roving keyboard navigation and code panels.
- [Dock](dock.md): Styled bottom navigation bar of links or buttons.
- [Link](link.md): Styled anchor links with semantic color variants, underline modes, and safe URL filtering.
- [Megamenu](megamenu.md): Multi-column navigation panel with keyboard Escape dismissal and safe links.
- [Menu](menu.md): Vertical navigation list with titles, active items, and collapsible groups.
- [Navbar](navbar.md): Top-level application navigation bar with start, center, and end slots.
- [Navigation Menu](navigation-menu.md): Controlled navigation menu parts with navigation semantics.
- [Pagination](pagination.md): Pagination component with link, item, and ellipsis parts.
- [Sidebar](sidebar.md): Sidebar shell whose provider owns the collapsed and off-canvas state, with navigation parts.
- [Steps](steps.md): Styled numbered steps with complete, current, and upcoming states.
- [Tabs](tabs.md): Tabs components with controlled active state.
- [Tree](tree.md): Tree of items that expand and collapse, with WAI-ARIA tree keyboard navigation.

### Layout

- [Accordion](accordion.md): Accordion whose root owns which items are open.
- [Aspect Ratio](aspect-ratio.md): Fixed-ratio media and content slot.
- [Aura](aura.md): Soft semantic glow backdrop for spotlighting hero cards and feature panels.
- [Card](card.md): Card component with header, content, and footer parts.
- [Carousel](carousel.md): Carousel whose root owns the selected slide.
- [Collapsible](collapsible.md): Collapsible section whose root owns whether it is open.
- [Direction](direction.md): Direction component for scoped native ltr/rtl text direction.
- [Footer](footer.md): Semantic page footer with multi-column navigation and centered layout modes.
- [Hero](hero.md): Full-width showcase section with centered content and optional overlay.
- [Indicator](indicator.md): Styled corner indicator wrapper and placed item.
- [Item](item.md): Generic list item composition parts.
- [Join](join.md): Grouping container that collapses adjacent border radii for buttons, inputs, and selects.
- [Mask](mask.md): Geometric clip-path mask wrapper with squircle, heart, star, hexagon, and half-crop shapes.
- [Mockup](mockup.md): Browser, window, code, and phone frames for showing content.
- [Resizable](resizable.md): Controlled resizable panel group, panel, and handle parts.
- [Scroll Area](scroll-area.md): Native scroll area wrapper with styled viewport and scrollbar parts.
- [Separator](separator.md): Separator component for visual or semantic content division.
- [Stack](stack.md): Stacked card and element deck with directional depth offsets.

### Data Display

- [Avatar](avatar.md): Avatar component with image and fallback parts.
- [Badge](badge.md): Badge component with static status variants.
- [Chart](chart.md): Source-copy friendly SVG chart composition parts.
- [Countdown](countdown.md): Styled countdown timer for app-owned remaining seconds.
- [Data Table](data-table.md): Controlled Data Table composition parts and state helpers.
- [Diff](diff.md): Styled before-and-after comparison with a keyboard-accessible divider.
- [Empty](empty.md): Empty-state layout composition parts.
- [Hover 3d](hover-3d.md): Interactive 3D perspective tilt card that responds to pointer zones without JS eval.
- [Hover Gallery](hover-gallery.md): Interactive multi-image gallery that switches frames as the pointer moves across horizontal zones.
- [Progress](progress.md): Progress component with accessible value semantics.
- [Radial Progress](radial-progress.md): Styled circular progress bar with a centered label.
- [Stat](stat.md): Styled statistic group with title, value, description, and figure.
- [Table](table.md): Table component with styled table parts.
- [Text Rotate](text-rotate.md): Vertical rotating phrase switcher with smooth slide-and-fade transitions.
- [Timeline](timeline.md): Styled ordered timeline with time, marker, and content parts.
- [Typography](typography.md): Styled semantic typography parts.

### Feedback

- [Alert](alert.md): Alert component with title and description parts.
- [Loading](loading.md): Accessible loading indicator supporting spinner, dots, ring, ball, bars, and infinity variants.
- [Skeleton](skeleton.md): Skeleton component for loading placeholders.
- [Sonner](sonner.md): Opinionated toast notification parts and queue helpers.
- [Spinner](spinner.md): Spinner component for loading status feedback.
- [Status](status.md): Styled status dot with an optional accessible label.
- [Toast](toast.md): Controlled toast notification parts and queue helpers.

### Messaging

- [Attachment](attachment.md): Attachment component for provider-neutral file preview rows and actions.
- [Bubble](bubble.md): Bubble component for provider-neutral message surfaces and reactions.
- [Marker](marker.md): Marker component for inline status, bordered rows, and labeled separators.
- [Message](message.md): Message component for provider-neutral chat row layout.
- [Message Scroller](message-scroller.md): Controlled message scroller composition parts with pure scroll intent helpers.

## Full Index

| Component | Description | CLI | Feature | Template | Source Target |
| --- | --- | --- | --- | --- | --- |
| [Accordion](accordion.md) | Accordion whose root owns which items are open. | `dxui add accordion` | `accordion` | `crates/dioxus-shadcn-cli/templates/accordion.rs` | `src/components/ui/accordion.rs` |
| [Alert](alert.md) | Alert component with title and description parts. | `dxui add alert` | `alert` | `crates/dioxus-shadcn-cli/templates/alert.rs` | `src/components/ui/alert.rs` |
| [Alert Dialog](alert-dialog.md) | Alert dialog confirmation components backed by dialog primitive configuration. | `dxui add alert-dialog` | `alert-dialog` | `crates/dioxus-shadcn-cli/templates/alert_dialog.rs` | `src/components/ui/alert_dialog.rs` |
| [Aspect Ratio](aspect-ratio.md) | Fixed-ratio media and content slot. | `dxui add aspect-ratio` | `aspect-ratio` | `crates/dioxus-shadcn-cli/templates/aspect_ratio.rs` | `src/components/ui/aspect_ratio.rs` |
| [Attachment](attachment.md) | Attachment component for provider-neutral file preview rows and actions. | `dxui add attachment` | `attachment` | `crates/dioxus-shadcn-cli/templates/attachment.rs` | `src/components/ui/attachment.rs` |
| [Aura](aura.md) | Soft semantic glow backdrop for spotlighting hero cards and feature panels. | `dxui add aura` | `aura` | `crates/dioxus-shadcn-cli/templates/aura.rs` | `src/components/ui/aura.rs` |
| [Avatar](avatar.md) | Avatar component with image and fallback parts. | `dxui add avatar` | `avatar` | `crates/dioxus-shadcn-cli/templates/avatar.rs` | `src/components/ui/avatar.rs` |
| [Badge](badge.md) | Badge component with static status variants. | `dxui add badge` | `badge` | `crates/dioxus-shadcn-cli/templates/badge.rs` | `src/components/ui/badge.rs` |
| [Breadcrumb](breadcrumb.md) | Semantic breadcrumb navigation composition parts. | `dxui add breadcrumb` | `breadcrumb` | `crates/dioxus-shadcn-cli/templates/breadcrumb.rs` | `src/components/ui/breadcrumb.rs` |
| [Bubble](bubble.md) | Bubble component for provider-neutral message surfaces and reactions. | `dxui add bubble` | `bubble` | `crates/dioxus-shadcn-cli/templates/bubble.rs` | `src/components/ui/bubble.rs` |
| [Button](button.md) | Button component with variants, sizes, and density-aware spacing. | `dxui add button` | `button` | `crates/dioxus-shadcn-cli/templates/button.rs` | `src/components/ui/button.rs` |
| [Button Group](button-group.md) | Button Group component for grouped command buttons. | `dxui add button-group` | `button-group` | `crates/dioxus-shadcn-cli/templates/button_group.rs` | `src/components/ui/button_group.rs` |
| [Calendar](calendar.md) | Calendar components backed by pure date grid primitives. | `dxui add calendar` | `calendar` | `crates/dioxus-shadcn-cli/templates/calendar.rs` | `src/components/ui/calendar.rs` |
| [Card](card.md) | Card component with header, content, and footer parts. | `dxui add card` | `card` | `crates/dioxus-shadcn-cli/templates/card.rs` | `src/components/ui/card.rs` |
| [Carousel](carousel.md) | Carousel whose root owns the selected slide. | `dxui add carousel` | `carousel` | `crates/dioxus-shadcn-cli/templates/carousel.rs` | `src/components/ui/carousel.rs` |
| [Chart](chart.md) | Source-copy friendly SVG chart composition parts. | `dxui add chart` | `chart` | `crates/dioxus-shadcn-cli/templates/chart.rs` | `src/components/ui/chart.rs` |
| [Checkbox](checkbox.md) | Checkbox component with checked and disabled states. | `dxui add checkbox` | `checkbox` | `crates/dioxus-shadcn-cli/templates/checkbox.rs` | `src/components/ui/checkbox.rs` |
| [Code Tabs](code-tabs.md) | Underlined code comparison tabs with roving keyboard navigation and code panels. | `dxui add code-tabs` | `code-tabs` | `crates/dioxus-shadcn-cli/templates/code_tabs.rs` | `src/components/ui/code_tabs.rs` |
| [Collapsible](collapsible.md) | Collapsible section whose root owns whether it is open. | `dxui add collapsible` | `collapsible` | `crates/dioxus-shadcn-cli/templates/collapsible.rs` | `src/components/ui/collapsible.rs` |
| [Color Picker](color-picker.md) | Compact hex color input with native swatch trigger and preset swatches. | `dxui add color-picker` | `color-picker` | `crates/dioxus-shadcn-cli/templates/color_picker.rs` | `src/components/ui/color_picker.rs` |
| [Combobox](combobox.md) | Controlled searchable selection parts backed by popover primitive configuration. | `dxui add combobox` | `combobox` | `crates/dioxus-shadcn-cli/templates/combobox.rs` | `src/components/ui/combobox.rs` |
| [Command](command.md) | Command list whose root links the input to the list and highlights options. | `dxui add command` | `command` | `crates/dioxus-shadcn-cli/templates/command.rs` | `src/components/ui/command.rs` |
| [Context Menu](context-menu.md) | Controlled context menu parts backed by dropdown primitive configuration. | `dxui add context-menu` | `context-menu` | `crates/dioxus-shadcn-cli/templates/context_menu.rs` | `src/components/ui/context_menu.rs` |
| [Countdown](countdown.md) | Styled countdown timer for app-owned remaining seconds. | `dxui add countdown` | `countdown` | `crates/dioxus-shadcn-cli/templates/countdown.rs` | `src/components/ui/countdown.rs` |
| [Data Table](data-table.md) | Controlled Data Table composition parts and state helpers. | `dxui add data-table` | `data-table` | `crates/dioxus-shadcn-cli/templates/data_table.rs` | `src/components/ui/data_table.rs` |
| [Date Picker](date-picker.md) | Date Picker trigger, value, and popover content parts for composing Calendar. | `dxui add date-picker` | `date-picker` | `crates/dioxus-shadcn-cli/templates/date_picker.rs` | `src/components/ui/date_picker.rs` |
| [Date Time Picker](date-time-picker.md) | Date Time Picker with calendar+time columns, standalone TimePicker, and full-wheel DateTimeWheel. | `dxui add date-time-picker` | `date-time-picker` | `crates/dioxus-shadcn-cli/templates/date_time_picker.rs` | `src/components/ui/date_time_picker.rs` |
| [Dialog](dialog.md) | Dialog overlay components backed by primitive configuration types. | `dxui add dialog` | `dialog` | `crates/dioxus-shadcn-cli/templates/dialog.rs` | `src/components/ui/dialog.rs` |
| [Diff](diff.md) | Styled before-and-after comparison with a keyboard-accessible divider. | `dxui add diff` | `diff` | `crates/dioxus-shadcn-cli/templates/diff.rs` | `src/components/ui/diff.rs` |
| [Direction](direction.md) | Direction component for scoped native ltr/rtl text direction. | `dxui add direction` | `direction` | `crates/dioxus-shadcn-cli/templates/direction.rs` | `src/components/ui/direction.rs` |
| [Dock](dock.md) | Styled bottom navigation bar of links or buttons. | `dxui add dock` | `dock` | `crates/dioxus-shadcn-cli/templates/dock.rs` | `src/components/ui/dock.rs` |
| [Drawer](drawer.md) | Mobile-oriented bottom drawer components backed by dialog primitive configuration. | `dxui add drawer` | `drawer` | `crates/dioxus-shadcn-cli/templates/drawer.rs` | `src/components/ui/drawer.rs` |
| [Dropdown](dropdown.md) | Dropdown menu components backed by primitive configuration types. | `dxui add dropdown` | `dropdown` | `crates/dioxus-shadcn-cli/templates/dropdown.rs` | `src/components/ui/dropdown.rs` |
| [Empty](empty.md) | Empty-state layout composition parts. | `dxui add empty` | `empty` | `crates/dioxus-shadcn-cli/templates/empty.rs` | `src/components/ui/empty.rs` |
| [Fab](fab.md) | Styled floating action button with an optional speed dial. | `dxui add fab` | `fab` | `crates/dioxus-shadcn-cli/templates/fab.rs` | `src/components/ui/fab.rs` |
| [Field](field.md) | Form field layout composition parts. | `dxui add field` | `field` | `crates/dioxus-shadcn-cli/templates/field.rs` | `src/components/ui/field.rs` |
| [File Input](file-input.md) | Styled native file input that passes the change event through. | `dxui add file-input` | `file-input` | `crates/dioxus-shadcn-cli/templates/file_input.rs` | `src/components/ui/file_input.rs` |
| [Filter](filter.md) | Radio-style filter pill bar with automatic reset button when an option is selected. | `dxui add filter` | `filter` | `crates/dioxus-shadcn-cli/templates/filter.rs` | `src/components/ui/filter.rs` |
| [Footer](footer.md) | Semantic page footer with multi-column navigation and centered layout modes. | `dxui add footer` | `footer` | `crates/dioxus-shadcn-cli/templates/footer.rs` | `src/components/ui/footer.rs` |
| [Hero](hero.md) | Full-width showcase section with centered content and optional overlay. | `dxui add hero` | `hero` | `crates/dioxus-shadcn-cli/templates/hero.rs` | `src/components/ui/hero.rs` |
| [Hover 3d](hover-3d.md) | Interactive 3D perspective tilt card that responds to pointer zones without JS eval. | `dxui add hover-3d` | `hover-3d` | `crates/dioxus-shadcn-cli/templates/hover_3d.rs` | `src/components/ui/hover_3d.rs` |
| [Hover Card](hover-card.md) | Controlled rich preview content backed by popover primitive configuration. | `dxui add hover-card` | `hover-card` | `crates/dioxus-shadcn-cli/templates/hover_card.rs` | `src/components/ui/hover_card.rs` |
| [Hover Gallery](hover-gallery.md) | Interactive multi-image gallery that switches frames as the pointer moves across horizontal zones. | `dxui add hover-gallery` | `hover-gallery` | `crates/dioxus-shadcn-cli/templates/hover_gallery.rs` | `src/components/ui/hover_gallery.rs` |
| [Indicator](indicator.md) | Styled corner indicator wrapper and placed item. | `dxui add indicator` | `indicator` | `crates/dioxus-shadcn-cli/templates/indicator.rs` | `src/components/ui/indicator.rs` |
| [Input](input.md) | Input component with disabled and invalid states. | `dxui add input` | `input` | `crates/dioxus-shadcn-cli/templates/input.rs` | `src/components/ui/input.rs` |
| [Input Group](input-group.md) | Input Group component for addons, controls, and actions around inputs. | `dxui add input-group` | `input-group` | `crates/dioxus-shadcn-cli/templates/input_group.rs` | `src/components/ui/input_group.rs` |
| [Input OTP](input-otp.md) | One-time code input whose root owns the code. | `dxui add input-otp` | `input-otp` | `crates/dioxus-shadcn-cli/templates/input_otp.rs` | `src/components/ui/input_otp.rs` |
| [Item](item.md) | Generic list item composition parts. | `dxui add item` | `item` | `crates/dioxus-shadcn-cli/templates/item.rs` | `src/components/ui/item.rs` |
| [Join](join.md) | Grouping container that collapses adjacent border radii for buttons, inputs, and selects. | `dxui add join` | `join` | `crates/dioxus-shadcn-cli/templates/join.rs` | `src/components/ui/join.rs` |
| [Kbd](kbd.md) | Styled keyboard shortcut hint. | `dxui add kbd` | `kbd` | `crates/dioxus-shadcn-cli/templates/kbd.rs` | `src/components/ui/kbd.rs` |
| [Label](label.md) | Label component for associating text with form controls. | `dxui add label` | `label` | `crates/dioxus-shadcn-cli/templates/label.rs` | `src/components/ui/label.rs` |
| [Link](link.md) | Styled anchor links with semantic color variants, underline modes, and safe URL filtering. | `dxui add link` | `link` | `crates/dioxus-shadcn-cli/templates/link.rs` | `src/components/ui/link.rs` |
| [Loading](loading.md) | Accessible loading indicator supporting spinner, dots, ring, ball, bars, and infinity variants. | `dxui add loading` | `loading` | `crates/dioxus-shadcn-cli/templates/loading.rs` | `src/components/ui/loading.rs` |
| [Marker](marker.md) | Marker component for inline status, bordered rows, and labeled separators. | `dxui add marker` | `marker` | `crates/dioxus-shadcn-cli/templates/marker.rs` | `src/components/ui/marker.rs` |
| [Mask](mask.md) | Geometric clip-path mask wrapper with squircle, heart, star, hexagon, and half-crop shapes. | `dxui add mask` | `mask` | `crates/dioxus-shadcn-cli/templates/mask.rs` | `src/components/ui/mask.rs` |
| [Megamenu](megamenu.md) | Multi-column navigation panel with keyboard Escape dismissal and safe links. | `dxui add megamenu` | `megamenu` | `crates/dioxus-shadcn-cli/templates/megamenu.rs` | `src/components/ui/megamenu.rs` |
| [Menu](menu.md) | Vertical navigation list with titles, active items, and collapsible groups. | `dxui add menu` | `menu` | `crates/dioxus-shadcn-cli/templates/menu.rs` | `src/components/ui/menu.rs` |
| [Menubar](menubar.md) | Controlled menubar parts backed by dropdown primitive configuration. | `dxui add menubar` | `menubar` | `crates/dioxus-shadcn-cli/templates/menubar.rs` | `src/components/ui/menubar.rs` |
| [Message](message.md) | Message component for provider-neutral chat row layout. | `dxui add message` | `message` | `crates/dioxus-shadcn-cli/templates/message.rs` | `src/components/ui/message.rs` |
| [Message Scroller](message-scroller.md) | Controlled message scroller composition parts with pure scroll intent helpers. | `dxui add message-scroller` | `message-scroller` | `crates/dioxus-shadcn-cli/templates/message_scroller.rs` | `src/components/ui/message_scroller.rs` |
| [Mockup](mockup.md) | Browser, window, code, and phone frames for showing content. | `dxui add mockup` | `mockup` | `crates/dioxus-shadcn-cli/templates/mockup.rs` | `src/components/ui/mockup.rs` |
| [Native Select](native-select.md) | Styled native select, optgroup, and option components. | `dxui add native-select` | `native-select` | `crates/dioxus-shadcn-cli/templates/native_select.rs` | `src/components/ui/native_select.rs` |
| [Navbar](navbar.md) | Top-level application navigation bar with start, center, and end slots. | `dxui add navbar` | `navbar` | `crates/dioxus-shadcn-cli/templates/navbar.rs` | `src/components/ui/navbar.rs` |
| [Navigation Menu](navigation-menu.md) | Controlled navigation menu parts with navigation semantics. | `dxui add navigation-menu` | `navigation-menu` | `crates/dioxus-shadcn-cli/templates/navigation_menu.rs` | `src/components/ui/navigation_menu.rs` |
| [Number Input](number-input.md) | Styled number field with stepping buttons and spinbutton keys. | `dxui add number-input` | `number-input` | `crates/dioxus-shadcn-cli/templates/number_input.rs` | `src/components/ui/number_input.rs` |
| [Pagination](pagination.md) | Pagination component with link, item, and ellipsis parts. | `dxui add pagination` | `pagination` | `crates/dioxus-shadcn-cli/templates/pagination.rs` | `src/components/ui/pagination.rs` |
| [Popover](popover.md) | Popover content components backed by primitive configuration types. | `dxui add popover` | `popover` | `crates/dioxus-shadcn-cli/templates/popover.rs` | `src/components/ui/popover.rs` |
| [Progress](progress.md) | Progress component with accessible value semantics. | `dxui add progress` | `progress` | `crates/dioxus-shadcn-cli/templates/progress.rs` | `src/components/ui/progress.rs` |
| [Radial Progress](radial-progress.md) | Styled circular progress bar with a centered label. | `dxui add radial-progress` | `radial-progress` | `crates/dioxus-shadcn-cli/templates/radial_progress.rs` | `src/components/ui/radial_progress.rs` |
| [Radio Group](radio-group.md) | Radio Group whose root owns the checked value. | `dxui add radio-group` | `radio-group` | `crates/dioxus-shadcn-cli/templates/radio_group.rs` | `src/components/ui/radio_group.rs` |
| [Rating](rating.md) | Styled star rating built on a native radio group. | `dxui add rating` | `rating` | `crates/dioxus-shadcn-cli/templates/rating.rs` | `src/components/ui/rating.rs` |
| [Resizable](resizable.md) | Controlled resizable panel group, panel, and handle parts. | `dxui add resizable` | `resizable` | `crates/dioxus-shadcn-cli/templates/resizable.rs` | `src/components/ui/resizable.rs` |
| [Scroll Area](scroll-area.md) | Native scroll area wrapper with styled viewport and scrollbar parts. | `dxui add scroll-area` | `scroll-area` | `crates/dioxus-shadcn-cli/templates/scroll_area.rs` | `src/components/ui/scroll_area.rs` |
| [Select](select.md) | Select components backed by primitive configuration types. | `dxui add select` | `select` | `crates/dioxus-shadcn-cli/templates/select.rs` | `src/components/ui/select.rs` |
| [Separator](separator.md) | Separator component for visual or semantic content division. | `dxui add separator` | `separator` | `crates/dioxus-shadcn-cli/templates/separator.rs` | `src/components/ui/separator.rs` |
| [Sheet](sheet.md) | Side sheet overlay components backed by dialog primitive configuration. | `dxui add sheet` | `sheet` | `crates/dioxus-shadcn-cli/templates/sheet.rs` | `src/components/ui/sheet.rs` |
| [Sidebar](sidebar.md) | Sidebar shell whose provider owns the collapsed and off-canvas state, with navigation parts. | `dxui add sidebar` | `sidebar` | `crates/dioxus-shadcn-cli/templates/sidebar.rs` | `src/components/ui/sidebar.rs` |
| [Skeleton](skeleton.md) | Skeleton component for loading placeholders. | `dxui add skeleton` | `skeleton` | `crates/dioxus-shadcn-cli/templates/skeleton.rs` | `src/components/ui/skeleton.rs` |
| [Slider](slider.md) | Adjust a value or a range with horizontal or vertical sliders. | `dxui add slider` | `slider` | `crates/dioxus-shadcn-cli/templates/slider.rs` | `src/components/ui/slider.rs` |
| [Sonner](sonner.md) | Opinionated toast notification parts and queue helpers. | `dxui add sonner` | `sonner` | `crates/dioxus-shadcn-cli/templates/sonner.rs` | `src/components/ui/sonner.rs` |
| [Spinner](spinner.md) | Spinner component for loading status feedback. | `dxui add spinner` | `spinner` | `crates/dioxus-shadcn-cli/templates/spinner.rs` | `src/components/ui/spinner.rs` |
| [Stack](stack.md) | Stacked card and element deck with directional depth offsets. | `dxui add stack` | `stack` | `crates/dioxus-shadcn-cli/templates/stack.rs` | `src/components/ui/stack.rs` |
| [Stat](stat.md) | Styled statistic group with title, value, description, and figure. | `dxui add stat` | `stat` | `crates/dioxus-shadcn-cli/templates/stat.rs` | `src/components/ui/stat.rs` |
| [Status](status.md) | Styled status dot with an optional accessible label. | `dxui add status` | `status` | `crates/dioxus-shadcn-cli/templates/status.rs` | `src/components/ui/status.rs` |
| [Steps](steps.md) | Styled numbered steps with complete, current, and upcoming states. | `dxui add steps` | `steps` | `crates/dioxus-shadcn-cli/templates/steps.rs` | `src/components/ui/steps.rs` |
| [Swap](swap.md) | Styled toggle button that swaps between two elements. | `dxui add swap` | `swap` | `crates/dioxus-shadcn-cli/templates/swap.rs` | `src/components/ui/swap.rs` |
| [Switch](switch.md) | Switch component with checked and disabled states. | `dxui add switch` | `switch` | `crates/dioxus-shadcn-cli/templates/switch.rs` | `src/components/ui/switch.rs` |
| [Table](table.md) | Table component with styled table parts. | `dxui add table` | `table` | `crates/dioxus-shadcn-cli/templates/table.rs` | `src/components/ui/table.rs` |
| [Tabs](tabs.md) | Tabs components with controlled active state. | `dxui add tabs` | `tabs` | `crates/dioxus-shadcn-cli/templates/tabs.rs` | `src/components/ui/tabs.rs` |
| [Tags Input](tags-input.md) | Styled tag list with removable chips and a text input. | `dxui add tags-input` | `tags-input` | `crates/dioxus-shadcn-cli/templates/tags_input.rs` | `src/components/ui/tags_input.rs` |
| [Text Rotate](text-rotate.md) | Vertical rotating phrase switcher with smooth slide-and-fade transitions. | `dxui add text-rotate` | `text-rotate` | `crates/dioxus-shadcn-cli/templates/text_rotate.rs` | `src/components/ui/text_rotate.rs` |
| [Textarea](textarea.md) | Textarea component with disabled and invalid states. | `dxui add textarea` | `textarea` | `crates/dioxus-shadcn-cli/templates/textarea.rs` | `src/components/ui/textarea.rs` |
| [Theme Controller](theme-controller.md) | Applies, follows, and remembers the color theme on the document root. | `dxui add theme-controller` | `theme-controller` | `crates/dioxus-shadcn-cli/templates/theme_controller.rs` | `src/components/ui/theme_controller.rs` |
| [Timeline](timeline.md) | Styled ordered timeline with time, marker, and content parts. | `dxui add timeline` | `timeline` | `crates/dioxus-shadcn-cli/templates/timeline.rs` | `src/components/ui/timeline.rs` |
| [Toast](toast.md) | Controlled toast notification parts and queue helpers. | `dxui add toast` | `toast` | `crates/dioxus-shadcn-cli/templates/toast.rs` | `src/components/ui/toast.rs` |
| [Toggle](toggle.md) | Toggle component for controlled pressed button states. | `dxui add toggle` | `toggle` | `crates/dioxus-shadcn-cli/templates/toggle.rs` | `src/components/ui/toggle.rs` |
| [Toggle Group](toggle-group.md) | Toggle Group whose root owns the pressed item, or items. | `dxui add toggle-group` | `toggle-group` | `crates/dioxus-shadcn-cli/templates/toggle_group.rs` | `src/components/ui/toggle_group.rs` |
| [Toolbar](toolbar.md) | Accessible composite toolbar with roving arrow-key focus and semantic separators. | `dxui add toolbar` | `toolbar` | `crates/dioxus-shadcn-cli/templates/toolbar.rs` | `src/components/ui/toolbar.rs` |
| [Tooltip](tooltip.md) | Tooltip content component backed by primitive configuration types. | `dxui add tooltip` | `tooltip` | `crates/dioxus-shadcn-cli/templates/tooltip.rs` | `src/components/ui/tooltip.rs` |
| [Tree](tree.md) | Tree of items that expand and collapse, with WAI-ARIA tree keyboard navigation. | `dxui add tree` | `tree` | `crates/dioxus-shadcn-cli/templates/tree.rs` | `src/components/ui/tree.rs` |
| [Typography](typography.md) | Styled semantic typography parts. | `dxui add typography` | `typography` | `crates/dioxus-shadcn-cli/templates/typography.rs` | `src/components/ui/typography.rs` |
| [Validator](validator.md) | Declarative form validation wrapper and accessible hint message. | `dxui add validator` | `validator` | `crates/dioxus-shadcn-cli/templates/validator.rs` | `src/components/ui/validator.rs` |
