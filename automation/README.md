<div align="center">

# Euv-automation

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="Euv-automation logo" height="160">

**Dev-Only Async AI Schema v2 Bridge, `euv.ui-e2e.v1` & Programmatic UI Automation**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-automation)](https://crates.io/crates/euv-automation)
[![Crates.io Downloads](https://flat.badgen.net/crates/d/euv-automation)](https://crates.io/crates/euv-automation)
[![Docs.rs](https://img.shields.io/docsrs/euv-automation?style=flat-square)](https://docs.rs/euv-automation)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-automation/latest/) · [Agent Engineering Rules](../AGENTS.md)

</div>

---

## Overview

`euv-automation` provides deterministic headless UI querying, pointer/keyboard/scroll interaction automation (`UiAutomator`), the `euv.ui-e2e.v1` / `euv.ui-e2e.result.v1` recorder & replayer, and the dev-only async **AI Schema v2** JSON protocol (`AiSchemaProtocol` / `DevAutomationBridge`) for inspecting live `euv` scene trees, accessibility roles, hit-test bounds, password redaction, same-frame captures, and reactive telemetry. All dev automation endpoints are strictly gated behind `cfg(debug_assertions)` and compile down to **0 bytes** in release builds.

## Responsibilities & Module Layout

- `driver` & `selector` — High-level `UiAutomator` driver and `UiSelector` with zero-snapshot direct `SceneTree` queries, synthetic clicks, hovers, text input, resizes, and scripted flows
- `schema` — `AiSchemaRequest` / `AiSchemaResponse` v1/v2 handlers (`SnapshotV2`, `QueryNodesProjected`, `QuerySubtree`, `QueryDelta`, `CheckActionable`, `capture_same_frame`) with RGBA pixel redaction (`AiRedactedRegion` / `mask_rgba_regions`) and `AiAppHooks`
- `dev_gate` — Resident background-thread loopback HTTP dev bridge (`DevAutomationBridge`, `start_read_only`, scoped `DevBridgeSession`, coalescing `GET /ai/observation`, `429 BACKPRESSURE`, `poll_budgeted`) stripped to 0 bytes in release builds
- `e2e` & `fixture` — `UiE2eFlowV1` (JSON + YAML), `UiE2eRecorder`, `UiE2eReplayer` (monotonic/virtual clock + pre-action occlusion guard), `UiE2eResultV1`, `UiE2eHtmlReport`, `UiE2eMigrationProposal`, multi-platform `UiE2ePlatformAdapter` matrix, and `OrderWorkspaceFixture`

## Installation & Usage

```sh
cargo add euv-automation
```

## Verification

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-automation --all-features --all-targets -- -D warnings
cargo test -p euv-automation --all-features
```

## Documentation & Governance

- Update this `README.md` alongside any public API, macro, component, CLI, or module-boundary change per [`../AGENTS.md`](../AGENTS.md#4-unified-documentation--skill-maintenance-policy).
- Project standards and workflows live in [`../.agents/skills/euv/SKILL.md`](../.agents/skills/euv/SKILL.md).

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
