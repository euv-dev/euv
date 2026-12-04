---
name: euv-design-restoration
description: 'Use when restoring images, screenshots, design mockups, videos, recordings, or descriptions into 1:1 native Rust euv and euv-ui code with pixel and motion QA. Excludes headless AI automation and legacy WASM-DOM CSS.'
license: MIT
---

# Euv UI 1:1 Multimodal Design Restoration

## Index

§1 Mandatory Rules · §2 Project Architecture & Standards · §3 Verification & Delivery

## 1. Mandatory Rules

1. **Skill Interlocks & Global Mirror**: Synchronized with `~/.agents/skills/euv-design-restoration`. Apply `~/.agents/skills/rust-standards` before editing any `.rs` or `Cargo.toml` file, [Euv Core](../euv/SKILL.md) for workspace and macro boundaries, and [Euv-ui Design System](../euv-ui-design-system/SKILL.md) alongside `~/.agents/skills/euv-ui-standards` for native Rust `euv-ui` tokens, chrome, motion, and rich components. Never mix legacy WASM-DOM CSS macros (`html!`, `class!`, `VirtualNode`) into native Rust `euv` (`view!`, keyless `style!`, `euv-ui`).
2. **All Four Input Modalities & Multimodal Parity**: Directly translate **Images / Screenshots**, **Design Mockups** (Figma, Sketch, MasterGo, Pixso, XD, annotated specs, wireframes), **Videos / Recordings / Interactive Prototypes**, **Natural-Language Descriptions / PRDs**, and any combination thereof into complete, compilable, interactive native Rust `euv` + `euv-ui` code.
3. **Strict 1:1 Detail Restoration (Zero Placeholders)**: Reproduce layout hierarchy, proportions, spacing rhythm, typography scale/weight/line-height/tracking, exact colors/surfaces/gradients/hairlines/radii/shadows, vector icons/media assets, full interactive state matrices (default, hover, pressed, focus, disabled, loading, empty, error), responsive desktop/mobile breakpoints, SafeArea/fullscreen behavior, and Light/Dark polarity with zero omitted micro-details or stubbed controls.
4. **Native `euv` Authoring & Visual Invariants**: Pre-bind every keyless `style!` outside `view!` (zero inline styles, zero `key: value` rules, zero semicolons), keep multi-statement closures outside macros, derive `Props` with `style: Option<Style>` on custom components, mutate reactive state exclusively via `.set(...)` / `.set_if_changed(...)`, prevent hover border reflow, enforce universal scroll chaining, reveal top/bottom navigation chrome on route transitions, keep mobile viewports scrollbar-free, and freeze continuous work to 0% CPU/GPU in background.
5. **Mandatory Side-by-Side & Quantitative 1:1 QA Closure**: Never declare restoration complete from source review alone. Render the target at the exact reference viewport and DPR plus responsive Light/Dark breakpoints, inspect captures side-by-side against the source, run automated layout/contrast/scroll anomaly auditing and pixel or keyframe diffs, and iterate until every visual, interactive, and motion detail matches 1:1.

## 2. Project Architecture & Standards

### Multimodal Input-to-Code Matrix

