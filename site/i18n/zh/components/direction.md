## API 概览

- `Direction`
- `TextDirection`
- `direction_class`

## 在局部切换方向

```rust
rsx! {
  Direction { dir: TextDirection::Rtl,
    section { class: "grid gap-2",
      p { lang: "ar", "رقم الحجز" }
      Direction { dir: TextDirection::Ltr,
        code { "DX-2407" }
      }
    }
  }
}
```

上例只需安装 `direction`。阿拉伯语的“预订编号”从右侧开始，
内层的编号 `DX-2407` 从左侧开始。`lang` 标明文字的语言，
`dir` 决定阅读方向。两者都不会改变页面其余部分的语言或方向。

省略 `dir` 时，`Direction` 会明确设置 `TextDirection::Ltr`。
要沿用父级方向，直接渲染子元素即可。默认的 `display: contents`
让子元素直接参与外层布局。需要在包装元素上加边框或内边距时，
可用 `class: "block"` 让它生成布局框。

## 无障碍说明

`Direction` 会输出值相同的 `dir` 和 `data-direction` 属性。交互示例额外使用
`tabs`。将焦点移到第 1 个选项卡，从右到左时按左键进入第 2 项，
从左到右时按右键进入第 2 项。切换方向时保留当前选项，无需反转数据。

`Tabs`、`RadioGroup`、`ToggleGroup`、`Menubar` 和 `NavigationMenu`
在处理水平导航键时读取当前计算方向。`Home` 和 `End` 仍按源码顺序定位
首尾，垂直方向键的行为保持不变（参见 [RFC 0025](../../../../docs/rfcs/0025-right-to-left-arrow-mirroring.md)）。
