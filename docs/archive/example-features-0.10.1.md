# Example feature audit at v0.10.1

This is a historical input to [RFC 0087](../rfcs/0087-installable-examples.md).
Use the example declarations as the source of truth when implementing M229.
Rows show working additions to the page feature. No exhaustive search for
minimal subsets was performed.

## Method

At `7ee2084b`, take each of the 182 modules listed in
[the index](../../site/src/examples/mod.rs) in declaration order. Create
an isolated edition 2024 library manifest outside the workspace with Dioxus
0.7 (locked to 0.7.10) and a path dependency on the styled crate. Expose
only that module from `lib.rs` using `#[path]`. Run `cargo check --offline`
on the host with just the catalog feature. For the 99 E0432 failures, enable
the extra features below and check again. The remaining 83 passed unchanged.
All 182 passed the second configuration. This measures compilation only.

The compiler can truncate gated import diagnostics. For `sheet_filter`, a
second check exposed `switch` after the first four features were supplied.
Always compile the final set. Site-wide compilation can hide missing imports.

## Additional features by example

| Page feature | Module | Additional features |
| --- | --- | --- |
| `command` | `command_dialog` | `button, dialog, kbd` |
| `mockup` | `mockup_window` | `badge` |
| `theme-controller` | `theme_controller_picker` | `toggle-group` |
| `checkbox` | `checkbox_basic` | `label` |
| `checkbox` | `checkbox_cards` | `badge, label` |
| `date-picker` | `date_picker_basic` | `label` |
| `date-picker` | `date_picker_input` | `label` |
| `date-time-picker` | `date_time_picker_calendar` | `button, label` |
| `date-time-picker` | `date_time_picker_wheel` | `label` |
| `field` | `field_basic` | `input` |
| `input` | `input_states` | `label` |
| `input` | `input_icons` | `button, label` |
| `input` | `input_validation` | `label` |
| `input-otp` | `input_otp_basic` | `label` |
| `label` | `label_basic` | `input, switch` |
| `native-select` | `native_select_basic` | `label` |
| `radio-group` | `radio_group_basic` | `label` |
| `radio-group` | `radio_group_cards` | `badge, label` |
| `radio-group` | `radio_group_horizontal` | `label` |
| `select` | `select_basic` | `label` |
| `slider` | `slider_basic` | `label` |
| `slider` | `slider_range` | `label` |
| `switch` | `switch_basic` | `label` |
| `switch` | `switch_settings` | `badge, label` |
| `textarea` | `textarea_basic` | `label` |
| `textarea` | `textarea_form` | `button, label` |
| `alert-dialog` | `alert_dialog_confirm` | `button` |
| `alert-dialog` | `alert_dialog_input` | `button, input, label` |
| `combobox` | `combobox_search` | `label` |
| `combobox` | `combobox_groups` | `label` |
| `dialog` | `dialog_form` | `button, input, label` |
| `dialog` | `dialog_scrollable` | `button` |
| `dialog` | `dialog_share` | `badge, button, input, label` |
| `drawer` | `drawer_basic` | `button` |
| `drawer` | `drawer_actions` | `button` |
| `dropdown` | `dropdown_actions` | `button` |
| `dropdown` | `dropdown_options` | `button` |
| `popover` | `popover_basic` | `button, input, label` |
| `popover` | `popover_filter` | `badge, button, checkbox, label` |
| `sheet` | `sheet_side` | `button` |
| `sheet` | `sheet_filter` | `badge, button, input, label, switch` |
| `tooltip` | `tooltip_sides` | `button` |
| `tooltip` | `tooltip_shortcut` | `button, kbd` |
| `breadcrumb` | `breadcrumb_custom` | `badge` |
| `pagination` | `pagination_summary` | `button` |
| `tabs` | `tabs_account` | `input, label` |
| `tabs` | `tabs_underline` | `badge` |
| `accordion` | `accordion_multiple` | `button` |
| `accordion` | `accordion_bordered` | `badge` |
| `card` | `card_basic` | `button, input, label` |
| `card` | `card_variants` | `badge, button` |
| `card` | `card_media` | `badge, button` |
| `direction` | `direction_rtl` | `toggle` |
| `item` | `item_list` | `badge` |
| `scroll-area` | `scroll_area_tags` | `separator` |
| `badge` | `badge_composition` | `button` |
| `stat` | `stat_actions` | `badge, button` |
| `timeline` | `timeline_cards` | `badge` |
| `steps` | `steps_checkout` | `button` |
| `steps` | `steps_descriptions` | `badge` |
| `steps` | `steps_clickable` | `button` |
| `indicator` | `indicator_counts` | `avatar, badge, button, status` |
| `stack` | `stack_cards` | `card` |
| `hover-3d` | `hover_3d_card` | `card` |
| `hover-3d` | `hover_3d_intensity` | `card` |
| `aura` | `aura_spotlight` | `card` |
| `aura` | `aura_tones` | `card` |
| `radial-progress` | `radial_progress_usage` | `button` |
| `rating` | `rating_review` | `label` |
| `number-input` | `number_input_cart` | `label` |
| `tags-input` | `tags_input_topics` | `label` |
| `file-input` | `file_input_upload` | `label` |
| `file-input` | `file_input_dropzone` | `badge, button, label` |
| `chart` | `chart_bar` | `button` |
| `data-table` | `data_table_users` | `checkbox, input` |
| `data-table` | `data_table_states` | `button` |
| `empty` | `empty_projects` | `button` |
| `empty` | `empty_search` | `badge, button` |
| `empty` | `empty_permission` | `button` |
| `progress` | `progress_upload` | `button, label` |
| `progress` | `progress_steps` | `badge` |
| `table` | `table_status` | `avatar, badge, button` |
| `alert` | `alert_actions` | `button` |
| `sonner` | `sonner_variants` | `button` |
| `sonner` | `sonner_async` | `button` |
| `toast` | `toast_undo` | `button` |
| `toast` | `toast_variants` | `button` |
| `message` | `message_thread` | `bubble` |
| `message-scroller` | `message_scroller_chat` | `button` |
| `join` | `join_items` | `button, input` |
| `join` | `join_vertical` | `button, input` |
| `navbar` | `navbar_slots` | `button` |
| `navbar` | `navbar_search` | `avatar, badge, input` |
| `navbar` | `navbar_surface` | `button` |
| `hero` | `hero_showcase` | `button` |
| `hero` | `hero_split` | `badge, button` |
| `hero` | `hero_auth` | `button, card, input, label` |
| `footer` | `footer_newsletter` | `button, input, label` |
| `validator` | `validator_states` | `input` |
