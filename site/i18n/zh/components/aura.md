## API 概览

- `Aura`
- `AuraTone`（`Primary`、`Secondary`、`Accent`、`Destructive`）
- `AuraSize`（`Sm`、`Md`、`Lg`）
- `aura_class`

```rust
rsx! {
  div { class: "p-4",
    Aura { tone: AuraTone::Primary, size: AuraSize::Md,
      p { class: "rounded-lg bg-card p-3 text-card-foreground", "日出 06:24" }
    }
  }
}
```

默认组合是 `Primary` 和 `Md`。日出卡片把当前 Aura 的 `--primary`
设为主题中的 `--warning` 色。日落卡片用 `Accent` 和 `Lg` 展示更宽的光晕。
开放的码头用 `Secondary` 和 `Sm`，关闭的码头用 `Destructive` 和 `Md`。
两组完整示例都还用到了 `card`。

使用 0.11.0 时，建议在小、中、大号光晕周围分别预留 `p-2`、`p-4`、`p-8`。
示例在窄容器中将背景层的偏移归零。0.12 版让光晕自然扩散到容器外，
不会撑大滚动区域。使用源码复制方式时，请更新组件源码并重新构建 Tailwind。

多张卡片相邻时，在网格上加 `isolate [&>*]:isolation-auto`，
让光晕都位于卡片后面，避免后一张卡片的光晕盖住前一张卡片。

## 无障碍说明

光晕是静态装饰，带有 `aria-hidden`，不会拦截指针事件。请在文字下方使用不透明的底色，
并用文字说明状态。避免让外层容器裁掉键盘焦点轮廓。
