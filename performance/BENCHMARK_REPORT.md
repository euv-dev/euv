# Euv Release Benchmark & Stress Verification Report

Local release-profile measurements of the 0.73.0 workspace. This is a source checkout with unpublished changes, not a benchmark of the distributed binaries.

**Overall result: FAIL.** **3D stress missed its budget.** In the 240 Hz scene, 2 of 120 samples exceeded both 4.17 ms and 6.94 ms. One also exceeded 16.67 ms. The p99 was 14.78 ms and the slowest sample took 42.05 ms. The observability check and all 67 release automation tests passed.

The three failed checks are nested thresholds on `stress_game3d_240hz_stability`, not three separate scenarios. The table below includes the outliers. A separate pre-fix run on the same host measured `game3d_cinematic_max_rt_125pct` at 4.493 ms, above its 4.17 ms limit. The run reported here measured that benchmark at 4.140 ms. These are separate measurements, not a controlled speedup comparison.

## Run Metadata

| Field                           | Value                                                                                                                                                                                                             |
| :------------------------------ | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Source                          | Base `7b2c65ca42`; local Git tree `2f31fdad50d7309c45fec5107944f6320f638df6` for the benchmarked source and renderer                                                                                              |
| Generated (UTC)                 | `2026-12-12T18:41:29Z`                                                                                                                                                                                            |
| Host                            | Apple M5 Max, 64 GiB, macOS 27.2.1 (arm64), rustc 1.100.1                                                                                                                                                         |
| Benchmark Suite                 | 29 release benchmarks (median of 5 warmed runs)                                                                                                                                                                   |
| Full-Suite Median Wall Time     | 0.826s                                                                                                                                                                                                            |
| Observability Schema v1 Gate    | PASS (`report-v1.schema.json`, `native_heap=measured`, 1.41s)                                                                                                                                                     |
| Automation Release Verification | PASS (`test result: ok. 67 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s`, 124.85s)                                                                                                  |
| Present Timing Provenance       | `submission_proxy` (headless harness workload timing, NOT physical OS compositor scanout proof; 144 Hz reference = `6.94 ms`; does not promise zero frame drops under all loads or surface/driver/thermal faults) |

## Stress Verification Matrix (Tail Latency, 480Hz Budgets & Allocs)

Each row summarizes one stress run. Effective FPS is throughput derived from the workload duration. It is not a measured display refresh rate. The budget columns count individual samples above the indicated time.

| Scenario                              | Iters |      p50 |      p95 |      p99 |    p99.9 |      Max | >2.08ms (480Hz) | >2.78ms (360Hz) | >4.17ms (240Hz) | Allocs/f |   Bytes/f | Eff. FPS |
| :------------------------------------ | ----: | -------: | -------: | -------: | -------: | -------: | --------------: | --------------: | --------------: | -------: | --------: | -------: |
| `stress_partial_single_row_update_ab` |    60 |  14.8 us |  20.5 us |  40.1 us |  40.1 us |  40.1 us |               0 |               0 |               0 |      0.1 |   2.4 KiB |   63,216 |
| `stress_virtual_list_scroll_tail`     |   120 |  53.0 us |  76.8 us | 109.2 us | 161.3 us | 161.3 us |               0 |               0 |               0 |      0.0 |       0 B |   17,655 |
| `stress_window_resize_reflow`         |    60 | 205.2 us | 247.2 us | 392.0 us | 392.0 us | 392.0 us |               0 |               0 |               0 |      0.1 | 187.7 KiB |    4,763 |
| `stress_terminal_tui_diff`            |   200 |  12.4 us |  13.3 us |  30.7 us |  40.2 us |  40.2 us |               0 |               0 |               0 |      0.0 |       0 B |   76,516 |
| `stress_scroll_240hz_stability`       |   240 |  92.4 us | 120.2 us | 228.1 us | 397.8 us | 397.8 us |               0 |               0 |               0 |      0.0 |       0 B |   10,258 |
| `stress_idle_anim_480hz_stability`    |   240 |  24.3 us |  63.1 us | 128.6 us | 151.5 us | 151.5 us |               0 |               0 |               0 |      0.0 |       0 B |   34,945 |
| `stress_pointer_move_480hz_stability` |   240 |   0.5 us |  62.1 us |  67.0 us | 113.5 us | 113.5 us |               0 |               0 |               0 |      0.0 |       0 B |   50,287 |
| `stress_game2d_240hz_stability`       |   240 | 311.8 us | 608.6 us | 747.1 us | 783.9 us | 783.9 us |               0 |               0 |               0 |      0.0 |       0 B |    3,099 |
| `stress_game2d_480hz_pacing`          |   240 | 273.2 us | 684.4 us | 774.9 us | 924.4 us | 924.4 us |               0 |               0 |               0 |      0.0 |       0 B |    3,034 |
| `stress_game3d_240hz_stability`       |   120 |  3.13 ms |  3.46 ms | 14.78 ms | 42.05 ms | 42.05 ms |             120 |              96 |               2 |      0.0 |       0 B |      287 |
| `stress_game3d_240hz_stability_gpu`   |   240 |   2.5 us |  33.0 us |  36.4 us |  80.3 us |  80.3 us |               0 |               0 |               0 |      0.0 |   2.8 KiB |   97,353 |
| `stress_game3d_480hz_city_hud_pacing` |   120 |  2.58 ms |  2.85 ms |  3.39 ms |  3.42 ms |  3.42 ms |             120 |              13 |               0 |      0.0 |       0 B |      381 |
| `stress_game3d_ue5_dense_city_240hz`  |    96 |  2.50 ms |  2.72 ms |  2.76 ms |  2.76 ms |  2.76 ms |              94 |               0 |               0 |      0.0 |       0 B |      402 |
| `stress_cold_start_ttff`              |     8 | 946.7 us |  1.51 ms |  1.51 ms |  1.51 ms |  1.51 ms |               0 |               0 |               0 |    556.5 |  5.81 MiB |      977 |

