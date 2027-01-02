mod a11y;
mod ai_dynamic;
mod badge_overflow;
mod brand;
mod chart;
mod chart_layout;
mod chrome_policy;
mod code_find;
mod components;
mod cov_display_data;
mod cov_forms_inputs;
mod cov_layout_nav_overlays;
mod cov_rich_media_studio;
mod cross_component_consistency;
mod custom_enums;
mod custom_styles;
mod error_boundary;
mod file_explorer;
mod forms_kit;
mod fullscreen_btn;
mod hidpi_lossless;
mod html_preview;
mod inline_viewport_playability;
mod layout_data_kit;
mod markdown_fixes;
mod mermaid_layout;
mod perf_ui_charts;
mod reactive_coherency;
mod round2_button;
mod round2_chrome;
mod round2_forms;
mod round2_virtual_list;
mod scene_studio;
mod streaming_md;
mod stress_stability_soak;
mod theme;
mod touch_selection_ui_consistency;
mod ui_standards_coverage;
mod uitc_1;
mod uitc_2;
mod uitc_3;
mod uitc_4;
mod uitc_5;
mod utf8_and_resilience;
mod viewport3d;
mod virtual_list;
mod webview_sheet;

use std::{
    alloc::{GlobalAlloc, Layout, System},
    any::Any,
    env::var,
    ffi::OsStr,
    fs::{self, write},
    io::{self, Write},
    net::{SocketAddr, TcpListener},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    thread::{JoinHandle, sleep, spawn},
    time::{Duration, Instant},
};

use super::*;
