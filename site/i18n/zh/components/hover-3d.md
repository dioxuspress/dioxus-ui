## API 概览

- `Hover3D`
- `Hover3dIntensity`（`Subtle`、`Default`、`Strong`）
- `hover_3d_class`
- `hover_3d_surface_class`
- `hover_3d_transform`

```rust
rsx! {
  div { class: "p-4",
    Hover3D { class: "w-72 max-w-full wrap-anywhere",
      p { class: "bg-card p-4 text-card-foreground", "将指针从中心移向角落。" }
    }
  }
}
```

指针移回九宫格中央或移出卡片时，卡片恢复水平。`Subtle`、`Default` 和 `Strong`
在每个轴上的最大倾角分别为 5°、10° 和 15°。设置 `shine: false` 可关闭高光。
外框周围要给倾斜时的四角留出空间。0.11.0 需保留 `max-w-full wrap-anywhere`，
0.12 版已默认限制宽度并允许长词换行。

## 无障碍说明

0.11.0 的鼠标感应层会覆盖内容，建议卡片内只展示静态内容，把控件放在外框之外。
0.12 版中，卡片内的按钮和链接可直接响应点击与键盘操作，触摸操作不会触发倾斜。
0.12 版也会在系统要求减少动态效果或祖先元素设置 `data-dxui-motion="off"` 时关闭倾斜和高光。
