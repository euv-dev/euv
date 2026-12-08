<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-performance logo" height="120">

# euv-performance

**Reproducible CPU, Layout, Reactivity, Allocation, TTFF & 3D Benchmark Harness**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-performance)](https://crates.io/crates/euv-performance)
[![Docs.rs](https://img.shields.io/docsrs/euv-performance?style=flat-square)](https://docs.rs/euv-performance)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-performance/latest/) · [Benchmark Report](./BENCHMARK_REPORT.md)

</div>

---

## Overview

`euv-performance` is the reproducible release benchmarking, allocation profiling, cold-start TTFF, 5-subsystem hotspot stress, and cross-platform observability harness for [`euv`](../README.md). It validates 240Hz/360Hz/480Hz tail-latency budgets, steady-state zero-allocation invariants, visual HiDPI/3D quality metrics, and schema-validated JSON observability reports.

## Installation

```sh
cargo add euv-performance
```

## Usage

```sh
cargo run --manifest-path performance/Cargo.toml --release
cargo run --manifest-path performance/Cargo.toml --release -- --ttff
cargo run --manifest-path performance/Cargo.toml --release -- --stress-matrix
cargo run --manifest-path performance/Cargo.toml --release -- --hotspot-stress
./scripts/bench/stress-bench.sh --runs 5 --write-report
```

## Verification

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy --manifest-path performance/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path performance/Cargo.toml
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