### 240Hz / 360Hz / 480Hz Sustained High-Refresh Stability Summary

| Scenario                              |      p50 |      p99 |    p99.9 |   Jitter | Miss 240Hz | Miss 360Hz | Miss 480Hz | Allocs/f | Eff. FPS | Verification Detail                                                                                                                                                                                |
| :------------------------------------ | -------: | -------: | -------: | -------: | ---------: | ---------: | ---------: | -------: | -------: | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `stress_scroll_240hz_stability`       |  92.4 us | 228.1 us | 397.8 us |  26.4 us |      0.00% |      0.00% |      0.00% |      0.0 |   10,258 | 1280x720 cards=80 jitter=26.4us miss240=0.00% miss360=0.00% miss480=0.00% fps=10258 layout_nodes=0 composite_only=240/240 unique_y=240 allocs=0.0/f bytes=0B/f                                     |
| `stress_idle_anim_480hz_stability`    |  24.3 us | 128.6 us | 151.5 us |  16.6 us |      0.00% |      0.00% |      0.00% |      0.0 |   34,945 | 1280x720 anim_480hz jitter=16.6us miss240=0.00% miss360=0.00% miss480=0.00% fps=34945 allocs=0.0/f bytes=0B/f                                                                                      |
| `stress_pointer_move_480hz_stability` |   0.5 us |  67.0 us | 113.5 us |  25.8 us |      0.00% |      0.00% |      0.00% |      0.0 |   50,287 | 1280x720 cards=40 hits=240/240 jitter=25.8us miss240=0.00% miss360=0.00% miss480=0.00% fps=50287 allocs=0.0/f bytes=0B/f                                                                           |
| `stress_game2d_240hz_stability`       | 311.8 us | 747.1 us | 783.9 us | 169.2 us |      0.00% |      0.00% |      0.00% |      0.0 |    3,099 | 800x520 ent=40 jitter=169.2us miss240=0.00% miss360=0.00% miss480=0.00% fps=3099 allocs=0.0/f bytes=0B/f                                                                                           |
| `stress_game2d_480hz_pacing`          | 273.2 us | 774.9 us | 924.4 us | 188.7 us |      0.00% |      0.00% |      0.00% |      0.0 |    3,034 | 800x520 ent=40 paced480hz submitted=256 missed_vsyncs=0 jitter=188.7us miss240=0.00% miss360=0.00% miss480=0.00% fps=3034 allocs=0.0/f bytes=0B/f                                                  |
| `stress_game3d_240hz_stability`       |  3.13 ms | 14.78 ms | 42.05 ms |  3.70 ms |      1.67% |     80.00% |    100.00% |      0.0 |      287 | 800x450 Cinematic+GI jitter=3702.9us miss240=1.67% miss360=80.00% miss480=100.00% fps=287 rays=8373 pool_reuse=125 allocs=3 frame_allocs=0.0/f bytes=0B/f parity=true                              |
| `stress_game3d_240hz_stability_gpu`   |   2.5 us |  36.4 us |  80.3 us |  13.7 us |      0.00% |      0.00% |      0.00% |      0.0 |   97,353 | 800x450 GpuDirectComposite [headless_simulation/submission_proxy] jitter=13.7us miss240=0.00% miss360=0.00% miss480=0.00% fps=97353 cpu_rgba_bytes=0 gpu_direct=240/240 allocs=0.0/f bytes=2868B/f |
| `stress_game3d_480hz_city_hud_pacing` |  2.58 ms |  3.39 ms |  3.42 ms | 150.2 us |      0.00% |     10.83% |    100.00% |      0.0 |      381 | 800x450 City+HUD+Blit+Pacing480Hz submitted=124 missed_vsyncs=0 rays=8396 hud_cmds=360 pool_reuse=124 jitter=150.2us miss240=0.00% miss360=10.83% miss480=100.00% fps=381 allocs=0.0/f bytes=0B/f  |

