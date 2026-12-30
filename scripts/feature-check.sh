#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}"

independent=(
  accordion
  alert
  aspect-ratio
  attachment
  aura
  avatar
  badge
  breadcrumb
  bubble
  button
  button-group
  card
  checkbox
  code-tabs
  collapsible
  color-picker
  countdown
  diff
  direction
  dock
  empty
  fab
  field
  file-input
  filter
  footer
  hero
  hover-3d
  hover-gallery
  indicator
  input
  input-group
  item
  join
  kbd
  label
  link
  loading
  marker
  mask
  megamenu
  menu
  message
  mockup
  native-select
  navbar
  number-input
  pagination
  progress
  radial-progress
  rating
  separator
  skeleton
  spinner
  stack
  stat
  status
  steps
  swap
  switch
  table
  tabs
  tags-input
  text-rotate
  textarea
  theme-controller
  timeline
  toggle
  tree
  typography
  validator
)

with_primitives=(
  alert-dialog
  calendar
  carousel
  chart
  combobox
  command
  context-menu
  data-table
  date-picker
  date-time-picker
  dialog
  drawer
  dropdown
  hover-card
  input-otp
  menubar
  message-scroller
  navigation-menu
  popover
  radio-group
  resizable
  scroll-area
  select
  sheet
  sidebar
  slider
  sonner
  toast
  toggle-group
  toolbar
  tooltip
)

# One combined graph catches an unwanted dependency in any independent feature.
graph="$(cargo tree -p dioxus-shadcn --no-default-features --features "${independent[*]}" \
  --edges normal --prefix none --color never)"
if grep -q '^dioxus-shadcn-primitives ' <<< "${graph}"; then
  echo "independent components unexpectedly pull in dioxus-shadcn-primitives" >&2
  exit 1
fi

for feature in "${independent[@]}" "${with_primitives[@]}"; do
  echo "checking dioxus-shadcn feature: ${feature}"
  cargo check -q -p dioxus-shadcn --no-default-features --features "${feature}"
done

echo "checking components without primitives"
cargo check -q -p dioxus-shadcn --no-default-features --features "${independent[*]}"

echo "checking components with primitives"
cargo check -q -p dioxus-shadcn --no-default-features --features "${with_primitives[*]}"

echo "checking all dioxus-shadcn features"
cargo check -q -p dioxus-shadcn --all-features

# The Mobile demo depends on the preview states alone, so the workspace
# build's feature unification would hide a feature they use but do not enable.
echo "checking preview states with their own features"
cargo check -q -p dioxus-ui-preview-states

echo "feature checks passed"
