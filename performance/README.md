<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-performance logo" height="120">

# euv-performance

**Release benchmarks, frame latency and allocation measurements**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-performance)](https://crates.io/crates/euv-performance)
[![Docs.rs](https://img.shields.io/docsrs/euv-performance?style=flat-square)](https://docs.rs/euv-performance)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-performance/latest/) · [Benchmark Report](./BENCHMARK_REPORT.md)

</div>

---

## Overview

`euv-performance` measures reactivity, layout, text, rendering, interactive components, 2D and 3D workloads, and time to first frame. The [current report](./BENCHMARK_REPORT.md) covers 34 standard benchmarks and 19 stress scenarios. Its headless timing numbers are not physical display frame rates.

## Installation

```sh
cargo install euv-performance
```

## Usage

Run an installed `euv-performance` binary with `--json` for the standard suite. From this workspace, choose a workload:

```sh
cargo run -p euv-performance --release -- --json
cargo run -p euv-performance --release -- --ttff --json
cargo run -p euv-performance --release -- --stress-matrix --json
cargo run -p euv-performance --release -- --hotspot-stress --json
```

For the full measurement and validation workflow, run:

```sh
bash scripts/bench/stress-bench.sh --runs 5 --json-out target/benchmarks.json
```

The runner warms up the binary, takes the median of five runs for each standard metric, then measures the stress matrix once. Check the exit code and the JSON `failures` array. `--write-report` replaces `performance/BENCHMARK_REPORT.md` even when a budget fails. Do not interpret the presence of a report as a passing result.

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy --manifest-path performance/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path performance/Cargo.toml
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