### Cold-Start TTFF Stage Breakdown (`stress_cold_start_ttff`)

| Stage                                       | Median Latency / Detail                                   |
| :------------------------------------------ | :-------------------------------------------------------- |
| `t0 -> t1` App + Renderer init              | 0.040 ms                                                  |
| `t1 -> t2` Font ready                       | 0.031 ms                                                  |
| `t2 -> t3` Initial mount                    | 0.023 ms                                                  |
| `t3 -> t4` First layout                     | 0.018 ms (101 nodes)                                      |
| `t4 -> t5` First display list / paint       | 0.006 ms (151 cmds)                                       |
| `t5 -> t6` First frame present              | 0.837 ms (240 batches)                                    |
| **Total Cold-Start TTFF (p50 / p95 / max)** | **0.947 ms** / 1.505 ms / 1.505 ms (555 allocs, 5.81 MiB) |

### Interleaved A/B Partial-Layout Damage Proof (`stress_partial_single_row_update_ab`)

| Arm                                                      |        p50 |        p95 |        p99 |    p99.9 | Dirty Ratio | Full Redraws / Parity                |
| :------------------------------------------------------- | ---------: | ---------: | ---------: | -------: | ----------: | :----------------------------------- |
| Full Redraw (`partial_layout_damage = false`)            |   166.5 us |   204.7 us |   254.2 us | 254.2 us |      1.0000 | 60                                   |
| Surgical Partial Damage (`partial_layout_damage = true`) |    14.8 us |    20.5 us |    40.1 us |  40.1 us |      0.0066 | 0                                    |
| **Delta / Verification**                                 | **+91.1%** | **+90.0%** | **+84.2%** |        - |  **-99.3%** | bit-exact parity = `true` (60 steps) |

## Standard 29-Benchmark Release Suite

Latency is the median of five per-run means, not the median of all individual frames. The detail column is taken from the run closest to that latency. Allocation counts below one per operation are shown as fractions, not rounded down to zero.

