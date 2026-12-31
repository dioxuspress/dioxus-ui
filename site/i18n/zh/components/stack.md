## API 概览

- `Stack`
- `StackAlign`（`Bottom`、`Top`、`Start`、`End`）
- `stack_class`

```rust
rsx! {
  div { class: "p-4",
    Stack { align: StackAlign::Bottom, class: "w-full max-w-64",
      div { class: "rounded-xl border border-border bg-card p-4 text-card-foreground",
        "山间明信片"
      }
      div { "aria-hidden": "true", class: "rounded-xl bg-primary" }
      div { "aria-hidden": "true", class: "rounded-xl bg-foreground" }
    }
  }
}
```

## 选择露出的边缘

只需安装 `stack`。每个直接子元素占一层。默认的 `Bottom` 让后两层从下方露出，
`Top` 从上方露出。试着在预览里切换阅读方向。`Start` 始终指向行首，`End` 指向行尾。
当前源码读取 Stack 自身或最近祖先的 `dir="ltr"` 或 `dir="rtl"`。

默认间距下，第二、三层分别露出 0.5rem 和 1rem。变换不会撑开布局，
可像上面一样在外层加 `p-4`，给边缘留出空间。系统要求减少动效或容器设置
`data-dxui-motion="off"` 时，切换方向会立即完成。

## 无障碍说明

所有子元素都按源码顺序留在 DOM 中，第四层起完全透明。仅将装饰性后层
标记为 `aria-hidden="true"`，并让按钮和链接留在正面。若每张卡片都需要
阅读或操作，请使用列表或 Carousel。

已发布的 0.11.0 版使用固定的左右偏移和居中缩放，且默认启用过渡。
可复制的示例为该版本补充了方向、缩放原点和减少动效的处理。
