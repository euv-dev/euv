---
title: Introduction
order: -1
---

# Introduction

`euv docs` builds static HTML or a multi-locale WebAssembly site from Markdown. Put content under `docs/` and site settings in the YAML frontmatter of the project root `README.md`.

## Files and routes

A directory's `README.md` is its landing page. The table shows the route in the search index, not the generated filename.

| Source                          | Search index route       |
| ------------------------------- | ------------------------ |
| `docs/README.md`                | `/`                      |
| `docs/guide/README.md`          | `/guide`                 |
| `docs/guide/getting-started.md` | `/guide/getting-started` |
| `docs/zh/README.md`             | `/zh`                    |

Start with [Getting started](./getting-started.md) or open the [advanced guide](./advanced/README.md).