|  #  | Benchmark ID                           | Iters | Median Latency | Throughput (ops/s) | Allocs/op |  Bytes/op | Verification Detail                                                                                                                                            |
| :-: | :------------------------------------- | ----: | -------------: | -----------------: | --------: | --------: | :------------------------------------------------------------------------------------------------------------------------------------------------------------- |
|  1  | `reactive_signal_memo_diamond`         | 10000 |        88.4 ns |             11.31M |       0.0 |       0 B | checksum=150025000                                                                                                                                             |
|  2  | `reactive_selector_o1_switch`          | 10000 |        32.4 ns |             30.85M |       0.0 |       0 B | hits=10000                                                                                                                                                     |
|  3  | `layout_clean_subtree_cache`           |  1000 |        12.2 ns |             82.19M |       0.0 |       0 B | cache_hits=1000                                                                                                                                                |
|  4  | `font_unicode_cjk_atlas_pack`          |   100 |        2.71 us |             368.7k |       0.0 |       0 B | packed_glyphs=8                                                                                                                                                |
|  5  | `render_software_full_redraw`          |    20 |       77.94 us |              12.8k |       0.0 |       0 B | batches=130 allocs=0.0/f bytes=0B/f hash=0x474cf1172cf38205                                                                                                    |
|  6  | `render_software_sdf_800x600`          |    20 |      144.05 us |               6.9k |      0.05 |       2 B | batches=130 min_batches=130 total_batches=2600 allocs=0.1/f bytes=2B/f hash=0x3b6ebbbb5575db33                                                                 |
|  7  | `render_hardware_gpu_batching`         |   200 |      150.93 us |               6.6k |     0.005 |       0 B | batches=21 min_batches=21 total_batches=4200 allocs=0.005/f bytes=0B/f hash=0x3b6ebbbb5575db33                                                                 |
|  8  | `game_ecs_physics_256_bodies`          |   200 |        7.06 us |             141.7k |     0.005 |      20 B | entities=256 collisions=1111 allocs=0.005/f bytes=20B/f                                                                                                        |
|  9  | `game_particles_1024_pool`             |  1000 |        1.11 us |             902.7k |       0.0 |       0 B | active_particles=1024 min_active=1024 allocs=0.0/f bytes=0B/f                                                                                                  |
| 10  | `game3d_pbr_bvh_raytrace`              |    60 |        1.77 ms |              564.3 |       0.0 |       0 B | warmup=6 tris=17156 rays=4686 allocs=0.0/f bytes=0B/f                                                                                                          |
| 11  | `game3d_cinematic_max_rt_125pct`       |    60 |       4.140 ms |              241.6 |       0.0 |       0 B | warmup=6 res=1200x600 rays=17267 allocs=0.0/f bytes=0B/f                                                                                                       |
| 12  | `game3d_ue5_dense_city_hiz_tsr`        |    60 |        2.71 ms |              369.4 |       0.0 |       0 B | objs=749 hiz_culled=20 tris=23021 rays=6168 reproj=3802 lights=33 out=960x540_TSR allocs=0.0/f bytes=0B/f                                                      |
| 13  | `stress_long_list_virtual_100k`        |    30 |       93.36 us |              10.7k |      12.4 |     285 B | rows=100000 scroll_y=4320px shaded=326520 allocs=12.4/f bytes=285B/f                                                                                           |
| 14  | `stress_complex_layout_2000_nodes`     |    40 |        2.25 us |             445.1k |       0.0 |       0 B | initial_nodes=2452 avg_computed=9 avg_skipped=57                                                                                                               |
| 15  | `stress_bulk_reactive_1000_nodes`      |    20 |      281.27 us |               3.6k |       0.0 |       0 B | components=1000 final_rev=22004                                                                                                                                |
| 16  | `stress_wasm_dynamic_load_hotswap`     |    30 |       68.92 us |              14.5k |       0.0 |       0 B | cycles=30 cache=2                                                                                                                                              |
| 17  | `stress_hidpi_4x_1440x3168_scroll`     |    15 |       288.9 ns |              3.46M |       0.0 |       0 B | res=1440x3168@4x shaded=0 allocs=0.0/f bytes=0B/f                                                                                                              |
| 18  | `stress_240hz_scroll_and_hittest`      |   240 |        5.21 us |             192.1k |    0.0125 |       1 B | nodes=1000 hits=240 allocs=0.0125/f bytes=1B/f                                                                                                                 |
| 19  | `render_software_rounded_clip_cards`   |    20 |      202.59 us |               4.9k |       0.0 |       0 B | cards=12 shaded=1132477 hash=0x9d044e0c4c60001a                                                                                                                |
| 20  | `render_software_primitives_image_vec` |    25 |      189.75 us |               5.3k |       0.0 |       0 B | shaded=719974 hash=0xe572b3ab198dae12                                                                                                                          |
| 21  | `render_software_portal_overlay_anim`  |    30 |      210.14 us |               4.8k |       1.5 | 121.8 KiB | res=720x1280@2x shaded=1209382 allocs=1.5/f bytes=124697B/f hash=0x53a5a69ff0961a02                                                                            |
| 22  | `render_hardware_active_batching`      |   200 |       20.72 us |              48.3k |     0.005 |       0 B | batches=35 total_batches=7000 allocs=0.005/f bytes=0B/f                                                                                                        |
| 23  | `font_text_wrap_measure_cache`         |  2000 |       631.4 ns |              1.58M |       0.0 |       0 B | atlas_glyphs=12 checksum=1576934                                                                                                                               |
| 24  | `app_smooth_scroll_fractional`         |   240 |       10.16 us |              98.4k |       0.0 |       0 B | rows=1000 layout_nodes=0 batches=0 allocs=0.0/f bytes=0B/f                                                                                                     |
| 25  | `ui_markdown_codeblock_mount`          |    40 |       87.97 us |              11.4k |       0.0 |       0 B | peak_nodes=887 doc_bytes=3144                                                                                                                                  |
| 26  | `ui_view_macro_mount_500_nodes`        |    50 |       78.14 us |              12.8k |       0.0 |       0 B | nodes_per_mount=569                                                                                                                                            |
| 27  | `ui_router_freeze_switch`              |   100 |       63.38 us |              15.8k |       0.0 |       0 B | routes=8 frozen=7 switches=100                                                                                                                                 |
| 28  | `ui_datatable_filter_select`           |   100 |       85.06 us |              11.8k |       0.0 |       0 B | rows=120 cols=5 updates=100                                                                                                                                    |
| 29  | `cold_start_ttff_stages`               |     8 |        1.71 ms |              583.7 |     555.1 |  5.81 MiB | init=0.04ms font=0.02ms mount=0.02ms layout=0.02ms paint=0.00ms present=0.75ms total=0.85ms p95=7.61ms nodes=101 cmds=151 batches=240 allocs=555 bytes=6089028 |

## Reproducing This Report

From the repository root, run the following command. The report is written before the final budget verdict. Check the exit code and `failures` in the JSON file.

```bash
bash scripts/bench/stress-bench.sh --runs 5 --write-report --json-out target/benchmarks.json
```