| Modality                 | Primary Source Artifacts                                | Required Extraction & Fidelity Contract                                                                                                                       | Detailed Guide                                                                                               |
| :----------------------- | :------------------------------------------------------ | :------------------------------------------------------------------------------------------------------------------------------------------------------------ | :----------------------------------------------------------------------------------------------------------- |
| **Images / Screenshots** | Static UI captures, app screens, reference photos       | Direct visual inspection, exact geometry/spacing/type/color/border/shadow measurement, vector icon & asset reconstruction, responsive + Light/Dark synthesis  | [Modality Pipelines](references/modality-pipelines.md#1-images-and-screenshots)                              |
| **Design Mockups**       | Figma, Sketch, MasterGo, Pixso, XD, specs, wireframes   | Auto-Layout to flex/grid 1:1 mapping, token & component variant matrix extraction, multi-artboard responsive & navigation flow assembly                       | [Modality Pipelines](references/modality-pipelines.md#2-design-mockups-figma-sketch-mastergo-pixso-xd)       |
| **Videos / Recordings**  | Screen captures, motion specs, interactive prototypes   | Multi-timestamp keyframe sampling, easing/duration/stagger fitting, 1:1 gesture-scrub coupling, scroll-linked & canvas/3D animation parity, background freeze | [Modality Pipelines](references/modality-pipelines.md#3-videos-screen-recordings-and-interactive-prototypes) |
| **Descriptions / PRDs**  | Feature prompts, UX specs, user stories                 | Pre-code visual architecture spec, zero-placeholder domain data, full state & error coverage, cohesive design-system polish across mobile and desktop         | [Modality Pipelines](references/modality-pipelines.md#4-natural-language-descriptions-and-prds)              |
| **Multimodal Combined**  | Mockup + video + prose delta or screenshot + brand spec | Explicit conflict precedence: user overrides > video (motion/gestures) > mockup/screenshot (static visuals) > prose (domain logic & edge states)              | [Modality Pipelines](references/modality-pipelines.md#5-multimodal-synthesis-and-conflict-resolution)        |

### Core Restoration Architecture

- **Theme Tokens vs. Bespoke Brand Overrides**: Map standard app surfaces to semantic `euv-ui` palette, geometry, surface, and interaction roles so Light/Dark polarity and multi-scheme switching stay coherent with WCAG contrast. When an external brand screenshot or mockup mandates exact non-standard hues, radii, or elevations, encapsulate them in a dedicated theme token override (with a contrast-safe Light/Dark counterpart) rather than scattering hardcoded color literals inside business views.
- **Native Component & Custom Canvas Composition**: Prefer authoritative `euv-ui` shell, navigation, form, overlay, rich-content, data-visualization, and 3D viewport components over hand-rolled widgets; drop down to native `view!` primitives, reusable `#[component]` structs, or retained vector `Canvas` / `World3D` passes whenever a reference exhibits bespoke geometry, illustrations, gradients, or custom shaders. See [Euv Component Mapping](references/euv-component-mapping.md).
- **Motion, SafeArea & Lifecycle Discipline**: Use strictly monotonic, zero-overshoot transitions on edge-anchored drawers, sheets, and chrome, couple interactive swipes 1:1 to pointer displacement, bind chrome and fullscreen overlays reactively to device safe-area insets, and suspend animations cleanly on background lifecycle transitions.
- **1:1 Pixel & Motion QA Protocol**: Execute deterministic headless and real-platform captures, automated layout/contrast/Z-order/scroll anomaly checks, bounding-box and pixel/keyframe diffs, and the micro-detail inspection loop until zero visual or behavioral discrepancies remain. See [Pixel 1:1 QA Protocol](references/pixel-1to1-qa-protocol.md).

### Topical References & Companion Skills

- [Modality Pipelines](references/modality-pipelines.md) — Step-by-step extraction and conversion workflows for images, design mockups, videos/recordings, natural-language descriptions, and multimodal inputs.
- [Euv Component Mapping](references/euv-component-mapping.md) — Native `euv` macro syntax, `StyleApply` properties, `euv-ui` component catalog mapping, theme overrides, and custom `Canvas`/3D recipes.
- [Pixel 1:1 QA Protocol](references/pixel-1to1-qa-protocol.md) — Viewport/DPR capture matrix, automated anomaly auditing, side-by-side & quantitative diffing, micro-detail checklist, and iterative exit criteria.
- Companion skills: [Euv Core](../euv/SKILL.md) · [UI Design System](../euv-ui-design-system/SKILL.md) · [AI Automation](../euv-ai-automation/SKILL.md) · [E2E Replay](../euv-e2e-replay/SKILL.md) · [AGENTS Governance](../../../AGENTS.md)

## 3. Verification & Delivery

```sh
cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt --check
crate fmt && cargo fmt --all -- --check
cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
cargo clippy --all-features --workspace --all-targets -- -D warnings
cargo test --all-features --workspace
cargo run -p euv-example -- --headless --software
```

- Verify same-frame captures (`synced == true`), zero layout/contrast/scroll anomalies across `360px`, `390px`, `768px`, and `1280px` in Light and Dark modes, and side-by-side 1:1 visual parity against every input image, mockup, or video keyframe.
- Pass all Rust, pure-English, and delivery gates in `~/.agents/skills/rust-standards`, `~/.agents/skills/git-standards`, and `~/.agents/skills/gh-pr-creation-workflow`.
