## API 概览

- `Hero`
- `HeroOverlay`
- `HeroContent`
- `hero_class`
- `hero_overlay_class`
- `hero_content_class`

```rust
rsx! {
  Hero { class: "@container grid-cols-1 wrap-anywhere",
    HeroOverlay {}
    HeroContent { class: "w-full min-w-0 p-[min(5%,2rem)]",
      div {
        h1 { class: "text-3xl font-bold", "用 Rust 构建全栈应用" }
        p { class: "mt-2 text-muted-foreground", "用 Dioxus 0.7 组件快速搭建界面。" }
      }
    }
  }
}
```

在窄栏中，`grid-cols-1` 让遮罩和内容所在的网格列可以随容器收窄。
需要分栏时，给 `HeroContent` 追加 `grid grid-cols-1 @[36em]:grid-cols-2`。
只有 Hero 自身宽度达到 36 em 才会分为两列，在桌面页面的窄栏中也能保持单列。

## 无障碍说明

`Hero` 使用 `<section>` 语义容器，并将装饰性的 `HeroOverlay` 标记为 `aria-hidden="true"`，避免干扰屏幕阅读器。

页面跳转使用链接，表单提交使用提交按钮。登录示例只在本地检查邮箱格式和必填项，
不会验证用户身份，也不会发送账号或密码。
