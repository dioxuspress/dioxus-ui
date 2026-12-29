## API 概览

- `Footer`
- `FooterLayout`（`Columns`、`Centered`）
- `FooterNav`
- `FooterTitle`
- `footer_class`
- `footer_nav_class`
- `footer_title_class`

```rust
rsx! {
  Footer {
    FooterNav {
      FooterTitle { "产品" }
      a { href: "/blocks", "区块" }
      a { href: "/docs/theming", "主题预设" }
    }
    FooterNav {
      FooterTitle { "资源" }
      a { href: "/docs/getting-started", "安装" }
    }
  }
}
```

## 窄容器布局

当前源码中的 `Columns` 根据页脚宽度自动排列各列，每列至少 11 rem。
容器更窄时，单列占满可用宽度。固定双列可用 `grid-cols-2`，
居中纵向排列可用 `FooterLayout::Centered`。

使用 0.11.0 时，给多列布局加上 `grid-cols-[repeat(auto-fit,minmax(min(100%,11rem),1fr))] md:grid-flow-row`。
页面示例还为两种布局都加上了 `px-[min(6%,2rem)] wrap-anywhere`。
已复制源码的项目可更新 `footer.rs` 并重新构建 Tailwind。

## 无障碍说明

`Footer` 渲染语义化 `<footer>` 元素，`FooterNav` 与 `FooterTitle` 采用非地标容器以避免多列页脚破坏页面标题层级或引发 `<nav>` 地标重复告警。
