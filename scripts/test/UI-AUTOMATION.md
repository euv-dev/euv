# UI and interaction verification

Run from the `euv` repository root. Use Python 3.10 or later, Cargo and the normal workspace prerequisites. To include Agent, check out `euv-agent` and its `hyperlane` dependency as siblings. With a nonstandard layout use `--agent-root /path/to/euv-agent`. The runner never installs tools or changes dependencies to make a test pass.

```sh
python3 -B scripts/test/ui_verify.py
python3 -B scripts/test/ui_verify.py showcase
python3 -B scripts/test/ui_verify.py agent
python3 -B scripts/test/ui_verify.py both --suite matrix --json-out target/ui/matrix.json
python3 -B scripts/test/ui_verify.py both --suite full --json-out target/ui/full.json
python3 -B scripts/test/test-ui-verify.py
```

## Select the smallest useful run

| Suite             | When                                                       | What is verified                                                                                                                                                                                                             |
| ----------------- | ---------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `quick` (default) | After a local edit                                         | Real mounts and input events, responsive layout, forms and navigation, color and focus invariants, interactions and their application state changes. The shared automation probes are separate from application route tests. |
| `matrix`          | After touching a shell, control, theme, gesture or overlay | Everything in `quick`, plus route and viewport sweeps, mixed scripts at high DPI, full screen, drawers, list virtualization, cancellation, streaming, paired devices, voice calls and theme changes.                         |
| `full`            | Before review                                              | All discovered library tests in the selected targets, including the matrix. This does not replace the workspace, coverage, device or release gates.                                                                          |

`showcase` selects `euv-showcase`, `euv-ui` and `euv-automation` with `cli-fast`. `agent` selects `euv-agent-app` with `fast`. `both` runs these workspaces in parallel without merging their dependency graphs. Agent tests use the dependency selected by Agent's own manifest and lockfile, not necessarily the adjacent framework checkout. A missing requested workspace is an error. In each checkout, Cargo validates freshness before any test binary runs. Never reuse an executable by filename or trust a saved passing report.

The Agent quick suite mounts the live subagent topology and checks painted labels against their metadata rows. For text layout changes, run the same command on Linux and the development host. Fonts can have different advances even at the same scale. A native pass does not override an overlap reported by another platform. Use the report's exact replay command with the same workspace revision, lockfile, fonts and target.

The quick feedback goal is one second on a warm developer machine; it is not a release threshold. Report wall time and test time separately. Compare at least three warm runs on the same hardware, inputs and profiles. Use only runs with `cargo_fresh` true for every selected crate for warm timings, retain slow and failed runs, and report cold builds separately. Keep profiling and release latency gates out of concurrent compilation. Preserve coverage and the same time budgets when optimizing. Remove external waits with temporary local services, not by dropping assertions or increasing timeouts.

## Local and CI scheduling

Run `python3 -B scripts/test/workspace_tests.py --dry-run` from either workspace to inspect its complete test plan. Remove `--dry-run` to execute the same phases as the pre-commit hook and the pull request. The fast profiles are for checks, not distribution builds. Latency probes run in isolation; a failure in any phase fails the command.

For coverage, prefix the full `crate coverage` command from the Rust workflow with `python3 -B scripts/test/coverage_runner.py` (from the Agent checkout, use `python3 -B ../euv/scripts/test/coverage_runner.py`). The native CLI builds the instrumented workspace and evaluates line and branch coverage against the base revision. The runner partitions complete Showcase and Agent app inventories, not just the quick list. Each batch uses one test thread and its own temporary directory. A failed, missing, duplicated or ignored selected test fails the run. Other binaries and filtered invocations retain native execution. Compare timing only for the same inventory, build profile, target and cache state.

Local checks materialize the index independently of unstaged edits. Reuse is limited to unchanged source timestamps and build artifacts, never test results. A concurrent hook that cannot acquire its checkout lock fails rather than sharing a mutable tree. Use the `gate-time` lines to distinguish validation time from compilation time.

## Contract for every scenario

1. Identify the page, viewport, runtime platform, device scale, theme, locale and initial state in the fixture. Use isolated temporary state and loopback services on ephemeral ports. No user settings, production credentials, fixed LAN endpoints or live model calls.
2. Capture the initial layout, hit target and meaningful state. Act through pointer, touch, key, text input, navigation or scroll events. Advance frame time deterministically with a bound and check settled output. Verify both the visible result and the underlying action. A screenshot, a source-code match, or a state change alone is insufficient.
3. Cover success, disabled or denied actions, cancellation, re-entry and cleanup. At a minimum, pair each new interactive control with a negative assertion: no duplicate callback, no click through a modal, no stale selection, or no retained keyboard focus on return. Test both sides of a layout breakpoint and a resize with the interaction already active.
4. For reported defects, capture the failing assertion before fixing the owner. Keep the test with its crate, register the exact qualified name under `QUICK` or `MATRIX`, and include a failing case identifier, expected vs actual and an exact replay. Do not substitute snapshots for the functional oracle. Never edit thresholds to accept a regression.

