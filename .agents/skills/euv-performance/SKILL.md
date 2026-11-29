---
name: euv-performance
description: 'Use when profiling, auditing memory leaks, collecting cross-platform observability metrics, or validating EUV performance JSON reports (report-v1.schema.json) across native, web, wearable, HarmonyOS, MiniApp, and terminal targets.'
license: MIT
metadata:
  hermes:
    related_skills: [euv, euv-ai-automation, euv-e2e-replay, rust-standards]
---

# Euv Cross-Platform Performance, Leak Forensics, and Observability

## Authoritative Artifacts

- **Single JSON Schema v1**: [schemas/report-v1.schema.json](schemas/report-v1.schema.json) (`schema_version: "1.0"`). Adapters MUST emit instances validated by this single schema and MUST NOT maintain forked schema definitions.
- **Observable Metrics Catalog**: [metrics/catalog-v1.json](metrics/catalog-v1.json) defines canonical IDs, units, tiers (`required`, `optional`, `extension`), domains, and deduplication rules across all six metric families.
- **Structural + Semantic Gate**: [scripts/validate_report.py](scripts/validate_report.py) rejects invalid structure, wrong units, missing required metrics, fake zeros for unmeasured scopes, broken evidence references, and fraudulent `pass` verdicts before atomic report publication.
- **Contract Fixtures**: [fixtures/valid_pass_macos.json](fixtures/valid_pass_macos.json) and [fixtures/valid_inconclusive_android.json](fixtures/valid_inconclusive_android.json) alongside negative rejection fixtures under `fixtures/`.

## Mandatory 4-State Verdict Semantics

| Status         | Mandatory Condition                                                                                                            |
| :------------- | :----------------------------------------------------------------------------------------------------------------------------- |
| `pass`         | Every required scope is `measured` (or explicitly `not_applicable` with reason), all required metrics satisfy budgets, 0 leaks |
| `fail`         | Confirmed lifecycle/budget violation (`unexpected_leak`, `budget_violation`) backed by owner attribution and evidence refs     |
| `inconclusive` | Required scope or metric is `missing`, noise is unseparated, or post-drain cleanup could not be confirmed                      |
| `unsupported`  | Target platform, backend, or diagnostic tool does not support the workload (with explicit reason and fallback note)            |

- **Never fake zeros**: Unmeasured, unsupported, permission-denied, or not-applicable metrics MUST serialize numeric slots as `null` with an explicit coverage `reason` (enforced via `ObservableMetric::Unobservable` and `fixtures/invalid_fake_zero_unobservable.json`).
- **Truthful Adaptive Present Provenance**: Separate display mode Hz (`144 Hz = 6.94 ms` reference), frame callbacks, actual presented new frames, submit/present failures, `cpu_mirror_active`, `upload_strategy` (`direct_gpu`, `multi_rect`, `merged_bbox`, `full_frame`, `none`), `present_timing_source` (`compositor_measured` vs `submission_proxy` vs `unobservable`), and `adaptive_router` handoff/fault counters (`fixtures/valid_adaptive_unobservable.json`). Never claim physical compositor scanout from headless or rAF proxy timing, and never promise zero frame drops under all loads or surface/driver/thermal faults.
- **Expected Retained vs Unexpected Leak**: Deliberate `PageRetention::Freeze` caches and bounded pools are recorded as `expected_retained` with owner and budget. Confirmed `unexpected_leak` findings require a non-empty `owner` and at least one valid `evidence_refs` entry.

## Cross-Platform Collection Matrix

