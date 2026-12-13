---
home: true
heroText: Euv-docs
tagline: A VuePress-style documentation site powered by euv + euv-ui, compiled to WebAssembly.
actions:
  - text: Get Started →
    link: /guide/getting-started.html
    type: primary
  - text: Introduction
    link: /guide/
    type: secondary
features:
  - icon: 📝
    title: Markdown-driven
    details: Write plain .md files under docs/ — pages, sidebars, and anchor TOCs are generated automatically at build time.
  - icon: 🧭
    title: VuePress layout
    details: Home hero, navbar, multi-level collapsible sidebar, right anchor TOC, prev/next links, and footer — the layout you already know.
  - icon: 🦀
    title: Rust + WASM
    details: The whole site is a single euv WASM app — reactive, themeable (light/dark), and fast.
footer: MIT Licensed | Built with euv + euv-ui
---

## Build a documentation site

Create a project with the `docs` template. This first build produces static HTML without requiring a WebAssembly target.

```sh
cargo install euv-cli
euv new my-docs --template docs
cd my-docs
euv docs build docs --static-html --out dist/docs
```

Open `dist/docs/index.html`. See [Getting started](./guide/getting-started.md) and [locales](./guide/advanced/i18n.md) for the next steps.