### Required axes for affected surfaces

| Surface                    | Cases and expected behavior                                                                                                                                                                                                                                                                                                                                                                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Shell and adaptive layouts | Small phone (320 logical pixels wide), normal phone, landscape, tablet, native desktop and Web; 1x/2x/3x where supported. Respect safe areas and keyboard clearance. Retain order, equal columns and usable final rows. Desktop navigation stays visible even in a narrow window. Native mobile eligibility follows the preference, not desktop width. Web adapts to width. Wide sidebar and safe-header policy can still keep a header visible. |
| Controls and rich text     | Light and dark, all 34 palette pairs for token invariants; long CJK, emoji and mixed scripts. WCAG normal text at least 4.5:1. Hover and press change background only, with stable foreground, borders, geometry and hit targets. Check focus, caret panning, clipping, disabled activation and release outside the target.                                                                                                                      |
| Transitions and overlays   | Initial frame, mid-transition, settled frame and back/escape. No duplicate full-screen buttons, stale popovers, backdrop drift, hidden navigation on re-entry or tap-through. Exercise pointer movement, touch drag cancellation, scroll boundaries and keyboard dismissal.                                                                                                                                                                      |
| Agent                      | Chat send/interrupt/regenerate, attachment actions, model selection, live themes, local/remote workspace identity, streamed changes, minimized call controls, thread switching and back-stack order. Assert the intended conversation changes and unaffected sessions do not.                                                                                                                                                                    |
| Showcase                   | Route navigation and resize, palette switches, form validation, table sort and scrolling, media/full-screen exit, keyboard and touch. Verify the control is operable as well as visible.                                                                                                                                                                                                                                                         |

For every audited scene, retain all eleven rules: edge inset, clipping/overflow, safe-area collision, sibling overlap, contrast, sibling control height parity, scroll chaining, repaint coherence, display-list order, competing scroll regions and painted-text overlap. Do not discard warnings or exempt an entire route to suppress a false positive. Record why an intentional overlay is shielded. Token checks across palettes are not proof of every route in every palette.

## Evidence and failure handling

The runner writes `euv-ui-check/v1` JSON atomically when `--json-out` is specified. Require a zero exit code, `status: completed` and `passed: true`. Check the target, suite, timestamp and unique `run_id` against the invocation. Use a distinct output path for each concurrent run. Relative `--json-out` paths are resolved from the invoking directory. The driver replaces the previous result with a `running` record before launching Cargo. Treat a missing, old, incomplete or interrupted report as failure. `--timeout` sets a single wall-clock budget (900 seconds by default) for the builds, inventory and all test batches together. Each batch receives a private temporary directory. Use ephemeral ports and isolated data paths even when running in separate processes. Each workspace records Cargo and execution durations separately. Each crate records its inventory size, exact requested names, actual pass count, freshness and unexpected, missing, ignored or failed cases. A build failure, timeout, invalid inventory, absent case, ignored selection, duplicate, nonzero process exit or incomplete summary fails the run. A successful sibling never cancels a failure. Replay individual failures with the printed command from the indicated checkout or use the `replay_argv` array. Keep reports in ignored build directories and redact sensitive output before sharing.

The Showcase and Agent pre-commit hooks and PR workflows run their respective `quick` suites before the full workspace tests. The Agent checkout needs a sibling framework with the verification driver. A case marked ignored in any selected suite, including `full`, fails verification. Compare the actual qualified `cases` arrays as sets before comparing timings; changing a manifest is not a speedup.

For release acceptance run the separate framework protocol in a quiet environment:

```sh
cargo run --release -p euv-cli --bin euv -- verify --suite all --baseline benchmarks/observability/baselines/v1.json --json-out target/ui-protocol.json
python3 -B benchmarks/observability/scripts/validate_verify_protocol.py --baseline benchmarks/observability/baselines/v1.json target/ui-protocol.json
```

Require both commands to succeed and the protocol verdict to be `pass`. A well-formed failed verdict is still a failure. Use display snapshots, event traces, runtime telemetry and panic evidence; screenshots and framebuffer dumps are failure diagnostics only. A headless run cannot certify a physical GPU, real OS keyboard, platform accessibility, audio device or browser console. Use a live bridge and device runs for affected integrations and preserve `unobservable` with its reason until measured.
