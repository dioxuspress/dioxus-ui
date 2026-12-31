## API 概览

- `Filter`
- `FilterOption`
- `filter_class`
- `filter_item_class`
- `filter_reset_class`

```rust
let mut selected = use_signal(|| "rust".to_string());

rsx! {
  Filter {
    label: Some("按主题筛选".to_string()),
    reset_aria_label: "清空筛选",
    options: vec![
      FilterOption::new("rust", "Rust"),
      FilterOption::new("wasm", "WASM"),
      FilterOption::new("ssr", "SSR"),
    ],
    value: Some(selected()),
    on_change: move |next| selected.set(next),
  }
}
```

## 无障碍说明

用 `label` 为筛选组命名，用 `reset_aria_label` 为清空按钮命名。每个选项的值应唯一。
清空时，`on_change` 会收到空字符串。用 `default_value` 设置初始选项，或传入 `value` 控制选中状态。

在 0.12 版中，按 Tab 会进入已选项，未选择时进入第一项。清空按钮可单独用 Tab 聚焦。
方向键循环切换并选中选项，RTL 布局下左右键方向互换。Home 和 End 分别选中首项和末项。
用键盘清空后，焦点回到第一项。如果应用已将焦点移到其他控件，筛选组会保留这一操作。

在 0.11.0 中，按 Tab 逐个访问选项，按空格选中。清空后焦点可能落到页面主体。
更新源码副本时，请同步更新 `filter.rs` 和 `roving_group.rs`，按 `dxui add filter`
的提示添加脚本依赖，并重新构建 Tailwind。