| Target Platform          | Primary Profilers & Complementary Evidence                                                                      |
| :----------------------- | :-------------------------------------------------------------------------------------------------------------- |
| `web`                    | Browser Heap Snapshots (detached DOM/retainers), WASM allocator live bytes vs linear memory, Worker/listener ct |
| `android`                | Perfetto / `heapprofd` native stacks, Android Studio Memory Profiler (Java/JNI), EUV Surface/EGL/fence counts   |
| `ios`, `ipados`, `macos` | Xcode Instruments (Allocations, Leaks, Memory Graph), independent per-device sampling, host GPU fence counts    |
| `windows`                | WPR / WPA heap and process traces, working set vs commit vs GPU/HWND handles                                    |
| `linux`                  | `heaptrack` live allocation stacks plus LeakSanitizer (diagnostic builds kept separate from steady-state perf)  |
| `harmonyos`              | DevEco Profiler / `hiprofiler` native heap + ArkTS/N-API refs + XComponent/Vulkan surface fence ownership       |
| `wearable`               | Watch-class device/emulator profiler (Wear OS Perfetto / watchOS Instruments / LiteOS heap) with strict budgets |
| `miniapp`, `quickapp`    | Host runtime DevTools memory/canvas snapshots, JS bridge object counts, page lifecycle disposal counters        |
| `terminal`               | Host heap profiler over PTY TUI sessions and piped CLI runs, tracking fd/child handles, grid diffs, output bps  |

## Unified Workload Loops & Metric Invariants

1. **Baseline & Controls**: Pin commit SHA, build profile (`release+symbols`), device/OS, backend, fixture, tool versions, and budget version. Warm up until steady state and pair with an idle control run.
2. **Three Mandatory Lifecycle Loops**:
   - **Route Lifecycle**: Mount -> `Freeze` -> `Resume` -> `Destroy` (verify `destroyed_owner.live_objects == 0` after drain grace period).
   - **Dynamic Hotswap**: Start in-flight business action -> hot-swap module -> retire old generation -> verify old module/listener release.
   - **Surface / Window / PTY Rebuild**: Repeatedly rebuild OS window/Surface/PTY (plus media seek/close when applicable).
3. **Layout Invalidation vs Layout Change Discipline**:
   - Report `layout.invalidations`, `layout.passes`, `layout.changed_passes`, and `layout.changed_nodes_total` separately.
   - Dirty flag sets, coalesced marks, and paint-only updates MUST NOT inflate `layout.changed_passes`; invariant `layout.changed_passes <= layout.passes` is enforced by the validator.
4. **Six Observable Metric Families, Counting Allocator, TTFF & Ultra-High-Refresh Budgets (`metrics/catalog-v1.json`)**:
   - `cpu_scheduling`, `memory_resources`, `gpu_display`, `layout_render_cache`, `frame_interaction`, `io_scenario`.
   - Measure steady-state per-frame heap allocations/bytes and 50-cycle native-heap leak probes via `CountingAllocator` (`#[global_allocator]`, `measure_allocations`, `probe_native_heap_lifecycle`), cold-start `t0..t7` stage latency via `StartupTelemetry` / `PresentOutcome` and `--ttff` (`ColdStartTtffReport`), and `p99.9` tail-latency budgets across **240Hz (`4166.7us`, `BUDGET_240HZ_US`)**, **360Hz (`2777.8us`, `BUDGET_360HZ_US`)**, and **480Hz (`2083.3us`, `BUDGET_480HZ_US`)**.
   - Platform-exclusive counters use `platform.<platform>.*` extension IDs without colliding with common IDs; common statistical metrics carry `value` + `statistic` + `samples`, and leak lifecycle metrics carry `baseline`, `after_drain`, and `slope_per_cycle`.

## Executable Workflow & Validation Gates

1. **Run TTFF, Stress-Matrix & Emit Observability Report JSON**:

```sh
cargo run --release -p euv-performance -- --ttff
cargo run --release -p euv-performance -- --stress-matrix
cargo run --release -p euv-performance -- --stress-matrix --observability-json > /tmp/euv-obs-report.json
```

2. **Validate Candidate Report Before Publication**:

```sh
python3 .agents/skills/euv-performance/scripts/validate_report.py /tmp/euv-obs-report.json
```

3. **Run Self-Test Against All Positive & Negative Contract Fixtures**:

```sh
python3 .agents/skills/euv-performance/scripts/validate_report.py --self-test
```

4. **Run Rust Benchmark & Observability Integration Tests**:

```sh
cargo test -p euv-performance --all-features
```

## Related Skills & Docs

- [Euv Core](../euv/SKILL.md) · [AI Automation](../euv-ai-automation/SKILL.md) · [E2E Replay](../euv-e2e-replay/SKILL.md) · [Performance README](../../../performance/README.md)
