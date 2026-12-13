mod blender;
mod blender_pipeline;
mod builder_core;
mod builder_mobile;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod builder_mobile_lifecycle;
mod cli;
mod dx;
mod hot_ota;
mod pipeline;
mod round1_crash_prevention;
mod verify;

use clap::CommandFactory;
use euv_core::compute_crc32;
#[cfg(feature = "update-server")]
use euv_core::{
    ActivationReport, App, AppConfig, ArtifactKind, BlobArtifact, BusinessCommand,
    BusinessStateStore, CommandOutcome, Context, DefaultStateMigrator, DeliveryChannelMode,
    DynamicNodeSpec, DynamicPageUpdate, DynamicReleaseRuntime, DynamicUpdateBundle,
    DynamicUpdateHub, FrameStats, HarmonyPlatform, HeadlessPlatform, HotUpdateLiveStatus,
    HotUpdateProxyConfig, InteractionSafePoint, Length, MiniAppPlatform, NodeId, PlatformBackend,
    PreparedReleaseCandidate, ProductCardContract, ProductCardEvent, ProductCardProps,
    QuickAppPlatform, ReleaseManifest, RenderConfig, RouteManifest, RoutePinHandle, SafeAreaInsets,
    SceneTree, SlotKey, Style, TerminalHostMode, TerminalPlatform, UpdateClientConfig,
    UpdateWorkerHandle, WasmSandboxConfig, WearablePlatform, WindowConfig, current_context,
    encode_proxy_basic_auth, mount_dynamic_page_slot, mount_dynamic_slot, mount_plain_text_str,
    render_static_plain_text, reset_reactive_runtime, start_updates,
};
#[cfg(feature = "update-server")]
use serde_json::json;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Output;
use std::sync::Mutex;
#[cfg(feature = "update-server")]
use std::{rc::Rc, str::Lines, sync::atomic::AtomicUsize};

use super::*;
