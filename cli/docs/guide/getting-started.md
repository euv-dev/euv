---
title: Getting Started
---

# Getting started

With Rust and Cargo installed, create a site in a new directory:

```sh
cargo install euv-cli
euv new my-docs --template docs
cd my-docs
euv docs build docs --static-html --out dist/docs
```

## Add a page

Create `docs/guide/hello.md`:

```markdown
# Hello

My first page.
```

Run `euv docs build docs --static-html --out dist/docs` again. Look for `dist/docs/guide/hello.html` and `dist/docs/search-index.json`. For a live preview, run `euv docs dev docs --static-html`.

## WebAssembly build

Use the locale configuration from the generated template:

```sh
rustup target add wasm32-unknown-unknown
euv docs build docs --wasm --release
```
