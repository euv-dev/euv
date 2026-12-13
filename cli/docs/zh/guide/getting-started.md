---
title: 快速上手
---

# 快速上手

在安装了 Rust 和 Cargo 的环境下新建站点：

```sh
cargo install euv-cli
euv new my-docs --template docs
cd my-docs
euv docs build docs --static-html --out dist/docs
```

## 新增页面

在 `docs/guide/hello.md` 中写入以下内容：

```markdown
# 你好

这是我的第一页。
```

再次执行 `euv docs build docs --static-html --out dist/docs`。页面输出到 `dist/docs/guide/hello.html`，搜索索引位于 `dist/docs/search-index.json`。本地预览可运行 `euv docs dev docs --static-html`。

## WebAssembly 构建

使用模板提供的语言配置：

```sh
rustup target add wasm32-unknown-unknown
euv docs build docs --wasm --release
```
