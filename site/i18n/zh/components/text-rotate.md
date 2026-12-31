## API 概览

- `TextRotate`
- `text_rotate_class`

```rust
rsx! {
  h2 { class: "text-2xl font-bold",
    "Build "
    TextRotate {
      class: "text-primary",
      items: vec!["faster".to_string(), "safer".to_string(), "accessible".to_string()],
    }
    " apps"
  }
}
```

## 无障碍说明

0.12 版的长词条可以换行。所有词条共用最高一项的高度，放大文字时请给标题留出增高的空间。

非当前词条标记为 `aria-hidden="true"`。在示例中选择平台，通过 `index: Some(...)` 固定显示对应词条。选择“自动”可解除固定。示例关闭了悬停暂停，避免在 0.11.0 上悬停已固定的词条后无法恢复轮播。开启减少动态效果后，仍可手动选择平台。

0.12 版可将 `interval_ms` 设为 `0`，暂停并保留当前位置。已发布的 0.11.0 会把零间隔当作 2500 毫秒，也不支持下述动效偏好和页面可见性检查。

默认悬停时暂停。页面隐藏、系统要求减少动态效果或祖先设有 `data-dxui-motion="off"` 时也会暂停。恢复后等待完整的一个间隔再切换。后两种偏好同时关闭受控切换的过渡效果。更新已有的源码副本时，请一并更新 `element-id` 辅助模块并重新构建 Tailwind CSS。
