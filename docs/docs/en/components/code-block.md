---
title: Code Block
order: 17
---

A syntax-highlighted source code block aligned verbatim with VS Code **Eva Light Bold** (`#EBEEF5`) and **Eva Dark Bold** (`#282C34`), complete with strongly typed `EuvCodeLanguage` selection, filename header, line numbers, highlighted lines, interactive `Preview` / `Code` toggling for Markdown & HTML blocks, and a one-click Copy callback.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let on_copy_code = move |copied: &str| {
    let _: bool = status.set(format!("Copied {} bytes", copied.len()));
};
view! {
    EuvCodeBlock {
        code: source
        tokens: tokens
        language: EuvCodeLanguage::Rust
        filename: "src/main.rs"
        line_numbers: true
        on_copy: on_copy_code
    }
}
```

For `EuvCodeLanguage::Markdown` and `EuvCodeLanguage::Html`, `EuvCodeBlock` displays a header **Preview / Code** toggle (`allow_preview: true` by default; pass `default_preview: true` to open in rendered preview mode).

## Eva Bold Theme Palette

| Token Role | Eva Light Bold | Eva Dark Bold |
| :--------- | :------------: | :-----------: |
| Background |   `#EBEEF5`    |   `#282C34`   |
| Keyword    |   `#7C4DFF`    |   `#A78CFA`   |
| Function   |   `#437AED`    |   `#6495EE`   |
| Type       |   `#00BEC4`    |   `#56B7C3`   |
| String     |   `#53A053`    |   `#98C379`   |
| Number     |   `#FF6D12`    |   `#FF9070`   |
| Comment    |   `#A9A9AA`    |   `#676E95`   |

> [!TIP]
> See the full [Markdown Syntax & Eva Theme Showcase](../guide/markdown-syntax.md) for live examples across Rust, TypeScript, JSON, Diff, Shell, YAML, GitHub Alerts, tables, and disclosures.

## Composition

```text
EuvCodeBlock
├── Header Chrome (filename + language pill + Markdown/HTML Preview toggle + Copy button)
├── Line-Number Gutter (Eva muted gutter)
└── Syntax-Highlighted Lines (CodeThemePalette::resolve(mode)) or Native Preview
```

## Parts

| Part           | Type               | Purpose                                                                   |
| :------------- | :----------------- | :------------------------------------------------------------------------ |
| Code Block     | `EuvCodeBlock`     | Multi-language Eva Light/Dark Bold code viewer with Markdown/HTML preview |
| Code Language  | `EuvCodeLanguage`  | Strongly typed language enum (`Rust`, `Markdown`, `Html`, `Auto`, ...)    |
| Theme Palette  | `CodeThemePalette` | Exact VS Code Eva Light/Dark Bold token palette                           |
| Markdown Suite | `EuvMarkdown`      | Complete native GFM renderer embedding `EuvCodeBlock`                     |
