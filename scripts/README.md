<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv scripts logo" height="120">

# Euv Scripts

**Environment provisioning, cross-platform builds, benchmarks and verification runners**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [UI Verification Guide](./test/UI-AUTOMATION.md)

</div>

---

## Overview

Unified environment provisioning, cross-platform build, theme packaging, benchmarking, UI verification, and end-to-end checks organized by responsibility.

## Directory Layout

```text
scripts/
├── bench/
│   ├── ci-perf-ratchet.py         # CI performance ratchet comparing benchmark JSON against committed baselines
│   ├── run-stress-report.py       # Release benchmarks, stress matrix, observability, automation gates, and reports
│   └── stress-bench.sh            # Compatibility wrapper forwarding arguments to run-stress-report.py
├── build/
│   ├── build-web.sh               # Verified WebAssembly release bundle
│   ├── build-theme-variants.sh    # WebAssembly showcase theme-variant bundle
│   ├── build-android-apk.sh       # Android or Wear OS APK; --install opts into deployment
│   ├── build-ios-sim.sh           # iOS Simulator release build; launches unless --no-launch is passed
│   ├── build-harmony.sh           # HarmonyOS/OpenHarmony release build; --install opts into deployment
│   ├── build-wearable.sh          # Wearable host bundles; --install opts into deployment where supported
│   ├── build-miniapp.sh           # Super-app MiniApp host bundles
│   ├── build-quickapp.sh          # QuickApp host bundles
│   ├── wasm-host-common.sh        # Shared zero-DOM WebAssembly host builder
│   └── write-release-manifest.py  # Deterministic native update inventory
├── ci/
│   └── upload_page_artifact.py    # Authenticated digest-bound chunked static-site uploader with retries
├── env/
│   ├── common.sh                  # Shared logging, platform detection, and local environment loading
│   ├── doctor.sh                  # Host toolchain, emulator, SDK, and connected-device diagnostics
│   ├── generate-icon.py           # PNG/ICO/ICNS icon generator
│   ├── setup-all.sh               # Cross-platform environment bootstrap
│   ├── setup-rust.sh              # Rust targets and WebAssembly tools
│   ├── setup-web.sh               # WebAssembly, Node, Playwright, and browser prerequisites
│   ├── setup-android.sh           # Android and Wear OS SDK, NDK, emulator, and AVD setup
│   ├── setup-apple.sh             # Xcode and Apple simulator checks
│   ├── setup-harmony.sh           # OpenHarmony SDK and toolchain setup
│   └── setup-vm-emulators.sh      # Linux VM and emulator infrastructure
├── package_version.py             # Resolve the workspace package version through Cargo
└── test/
    ├── UI-AUTOMATION.md           # UI verification suites, scheduling, and evidence contract
    ├── check-android-generated-java.py # Compile-checks generated Android bridge Java against the Android SDK
    ├── ci-parity-guard.py         # Local/CI parity checks
    ├── coverage_runner.py         # Coverage prefix runner for bounded UI test batches
    ├── e2e-all.sh                 # Formatting, lint, tests, target checks, markers, observability, and performance gates
    ├── ui_verify.py               # Quick/matrix/full Showcase, shared UI, automation, and Agent test runner
    ├── workspace_tests.py         # Full workspace runner with serial timing-sensitive phases
    ├── test-cache-cargo.py        # Tests for dependency-cache and release-workflow policy
    ├── test-coverage-runner.py    # Tests for coverage scheduling
    ├── test-githooks.py           # Tests for pre-publish hook gates
    ├── test-staged-snapshot.py    # Tests for staged-tree snapshots
    ├── test-ui-verify.py          # Tests for ui_verify.py
    └── test-workspace-tests.py    # Tests for workspace_tests.py
```

## Quick Start

Run commands from the repository root. Environment setup scripts install prerequisites; run only those required for your target.

```bash
./scripts/env/setup-web.sh
./scripts/env/setup-android.sh
./scripts/env/doctor.sh

./scripts/build/build-web.sh
./scripts/build/build-theme-variants.sh
./scripts/build/build-android-apk.sh
./scripts/build/build-ios-sim.sh --no-launch
```

Build wrappers create release artifacts by default. Android, Wear OS, HarmonyOS, and wearable wrappers deploy only when `--install` is explicitly passed. The iOS Simulator wrapper launches the built app unless `--no-launch` is passed.

## UI Verification

```bash
python3 -B scripts/test/ui_verify.py showcase --suite quick
python3 -B scripts/test/ui_verify.py showcase --suite matrix --json-out target/ui/matrix.json
python3 -B scripts/test/ui_verify.py both --suite quick --agent-root ../euv-agent
```

The target defaults to `both`; use `showcase` when the sibling Agent checkout is unavailable. Suites are `quick`, `matrix`, and `full`. `--json-out` writes an `euv-ui-check/v1` report, including failures, and `--timeout` sets the overall wall-clock budget. See [UI-AUTOMATION.md](test/UI-AUTOMATION.md) for scheduling and evidence requirements.

## Benchmarks and Reports

```bash
python3 -B scripts/bench/run-stress-report.py
python3 -B scripts/bench/run-stress-report.py --runs 5 --write-report
python3 -B scripts/bench/run-stress-report.py --json-out target/bench/summary.json --observability-out target/bench/observability.json
```

By default, the runner builds `euv-benchmarks` in release mode, aggregates warmed benchmark runs, and executes stress, observability, and automation gates. `--write-report` overwrites `benchmarks/BENCHMARK_REPORT.md`; omit it to leave that file unchanged. The exit code still reports gate failures. `scripts/bench/stress-bench.sh` remains a compatibility wrapper and forwards the same flags. Run `python3 -B scripts/bench/run-stress-report.py --help` for build, skip, and ledger options.

## Full Verification

```bash
./scripts/test/e2e-all.sh
```

This runs formatting, clippy, workspace tests, CI parity checks, cross-target checks, native/WASM marker checks, observability validation, and release performance/stress gates.

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
