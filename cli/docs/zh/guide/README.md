---
title: 介绍
order: -1
---

# 介绍

`euv docs` 从 Markdown 生成静态 HTML 或多语言 WebAssembly 站点。内容写在 `docs/` 下，站点与语言配置写在项目根目录 `README.md` 的 YAML 前置区。

## 目录与路由

`README.md` 是所在目录的入口。下表列出索引路由，不是输出文件名。

| 源文件                          | 搜索索引中的路由         |
| ------------------------------- | ------------------------ |
| `docs/README.md`                | `/`                      |
| `docs/guide/README.md`          | `/guide`                 |
| `docs/guide/getting-started.md` | `/guide/getting-started` |
| `docs/zh/README.md`             | `/zh`                    |

从[快速上手](./getting-started.md)开始，或查看[进阶指南](./advanced/README.md)。
