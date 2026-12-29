//! euv-cli
//!
//! Cross-platform command-line toolchain for euv providing native run, build,
//! hot-reload dev server, Hyperlane HTTP/SSE dynamic update server, Markdown
//! documentation site builder, cross-target check, formatting, environment
//! diagnostics, project scaffolding, shell completions, and live/artifact inspection.

mod args;
mod blender;
mod builder;
mod command;
mod config;
mod dx;
mod fmt;
mod hot;
mod platform;
mod update_server;
mod verify;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    args::*, blender::*, builder::*, command::*, config::*, dx::*, fmt::*, hot::*, platform::*,
    update_server::*, verify::*,
};

#[cfg(feature = "update-server")]
use std::collections::HashMap;
#[cfg(unix)]
use std::fs::Permissions;
#[cfg(feature = "update-server")]
use std::net::AddrParseError;
#[cfg(test)]
use std::net::Shutdown;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(target_os = "macos")]
use std::os::unix::fs::symlink;
#[cfg(all(test, not(feature = "update-server")))]
use std::rc::Rc;
#[cfg(feature = "update-server")]
use std::sync::OnceLock;
use std::{
    borrow::Cow,
    cmp,
    collections::{
        BTreeMap, BTreeSet, HashSet, btree_map,
        hash_map::{DefaultHasher, RandomState},
    },
    env::{self, VarError, consts},
    ffi::{OsStr, OsString},
    fs::{self, DirEntry, File, Metadata, OpenOptions},
    hash::{BuildHasher, Hasher},
    io::{self, BufRead, BufReader, Error, ErrorKind, Read, Write},
    iter::Peekable,
    mem::take,
    net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    num::{NonZeroUsize, TryFromIntError},
    path::{Component, Path, PathBuf, StripPrefixError},
    process::{self, Child, ChildStdin, Command, ExitStatus, Output, Stdio},
    str::{Chars, SplitWhitespace, Utf8Error, from_utf8},
    string::FromUtf8Error,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{self, JoinHandle, Scope, ScopedJoinHandle},
    time::{self, Duration, Instant, SystemTime, UNIX_EPOCH},
};
#[cfg(all(test, feature = "update-server"))]
use update_server::{accept_encoding_allows_gzip, is_addr_in_use_error_text, resolve_bind_addr};

#[cfg(all(test, not(feature = "update-server")))]
use euv_core::DynamicUpdateHub;
#[cfg(test)]
use euv_core::{
    Color, DisplayListWireCodec, DrawCommand, GuestAbiError, RegistryWasmFetcher,
    WasmDynamicManager, WasmDynamicScope,
};
use {
    clap::{ArgAction, Args, Parser, Subcommand, ValueEnum},
    crate_cli::{UnifiedFmtReport, WorkspaceFormatter},
    euv_automation::{
        InteractionLogicSuiteReport, MeasuredValue, PerfNonRegressionSuiteReport,
        UI_ANOMALY_RULE_COUNT, UiConsistencySuiteReport, VerifyBaselineV1, VerifyExecutionMode,
        VerifyProtocolReportV1, VerifyRunConfig, VerifySuiteFilter, VerifySuiteStatus,
        VerifySuitesReport, VerifyVerdict, VisualQualitySuiteReport,
    },
    euv_core::{
        ArtifactKind, BLEND_MAGIC, BakedAssetBundle3D, BlendCompression, BlendInspectionReport,
        BlendInspector, BlobArtifact, ClientNegotiation, CollectionEntry3D,
        DEFAULT_MAX_ARTIFACT_BYTES, DYNAMIC_EVENT_SCHEMA_V1, DYNAMIC_HOST_ABI_V1,
        DYNAMIC_MANIFEST_SCHEMA_V1, DYNAMIC_PROTOCOL_VERSION_V1, DecodedRgbaImage,
        DeliveryChannelMode, DirectoryGltfResolver, DisplayList, DynamicCrypto, DynamicNodeSpec,
        DynamicReleaseError, DynamicStyleSpec, ENV_EUV_UPDATE_CACHE_DIR, ENV_EUV_UPDATE_CHANNEL,
        ENV_EUV_UPDATE_URL, EUV3D_DEFAULT_LOD_LEVELS, EUV3D_FORMAT_VERSION_V2, EUV3D_MAGIC,
        EUV3D_SECTION_ALIGNMENT, Euv3dBakeConfig, Euv3dHeader, Euv3dPackage, Euv3dPackageView,
        Euv3dSectionEntry, Euv3dSectionKind, EuvPakArchive, EuvPakEntryKind, EuvPakWriter,
        EuvPluginManifest, EuvPluginRegistry, GUEST_APP_ABI_VERSION, GUEST_EXPORT_ABI_VERSION,
        GUEST_EXPORT_ALLOC, GUEST_EXPORT_DEALLOC, GUEST_EXPORT_HANDLE_EVENT, GUEST_EXPORT_INIT,
        GUEST_EXPORT_MEMORY, GUEST_EXPORT_RENDER, GUEST_EXPORT_RESTORE_STATE,
        GUEST_EXPORT_SHUTDOWN, GUEST_EXPORT_SNAPSHOT_STATE, GUEST_EXPORT_TICK, GraphicsBackend,
        GuestAppRuntime, GuestHostInit, GuestRuntimeConfig, GuestRuntimeError,
        ImportedAnimationClip3D, ImportedModel3D, ImportedScene3D, MemoryGltfResolver, Mesh3D,
        MeshLodChain, ModelImporter3D, NoopGuestHostBridge, PLUGIN_DEFAULT_ENTRY_POINT,
        PLUGIN_DEFAULT_MIN_EUV_VERSION, PLUGIN_MANIFEST_FILENAME, PLUGIN_MANIFEST_SCHEMA_V1,
        PbrMaterial, PlatformCapabilities, PlatformKind, PluginCapability,
        PluginCompatibilityReport, PrincipledMaterial3D, ReleaseActivatedEvent, ReleaseInfo,
        ReleaseManifest, RenderConfig, RenderMode, Renderer, RouteManifest,
        SSE_EVENT_RELEASE_ACTIVATED, SafeSync, SceneGraph3D, SceneNode3D, Size, StagedGuestModule,
        WASM_EXPORT_ABI, WASM_EXPORT_RENDER, WasmDynamicError, WasmExecutionOutput,
        WasmParsedModule, WasmSandboxConfig,
    },
    euv_docs::{DocSiteConfig, DocsBuildOptions, GeneratedSiteReport},
    lombok_macros::{Data, Getter, New},
    serde::{Deserialize, Serialize},
    serde_json::{self, Map, Value, from_str, to_string, to_string_pretty},
    tokio::runtime::{Builder, Runtime},
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
#[cfg(feature = "update-server")]
use {
    hyperlane::{
        CACHE_CONTROL, CONTENT_TYPE, Context, Method, Response, ResponseData, ResponseError,
        Server, ServerConfig, ServerControlHook, ServerHook, Status, Stream,
        tokio::{
            runtime, select,
            sync::watch::{self, Receiver, Sender, error::SendError},
            task,
            time::{Interval, MissedTickBehavior, error::Elapsed, interval, timeout},
        },
    },
    hyperlane_plugin_sse::{SseConfig, SseError, SseEvent, SseHub, SseStream, SseSubscription},
    lombok_macros::CustomDebug,
    serde_json::to_vec,
};
