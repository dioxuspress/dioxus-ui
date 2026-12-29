## API 概览

- `TypographyProse`
- `TypographyH1`
- `TypographyH2`
- `TypographyH3`
- `TypographyP`
- `TypographyLead`
- `TypographyMuted`
- `TypographyBlockquote`
- `TypographyInlineCode`

## 长单词和行内代码

当前源码中的 `TypographyProse` 允许过长的单词断行。`TypographyInlineCode` 将短表达式放在一起，长标识符在代码框内换行。如需让代码框本身跨行，可用 `class: "inline"`。

使用 0.11.0 时，可给正文添加 `wrap-anywhere`，给代码添加 `inline-block max-w-full wrap-anywhere`。源码复制项目可更新 `typography.rs` 并重新编译 Tailwind。

## 无障碍说明

Typography 各组成部分在适用处使用原生语义化文本元素。标题层级顺序、文档大纲结构、富文本解析以及动态生成内容的语义由应用自行负责。
