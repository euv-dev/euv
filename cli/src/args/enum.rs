use super::*;

/// CLI target selector covering all 38 concrete euv targets plus target groups (`desktop`, `mobile`, `apple`, `terminal`, `harmony-all`, `wearables`, `miniapps`, `quickapps`, `native`, `all`).
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize, ValueEnum)]
pub enum TargetArg {
    /// Browser WebAssembly target (`wasm32-unknown-unknown`).
    Web,
    /// Android native NDK target (`aarch64-linux-android`).
    Android,
    /// iOS native UIKit/Metal device target (`aarch64-apple-ios`).
    Ios,
    /// iOS Simulator UIKit/Metal target (`aarch64-apple-ios-sim`).
    #[value(name = "ios-sim")]
    IosSim,
    /// iPadOS native UIKit/Metal device target (`aarch64-apple-ios`).
    Ipad,
    /// iPadOS Simulator UIKit/Metal target (`aarch64-apple-ios-sim`).
    #[value(name = "ipad-sim")]
    IpadSim,
    /// macOS native AppKit/Metal target (`aarch64-apple-darwin` / `x86_64-apple-darwin`).
    Macos,
    /// Windows native Win32/D3D12 target (`x86_64-pc-windows-msvc` / `aarch64-pc-windows-msvc`).
    Windows,
    /// Linux native Wayland/X11/Vulkan target (`x86_64-unknown-linux-gnu` / `aarch64-unknown-linux-gnu`).
    Linux,
    /// Interactive PTY Terminal UI target.
    Tui,
    /// Non-interactive static/pipe CLI terminal target.
    Cli,
    /// Google/Samsung Wear OS smartwatch target.
    Wearos,
    /// Apple watchOS smartwatch target.
    Watchos,
    /// Huawei HarmonyOS Watch wearable target.
    #[value(name = "harmony-wearable")]
    HarmonyWearable,
    /// Xiaomi HyperOS / Vela Watch wearable target.
    Vela,
    /// vivo BlueOS Watch smartwatch target (`blueos` / `vivo`).
    #[value(name = "vivo-watch", alias = "blueos", alias = "vivo")]
    VivoWatch,
    /// OPPO ColorOS Watch / Wear OS dual-engine smartwatch target.
    #[value(name = "oppo-watch", alias = "oppo")]
    OppoWatch,
    /// Garmin Connect IQ smartwatch target.
    #[value(name = "garmin")]
    Garmin,
    /// Amazfit Zepp OS smartwatch target.
    #[value(name = "zeppos", alias = "amazfit")]
    Zeppos,
    /// Generic smart wearable target building all supported smartwatch ecosystems.
    Wearable,
    /// HarmonyOS / OpenHarmony multi-form-factor native target (phone/tablet/pc/foldable/tv/car).
    Harmony,
    /// HarmonyOS PC / 2-in-1 desktop native target (`harmony-pc` / `harmony-2in1`).
    #[value(name = "harmony-pc", alias = "harmony-2in1")]
    HarmonyPc,
    /// WeChat Mini-Program target (`wx`).
    Wechat,
    /// Alipay Mini-Program target (`my`).
    Alipay,
    /// Douyin / ByteDance Mini-Program target (`tt`).
    Douyin,
    /// Baidu Smart Mini-Program target (`swan`).
    Baidu,
    /// QQ Mini-Program target (`qq`).
    Qq,
    /// Kuaishou Mini-Program target (`ks`).
    Kuaishou,
    /// JD Mini-Program target (`jd`).
    #[value(name = "jd", alias = "jingdong")]
    Jd,
    /// Xiaohongshu Mini-Program target (`xhs`).
    #[value(name = "xhs", alias = "xiaohongshu")]
    Xhs,
    /// DingTalk Mini-Program target (`dd`).
    #[value(name = "dingtalk", alias = "dd")]
    Dingtalk,
    /// Feishu / Lark Mini-Program target (`tt`).
    #[value(name = "feishu", alias = "lark")]
    Feishu,
    /// Taobao Mini-Program target (`my`).
    #[value(name = "taobao", alias = "tb")]
    Taobao,
    /// Meituan Mini-Program target (`mt`).
    #[value(name = "meituan", alias = "mt")]
    Meituan,
    /// HarmonyOS Atomic Service target (`atomic`).
    #[value(name = "harmony-atomic")]
    HarmonyAtomic,
    /// QuickApp Alliance / Huawei QuickApp unified target.
    Quickapp,
    /// QuickApp Alliance (`@system.*` OEM distribution) target.
    #[value(name = "quickapp-alliance")]
    QuickappAlliance,
    /// Huawei QuickApp (`@system.*` + `@service.*`) target.
    #[value(name = "quickapp-huawei")]
    QuickappHuawei,
    /// Target group expanding to `macos`, `windows`, and `linux`.
    Desktop,
    /// Target group expanding to `android`, `ios`, `ipad`, `ios-sim`, `ipad-sim`, and `harmony`.
    Mobile,
    /// Target group expanding to `macos`, `ios`, `ipad`, `ios-sim`, `ipad-sim`, and `watchos`.
    Apple,
    /// Target group expanding to `tui` and `cli`.
    Terminal,
    /// Target group expanding to `harmony`, `harmony-pc`, `harmony-wearable`, and `harmony-atomic`.
    #[value(name = "harmony-all")]
    HarmonyAll,
    /// Target group expanding to all 9 wearable targets.
    Wearables,
    /// Target group expanding to all 13 Mini-Program targets.
    Miniapps,
    /// Target group expanding to all 3 QuickApp targets.
    Quickapps,
    /// Current host native target.
    Native,
    /// Every supported production euv platform (36 targets).
    All,
}

/// Optional HarmonyOS / OpenHarmony device form factor selector for `euv build --target harmony`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum HarmonyFormFactorArg {
    /// HarmonyOS phone device profile.
    #[default]
    Phone,
    /// HarmonyOS tablet device profile.
    Tablet,
    /// HarmonyOS PC / 2-in-1 desktop device profile.
    Pc,
    /// HarmonyOS foldable display device profile.
    Foldable,
    /// HarmonyOS smart TV / Vision device profile.
    Tv,
    /// HarmonyOS automotive / cockpit device profile.
    Car,
    /// HarmonyOS smartwatch wearable device profile.
    Wearable,
}

/// CLI render pipeline mode selector.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum RenderArg {
    /// Automatically prefer hardware GPU with software fallback.
    Auto,
    /// Deterministic software CPU rasterizer.
    Software,
    /// Native GPU instanced pipeline.
    Hardware,
    /// Hybrid CPU vector + GPU texture compositor.
    Hybrid,
}

/// Target mode for the `euv dev` hot-reload and OTA development server.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum DevTargetArg {
    /// Build and live-reload all project Markdown documentation pages.
    Docs,
    /// Build and live-reload WebAssembly zero-JS bundles plus Dynamic WASM OTA feed.
    Web,
    /// Watch Rust sources, rebuild, hot-restart the native app, and serve Dynamic WASM OTA updates.
    Native,
    /// Watch Rust sources and relaunch interactive PTY Terminal UI builds.
    Tui,
    /// Watch Rust sources and rerun static/pipe CLI terminal builds.
    Cli,
    /// Watch Rust sources and rebuild HarmonyOS HAP bundles.
    Harmony,
    /// Watch Rust sources and rebuild wearable smartwatch bundles.
    Wearable,
    /// Watch Rust sources and rebuild Mini-Program bundles.
    Miniapp,
    /// Watch Rust sources and rebuild QuickApp bundles.
    Quickapp,
}

/// Project scaffolding template selector for `euv new --template`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum ProjectTemplateArg {
    /// Cross-platform native + Web Rust UI application (`src/main.rs` + `src/lib.rs` + `euv.toml`).
    #[default]
    App,
    /// WebAssembly zero-JS browser application (`cdylib` + `wasm-bindgen` entry + `euv.toml`).
    Web,
    /// Hot-updatable Dynamic WASM widget crate exporting `euv_abi_version` and `euv_render`.
    #[value(name = "dynamic-widget")]
    DynamicWidget,
    /// Multi-locale VuePress-style Markdown documentation site configured for `euv docs`.
    Docs,
}

/// Verification suite selector for `euv verify --suite`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, ValueEnum)]
pub enum VerifySuiteArg {
    /// Run all four verification suites (UI, interaction, performance, visual + 3D).
    #[default]
    All,
    /// Run UI consistency and 34-theme contrast checks only.
    Ui,
    /// Run interaction logic, scroll, WebView, portal, and 3D simulation checks only.
    Interaction,
    /// Run latency, TTFF, steady-state allocation, and idle settle checks only.
    Perf,
    /// Run HiDPI sharpness, contrast floor, 3D temporal anti-flicker, and SSIM/PSNR checks only.
    Visual,
    /// Run 3D boost, NPC traffic, and 3D temporal anti-flicker checks only.
    #[value(name = "3d")]
    ThreeD,
}

/// Shell type selector for `euv completions <shell>`.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
pub enum ShellKindArg {
    /// Bourne Again SHell completion script.
    Bash,
    /// Z shell completion function (`_euv`).
    Zsh,
    /// Friendly Interactive Shell completion rules.
    Fish,
    /// PowerShell `Register-ArgumentCompleter` script.
    #[value(name = "powershell", alias = "pwsh")]
    Powershell,
}

/// Hot-update granularity tier selector for `euv update` commands (`component`, `page`, or `app`).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum UpdateScopeArg {
    /// Partial component-level ABI v1 hot update targeting a named widget slot.
    #[default]
    #[value(name = "component", alias = "partial")]
    Component,
    /// Full page-level ABI v1 hot update targeting a route path.
    #[value(name = "page", alias = "route")]
    Page,
    /// Full-application ABI v2 guest `.wasm` hot update replacing the entire runtime shell.
    #[value(name = "app", alias = "global")]
    App,
}

/// Subcommands under `euv plugin` for scaffolding, validating, and listing third-party `euv` plugins.
#[derive(Clone, Debug, Eq, PartialEq, Subcommand)]
pub enum PluginAction {
    /// Scaffolds a new `euv-plugin.json` manifest in the target directory.
    Init {
        /// Human-readable plugin display name.
        name: String,
        /// Optional canonical plugin identifier (defaults to `com.euv.plugin.<slug>`).
        #[arg(long)]
        id: Option<String>,
        /// Target directory where `euv-plugin.json` will be written (defaults to current directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Minimum compatible `euv` host semantic version (defaults to `0.77.0`).
        #[arg(long, default_value = PLUGIN_DEFAULT_MIN_EUV_VERSION)]
        min_euv_version: String,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Validates an `euv-plugin.json` manifest against host SemVer and capability constraints.
    Validate {
        /// Path to `euv-plugin.json` or a plugin directory containing one (defaults to current directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Optional `euv` host version to validate against (defaults to current `euv-cli` version).
        #[arg(long)]
        host_version: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Discovers, validates, and lexicographically lists all `euv-plugin.json` manifests under a directory.
    List {
        /// Directory containing plugins (defaults to current directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Optional `euv` host version to validate against (defaults to current `euv-cli` version).
        #[arg(long)]
        host_version: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
}

/// Subcommands under `euv docs` for building or live-serving project Markdown documentation.
#[derive(Clone, Debug, Eq, PartialEq, Subcommand)]
pub enum DocsAction {
    /// Builds all Markdown files under a project or docs directory into a static or WASM site.
    Build {
        /// Shared source, output, title, base URL, and WASM build flags.
        #[command(flatten)]
        build: DocsBuildArgs,
    },
    /// Builds and serves Markdown documentation with live file-watching and SSE hot reload.
    Dev {
        /// Shared source, output, title, base URL, and WASM build flags.
        #[command(flatten)]
        build: DocsBuildArgs,
        /// Shared dev server bind, poll interval, and smoke-run flags.
        #[command(flatten)]
        server: ServerBindArgs,
    },
}

/// Subcommands under `euv update` for operating the Hyperlane HTTP + SSE dynamic update server and local store.
#[derive(Clone, Debug, Eq, PartialEq, Subcommand)]
pub enum UpdateAction {
    /// Starts the read-only Hyperlane HTTP + SSE dynamic update server backed by the local store directory.
    Serve {
        /// Local update store root directory (`staging/`, `blobs/`, `releases/`, `channels/`, `state/`).
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Host bind address.
        #[arg(long, default_value = DEFAULT_UPDATE_SERVER_HOST)]
        host: String,
        /// TCP listen port (`0` selects an ephemeral port).
        #[arg(long, default_value_t = DEFAULT_UPDATE_SERVER_PORT)]
        port: u16,
        /// Optional external reverse-proxy base URL (e.g. `https://ota.example.com/euv`).
        #[arg(long)]
        proxy_base: Option<String>,
        /// Optional default 3-tier update scope advertised and negotiated when clients omit `?scope=` (`component`, `page`, or `app`).
        #[arg(long, value_enum)]
        scope: Option<UpdateScopeArg>,
        /// SSE keep-alive heartbeat interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_UPDATE_HEARTBEAT_MS)]
        heartbeat_ms: u64,
        /// Background channel pointer watcher polling interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_UPDATE_WATCH_POLL_MS)]
        poll_ms: u64,
        /// Validate store layout and server bind readiness then exit immediately.
        #[arg(long, default_value_t = false)]
        once: bool,
        /// Print the structured server configuration without binding sockets.
        #[arg(long, default_value_t = false)]
        plan: bool,
    },
    /// Stages and SHA-256-verifies a release manifest and its blobs into `staging/<stage_id>/`.
    Stage {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long)]
        project: String,
        /// Release channel name (e.g. `prod`).
        #[arg(long)]
        channel: String,
        /// Unique stage identifier name.
        #[arg(long)]
        stage_id: String,
        /// Path to the draft JSON `ReleaseManifest` file.
        #[arg(long)]
        manifest: PathBuf,
        /// Directory containing built artifact blobs referenced by `manifest`.
        #[arg(long)]
        blobs_dir: PathBuf,
    },
    /// Atomically signs and publishes a staged release with a strictly monotonic sequence number.
    Publish {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long)]
        project: String,
        /// Release channel name.
        #[arg(long)]
        channel: String,
        /// Previously staged directory name under `staging/`.
        #[arg(long)]
        stage_id: String,
        /// Offline HMAC-SHA256 signing secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the offline signing secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
    },
    /// Signs a NEW monotonic release pointing back to a historical release's verified blobs (never replaying old manifests).
    Rollback {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long)]
        project: String,
        /// Release channel name.
        #[arg(long)]
        channel: String,
        /// Historical release sequence whose verified artifacts should be restored.
        #[arg(long)]
        to_release: u64,
        /// Offline HMAC-SHA256 signing secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the offline signing secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
    },
    /// Inspects active channel pointers, release counts, and content-addressed blob inventory in a local update store.
    Status {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Optional project filter.
        #[arg(long)]
        project: Option<String>,
        /// Optional channel filter.
        #[arg(long)]
        channel: Option<String>,
    },
    /// Builds, verifies, signs, and atomically publishes a live hot-update release from a `.json` UI spec, `.wasm` binary, or inline `--title` in one command.
    Push {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name.
        #[arg(long, default_value = DEFAULT_UPDATE_CHANNEL)]
        channel: String,
        /// Optional target route path to update (defaults to `"/dynamic-panel"` when neither `--route` nor `--slot` is specified).
        #[arg(long)]
        route: Option<String>,
        /// Optional component slot identifier to update (defaults to `"promo_banner"` when neither `--route` nor `--slot` is specified).
        #[arg(long)]
        slot: Option<String>,
        /// Optional explicit 3-tier update scope (`component`, `page`, or `app`; auto-detects ABI v1/v2 when omitted).
        #[arg(long, value_enum)]
        scope: Option<UpdateScopeArg>,
        /// Path to a JSON `DynamicNodeSpec` or compiled `.wasm` artifact file.
        #[arg(long)]
        file: Option<PathBuf>,
        /// Optional inline card title generating a ready-to-push declarative or WASM update.
        #[arg(long)]
        title: Option<String>,
        /// Optional body copy paired with `--title` for quick live OTA updates.
        #[arg(long)]
        body: Option<String>,
        /// Generate a genuine `.wasm` module binary when using `--title` instead of declarative JSON.
        #[arg(long, default_value_t = false)]
        wasm_widget: bool,
        /// Optional RGB hex accent color (e.g. `0x16A34A` or `16A34A`) when using `--title`.
        #[arg(long)]
        accent_hex: Option<String>,
        /// Offline HMAC-SHA256 signing secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the offline signing secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
    },
    /// Watches a `.json` UI spec or `.wasm` artifact file and automatically pushes signed live hot-update releases whenever it changes.
    Watch {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name.
        #[arg(long, default_value = DEFAULT_UPDATE_CHANNEL)]
        channel: String,
        /// Optional target route path to update.
        #[arg(long)]
        route: Option<String>,
        /// Optional component slot identifier to update.
        #[arg(long)]
        slot: Option<String>,
        /// Optional explicit 3-tier update scope (`component`, `page`, or `app`; auto-detects ABI v1/v2 when omitted).
        #[arg(long, value_enum)]
        scope: Option<UpdateScopeArg>,
        /// Watched `.json` UI spec or `.wasm` binary file path.
        #[arg(long)]
        file: PathBuf,
        /// File polling interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_UPDATE_WATCH_POLL_MS)]
        poll_ms: u64,
        /// Perform a single verified push then exit immediately.
        #[arg(long, default_value_t = false)]
        once: bool,
        /// Offline HMAC-SHA256 signing secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the offline signing secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
    },
    /// Initializes an atomic local OTA update store layout and optional project/channel config.
    Init {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Default logical project identifier.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Default release channel name.
        #[arg(long, default_value = DEFAULT_UPDATE_CHANNEL)]
        channel: String,
        /// Optional explicit signing key (otherwise generates a fresh random hex secret).
        #[arg(long)]
        signing_key: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Generates a cryptographically strong HMAC-SHA256 signing key hex string for OTA releases.
    Keygen {
        /// Number of random entropy bytes to generate (default `32` bytes = 64 hex chars).
        #[arg(long, default_value_t = DEFAULT_KEYGEN_BYTES)]
        bytes: usize,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Compiles a Rust dynamic widget crate to `wasm32-unknown-unknown`, validates ABI exports, and optionally pushes a live OTA release.
    Build {
        /// Optional Cargo package name to build.
        #[arg(short = 'p', long)]
        package: Option<String>,
        /// Optional path to the widget crate directory.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Destination file path for the verified `.wasm` widget binary.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Immediately sign and publish the compiled `.wasm` widget to `--store`.
        #[arg(long, default_value_t = false)]
        push: bool,
        /// Local update store root directory when `--push` is set.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier when `--push` is set.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name when `--push` is set.
        #[arg(long, default_value = DEFAULT_UPDATE_CHANNEL)]
        channel: String,
        /// Optional target route path when `--push` is set.
        #[arg(long)]
        route: Option<String>,
        /// Optional target slot identifier when `--push` is set.
        #[arg(long)]
        slot: Option<String>,
        /// Target 3-tier hot-update scope (`component`, `page`, or `app`; selects ABI v1 widget vs ABI v2 full-app validation).
        #[arg(long, value_enum, default_value_t = UpdateScopeArg::Component)]
        scope: UpdateScopeArg,
        /// Offline HMAC-SHA256 signing secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the offline signing secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
        /// Compile the dynamic widget crate with `--release`.
        #[arg(long, default_value_t = false)]
        release: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Runs a unified single-command Hyperlane OTA server + live file watcher printing localhost and LAN URLs.
    Dev {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Host bind address.
        #[arg(long, default_value = DEFAULT_UPDATE_SERVER_HOST)]
        host: String,
        /// TCP listen port (`0` selects an ephemeral port).
        #[arg(long, default_value_t = DEFAULT_UPDATE_SERVER_PORT)]
        port: u16,
        /// Optional external reverse-proxy base URL.
        #[arg(long)]
        proxy_base: Option<String>,
        /// Logical project identifier.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name.
        #[arg(long, default_value = DEFAULT_DEV_UPDATE_CHANNEL)]
        channel: String,
        /// Optional target route path.
        #[arg(long)]
        route: Option<String>,
        /// Optional component slot identifier.
        #[arg(long)]
        slot: Option<String>,
        /// Optional explicit 3-tier update scope (`component`, `page`, or `app`).
        #[arg(long, value_enum)]
        scope: Option<UpdateScopeArg>,
        /// Optional `.json` spec or `.wasm` artifact file watched for automatic live pushes.
        #[arg(long)]
        file: Option<PathBuf>,
        /// Watcher polling interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_UPDATE_WATCH_POLL_MS)]
        poll_ms: u64,
        /// SSE keep-alive heartbeat interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_UPDATE_HEARTBEAT_MS)]
        heartbeat_ms: u64,
        /// Offline HMAC-SHA256 signing secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the offline signing secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
        /// Validate startup and optional initial push then exit immediately.
        #[arg(long, default_value_t = false)]
        once: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Audits offline HMAC-SHA256 signatures, channel pointers, and SHA-256 integrity of every referenced blob in a store.
    Verify {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name.
        #[arg(long, default_value = DEFAULT_UPDATE_CHANNEL)]
        channel: String,
        /// Optional specific release sequence to verify (defaults to active release).
        #[arg(long)]
        release: Option<u64>,
        /// Offline HMAC-SHA256 verification secret (or provide `--signing-key-env`).
        #[arg(long)]
        signing_key: Option<String>,
        /// Environment variable name holding the verification secret.
        #[arg(long, default_value = ENV_UPDATE_SIGNING_KEY)]
        signing_key_env: String,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Compares two release sequences showing route, track, and content-addressed blob deltas.
    Diff {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Logical project identifier.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name.
        #[arg(long, default_value = DEFAULT_UPDATE_CHANNEL)]
        channel: String,
        /// Baseline historical release sequence number.
        #[arg(long)]
        from: u64,
        /// Target release sequence number to compare against `--from`.
        #[arg(long)]
        to: u64,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Garbage-collects unreferenced blobs and stale staging directories while preserving active and recent releases.
    Gc {
        /// Local update store root directory.
        #[arg(long, default_value = DEFAULT_UPDATE_STORE_DIR)]
        store: PathBuf,
        /// Number of most recent releases per channel to preserve.
        #[arg(long, default_value_t = DEFAULT_GC_KEEP)]
        keep: usize,
        /// Report reclaimable files and bytes without deleting anything.
        #[arg(long, default_value_t = false)]
        dry_run: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Emits and self-verifies a standalone `euv_render`-ABI dynamic `.wasm` hot-update artifact for GitHub Releases or OTA distribution.
    DynamicWasm {
        /// Destination `.wasm` file path (e.g. `dist/euv-agent-0.6.26-dynamic.wasm`).
        #[arg(long)]
        out: PathBuf,
        /// Human-readable release title embedded in the dynamic `.wasm` widget.
        #[arg(long)]
        title: String,
        /// Semantic release version string (e.g. `0.6.26` or `v0.6.26`) encoded into the module.
        #[arg(long)]
        version: String,
        /// Optional RGB hex accent color (e.g. `0x2563EB`, `#2563EB`, or `2563EB`).
        #[arg(long)]
        accent_hex: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Compiles and verifies a Full-App Dynamic WASM ABI v2 guest crate (`--features guest-wasm`), with optional `wasm-opt -Oz` and `.wasm.gz`.
    #[command(name = "build-guest")]
    BuildGuest {
        /// Optional Cargo package name to compile.
        #[arg(short = 'p', long)]
        package: Option<String>,
        /// Optional crate or workspace directory (defaults to current working directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Destination `.wasm` output path (defaults to `dist/guest/<crate>-guest.wasm`).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Optional pre-compiled `.wasm` input path to verify and optimize without invoking `cargo build`.
        #[arg(long)]
        input_wasm: Option<PathBuf>,
        /// Semantic application version string embedded in verification metadata.
        #[arg(long, default_value = DEFAULT_GUEST_BUILD_VERSION)]
        version: String,
        /// Target 3-tier update scope (`app` for Full-App Dynamic WASM ABI v2 guest bundles).
        #[arg(long, value_enum, default_value_t = UpdateScopeArg::App)]
        scope: UpdateScopeArg,
        /// Extra Cargo feature names passed alongside `guest-wasm`.
        #[arg(long)]
        features: Vec<String>,
        /// Keep crate default features instead of passing `--no-default-features`.
        #[arg(long, default_value_t = false)]
        default_features: bool,
        /// Build debug profile instead of `--release`.
        #[arg(long, default_value_t = false)]
        debug: bool,
        /// Skip optional binaryen `wasm-opt -Oz` optimization pass.
        #[arg(long, default_value_t = false)]
        skip_wasm_opt: bool,
        /// Emit a companion `.wasm.gz` gzip-compressed artifact alongside `.wasm`.
        #[arg(long, default_value_t = false)]
        gzip: bool,
        /// Print the planned build configuration and Cargo arguments as JSON without executing.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
}

/// Subcommands under `euv blender` for Blender 4.x/5.x inspection, export, baking, Live-Link sync, and add-on installation.
#[derive(Clone, Debug, Eq, PartialEq, Subcommand)]
pub enum BlenderAction {
    /// Checks local Blender binary, version (4.0+/5.1+), glTF 2.0 exporter, Live-Link add-on, and Blender Lab MCP reachability.
    Doctor {
        /// Optional explicit path to a Blender executable overriding `EUV_BLENDER_BIN` and `PATH`.
        #[arg(long)]
        blender_bin: Option<PathBuf>,
        /// Localhost TCP port probed for the official Blender Lab MCP bridge.
        #[arg(long, default_value_t = DEFAULT_BLENDER_MCP_PORT)]
        mcp_port: u16,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Inspects a `.blend`, `.glb`, `.gltf`, `.euv3d`, or `.obj` file natively in pure Rust with zero Blender installation required.
    Inspect {
        /// Path to the 3D asset file to inspect.
        file: PathBuf,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Imports a `.blend`, `.glb`, `.gltf`, or `.obj` asset into an output directory with optional `.euv3d` compilation.
    Import {
        /// Source `.blend`, `.glb`, `.gltf`, or `.obj` file path.
        input: PathBuf,
        /// Output directory receiving the imported asset, manifest, and optional `.euv3d` archive.
        #[arg(long)]
        out: PathBuf,
        /// Use headless Blender CLI export instead of the default pure-Rust `.blend` parser.
        #[arg(long, default_value_t = false)]
        use_blender_cli: bool,
        /// Optional explicit path to a Blender executable when `--use-blender-cli` is enabled.
        #[arg(long)]
        blender_bin: Option<PathBuf>,
        /// Also compile a 64-byte-aligned `.euv3d` package alongside the imported asset.
        #[arg(long, default_value_t = false)]
        bake: bool,
        /// Number of Garland-Heckbert QEM LOD levels when `--bake` is enabled (`1..=4`).
        #[arg(long, default_value_t = DEFAULT_BLENDER_BAKE_LODS)]
        lods: usize,
        /// Enable spatially clustered meshlets when `--bake` is enabled.
        #[arg(long, default_value_t = false)]
        meshlets: bool,
        /// Disable spatially clustered meshlets when `--bake` is enabled.
        #[arg(long, default_value_t = false)]
        no_meshlets: bool,
        /// Enable pre-baked SIMD BVH4 acceleration structures when `--bake` is enabled.
        #[arg(long, default_value_t = false)]
        bvh4: bool,
        /// Disable pre-baked SIMD BVH4 acceleration structures when `--bake` is enabled.
        #[arg(long, default_value_t = false)]
        no_bvh4: bool,
        /// Print the planned import/export steps as JSON without executing.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Compiles a `.blend`, `.glb`, `.gltf`, or `.obj` asset into a zero-copy 64-byte-aligned `.euv3d` package.
    Bake {
        /// Source `.blend`, `.glb`, `.gltf`, or `.obj` file path.
        input: PathBuf,
        /// Destination `.euv3d` output file path.
        #[arg(long)]
        out: PathBuf,
        /// Use headless Blender CLI export instead of the default pure-Rust `.blend` parser.
        #[arg(long, default_value_t = false)]
        use_blender_cli: bool,
        /// Optional explicit path to a Blender executable when `--use-blender-cli` is enabled.
        #[arg(long)]
        blender_bin: Option<PathBuf>,
        /// Number of Garland-Heckbert QEM LOD levels to bake (`1..=4`).
        #[arg(long, default_value_t = DEFAULT_BLENDER_BAKE_LODS)]
        lods: usize,
        /// Explicitly enable spatially clustered meshlets (enabled by default unless `--no-meshlets` is set).
        #[arg(long, default_value_t = false)]
        meshlets: bool,
        /// Disable spatially clustered meshlets.
        #[arg(long, default_value_t = false)]
        no_meshlets: bool,
        /// Explicitly enable pre-baked SIMD BVH4 trees (enabled by default unless `--no-bvh4` is set).
        #[arg(long, default_value_t = false)]
        bvh4: bool,
        /// Disable pre-baked SIMD BVH4 trees.
        #[arg(long, default_value_t = false)]
        no_bvh4: bool,
        /// Print the planned bake steps as JSON without executing.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Cooks a `.blend`, `.glb`, `.gltf`, `.obj`, or `.euv3d` asset into a quantized `.euv3d` v2 archive with 24B vertices, 64-triangle meshlets with normal cones, QEM LODs, BVH4, and mip-tail-first textures.
    Cook {
        /// Source `.blend`, `.glb`, `.gltf`, `.obj`, or `.euv3d` file path.
        input: PathBuf,
        /// Destination `.euv3d` v2 output file path.
        #[arg(long, alias = "out")]
        output: PathBuf,
        /// Use headless Blender CLI export instead of the default pure-Rust `.blend` parser.
        #[arg(long, default_value_t = false)]
        use_blender_cli: bool,
        /// Optional explicit path to a Blender executable when `--use-blender-cli` is enabled.
        #[arg(long)]
        blender_bin: Option<PathBuf>,
        /// Number of Garland-Heckbert QEM LOD levels to cook (`1..=4`).
        #[arg(long, default_value_t = DEFAULT_BLENDER_BAKE_LODS)]
        lods: usize,
        /// Explicitly enable quantized 64-triangle meshlets (enabled by default unless `--no-meshlets` is set).
        #[arg(long, default_value_t = false)]
        meshlets: bool,
        /// Disable quantized meshlets.
        #[arg(long, default_value_t = false)]
        no_meshlets: bool,
        /// Explicitly enable pre-baked SIMD BVH4 trees (enabled by default unless `--no-bvh4` is set).
        #[arg(long, default_value_t = false)]
        bvh4: bool,
        /// Disable pre-baked SIMD BVH4 trees.
        #[arg(long, default_value_t = false)]
        no_bvh4: bool,
        /// Print the planned cook steps as JSON without executing.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Packs one or more 3D assets (`.blend`, `.glb`, `.gltf`, `.obj`, `.euv3d`) or raw files into a 64-byte-aligned `.euvpak` bundle with contiguous mip-tail superblock promotion.
    Pack {
        /// One or more source asset file paths to bundle into `.euvpak`.
        #[arg(required = true, num_args = 1..)]
        inputs: Vec<PathBuf>,
        /// Destination `.euvpak` bundle output file path.
        #[arg(long, alias = "out")]
        output: PathBuf,
        /// Use headless Blender CLI export instead of the default pure-Rust `.blend` parser.
        #[arg(long, default_value_t = false)]
        use_blender_cli: bool,
        /// Optional explicit path to a Blender executable when `--use-blender-cli` is enabled.
        #[arg(long)]
        blender_bin: Option<PathBuf>,
        /// Number of Garland-Heckbert QEM LOD levels when cooking 3D scenes (`1..=4`).
        #[arg(long, default_value_t = DEFAULT_BLENDER_BAKE_LODS)]
        lods: usize,
        /// Request payload compression inside `.euvpak` archive entries.
        #[arg(long, default_value_t = false)]
        compress: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Watches a 3D source file or directory, auto-baking `.euv3d` updates and streaming Live-Link SSE events.
    Watch {
        /// Source `.blend`, `.glb`, `.gltf`, `.obj` file or directory to watch.
        path: PathBuf,
        /// Output directory receiving compiled `.euv3d` artifacts.
        #[arg(long)]
        out: PathBuf,
        /// Host bind interface for the embedded Live-Link HTTP/SSE server.
        #[arg(long, default_value = DEFAULT_BLENDER_SYNC_HOST)]
        host: String,
        /// TCP port for the embedded Live-Link HTTP/SSE server (`0` selects an ephemeral port).
        #[arg(long, default_value_t = DEFAULT_BLENDER_SYNC_PORT)]
        port: u16,
        /// Use headless Blender CLI export instead of the default pure-Rust `.blend` parser.
        #[arg(long, default_value_t = false)]
        use_blender_cli: bool,
        /// Optional explicit path to a Blender executable when `--use-blender-cli` is enabled.
        #[arg(long)]
        blender_bin: Option<PathBuf>,
        /// Watcher polling interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_BLENDER_WATCH_POLL_MS)]
        poll_ms: u64,
        /// Number of Garland-Heckbert QEM LOD levels (`1..=4`).
        #[arg(long, default_value_t = DEFAULT_BLENDER_BAKE_LODS)]
        lods: usize,
        /// Execute one bake and Live-Link readiness check then exit immediately.
        #[arg(long, default_value_t = false)]
        once: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Runs the Hyperlane HTTP+SSE Live-Link daemon receiving fast JSON deltas and selective `.glb` hot-swaps.
    LiveSync {
        /// Host bind interface.
        #[arg(long, default_value = DEFAULT_BLENDER_SYNC_HOST)]
        host: String,
        /// TCP listen port (default `9877`, avoiding Blender Lab MCP port `9876`; `0` selects an ephemeral port).
        #[arg(long, default_value_t = DEFAULT_BLENDER_SYNC_PORT)]
        port: u16,
        /// Optional directory mirroring uploaded `.glb` / `.euv3d` assets to disk.
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// SSE keep-alive heartbeat interval in milliseconds.
        #[arg(long, default_value_t = DEFAULT_BLENDER_HEARTBEAT_MS)]
        heartbeat_ms: u64,
        /// Validate listener startup and exit immediately.
        #[arg(long, default_value_t = false)]
        once: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Installs or prints the production Blender 4.x/5.x `euv_live_link.py` Live-Link add-on.
    AddonInstall {
        /// Explicit output file or directory path for `euv_live_link.py`.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Print raw `euv_live_link.py` Python source directly to stdout without writing to disk.
        #[arg(long, default_value_t = false)]
        print: bool,
        /// Emit machine-readable JSON installation metadata (ignored when `--print` is set).
        #[arg(long, default_value_t = false)]
        json: bool,
    },
}

/// Top-level `euv` CLI subcommands.
#[derive(Clone, Debug, Eq, PartialEq, Subcommand)]
pub enum Commands {
    /// Runs an euv application for a target platform and render mode, with optional `--watch` hot reload.
    Run {
        /// Target platform to launch.
        #[arg(long, value_enum, default_value_t = TargetArg::Native)]
        target: TargetArg,
        /// Optional HarmonyOS form factor (`phone`, `tablet`, `pc`, `foldable`, `tv`, `car`, `wearable`).
        #[arg(long, value_enum, default_value_t = HarmonyFormFactorArg::Phone)]
        form_factor: HarmonyFormFactorArg,
        /// Rendering pipeline mode.
        #[arg(long, value_enum, default_value_t = RenderArg::Auto)]
        render: RenderArg,
        /// Build and run in release mode.
        #[arg(long, default_value_t = false)]
        release: bool,
        /// Optional Cargo package name to run.
        #[arg(short = 'p', long)]
        package: Option<String>,
        /// Enable file-watching hot reload and live OTA update serving.
        #[arg(short = 'w', long, default_value_t = false)]
        watch: bool,
        /// HTTP hot-reload/OTA port when `--watch` is enabled.
        #[arg(long, default_value_t = 8080)]
        port: u16,
        /// Print the execution plan without spawning Cargo.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Stream child process output directly to the terminal (defaults to `true` for interactive/TTY ergonomics).
        #[arg(long, default_value_t = true, num_args = 0..=1, default_missing_value = "true")]
        stream: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Starts the hot-reload and Dynamic WASM OTA development server for Web, Native, Docs, Terminal, Harmony, Wearable, MiniApp, or QuickApp.
    Dev {
        /// Development pipeline target (`web`, `native`, `docs`, `tui`, `cli`, `harmony`, `wearable`, `miniapp`, `quickapp`).
        #[arg(long, value_enum, default_value_t = DevTargetArg::Web)]
        target: DevTargetArg,
        /// Rendering pipeline mode default.
        #[arg(long, value_enum, default_value_t = RenderArg::Auto)]
        render: RenderArg,
        /// Build and serve in release mode when rebuilding Web or Native targets.
        #[arg(long, default_value_t = false)]
        release: bool,
        /// Optional project root directory to watch (defaults to current directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Optional output directory for built bundles.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Optional site brand title override for docs dev mode.
        #[arg(long)]
        title: Option<String>,
        /// Optional URL base prefix override for docs dev mode (for example `/docs`).
        #[arg(long)]
        base: Option<String>,
        /// Enable multi-locale WebAssembly bundling for `--target docs`.
        #[arg(long, default_value_t = false)]
        wasm: bool,
        /// Force static HTML output for `--target docs` even when multi-locale frontmatter or `euv.toml` enables WASM.
        #[arg(long, default_value_t = false)]
        static_html: bool,
        /// Optional single-locale filter (`dir`, `prefix`, `lang`, or `label`) for WASM docs dev builds.
        #[arg(long)]
        locale: Option<String>,
        /// Optional Cargo package name to rebuild on changes.
        #[arg(short = 'p', long)]
        package: Option<String>,
        /// Shared dev server bind, poll interval, and smoke-run flags.
        #[command(flatten)]
        server: ServerBindArgs,
        /// Enable live Dynamic WASM OTA manifest + `.wasm` hot-update endpoint (`--ota=false` disables).
        #[arg(long, default_value_t = true, num_args = 0..=1, default_missing_value = "true")]
        ota: bool,
        /// Enable sub-second hot-OTA widget/spec live swapping without restarting the host app.
        #[arg(long, default_value_t = false)]
        hot_ota: bool,
        /// Watch a dynamic widget crate or declarative JSON spec path for automatic v1 OTA hot pushes.
        #[arg(long)]
        watch_ota: Option<PathBuf>,
        /// Emit `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` headers for SharedArrayBuffer / WASM threads.
        #[arg(long, default_value_t = false)]
        coop_coep: bool,
        /// Logical project identifier used by the embedded v1 OTA server.
        #[arg(long, default_value = DEFAULT_UPDATE_PROJECT)]
        project: String,
        /// Release channel name used by the embedded v1 OTA server.
        #[arg(long, default_value = DEFAULT_DEV_UPDATE_CHANNEL)]
        channel: String,
        /// Optional HMAC-SHA256 signing secret for the embedded v1 OTA server.
        #[arg(long)]
        signing_key: Option<String>,
        /// File watcher debounce interval in milliseconds before starting a rebuild.
        #[arg(long, default_value_t = DEFAULT_DEV_DEBOUNCE_MS)]
        debounce_ms: u64,
        /// Print the structured dev server plan without spawning processes.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Manages the Hyperlane HTTP + SSE dynamic update server, atomic local release store, and standalone dynamic `.wasm` artifact generation (`serve`, `stage`, `publish`, `rollback`, `status`, `push`, `watch`, `init`, `keygen`, `build`, `dev`, `verify`, `diff`, `gc`, `dynamic-wasm`).
    Update {
        /// Dynamic update server or store management subcommand.
        #[command(subcommand)]
        action: UpdateAction,
    },
    /// Builds or live-serves a static or multi-locale WASM documentation site from project `.md` files.
    Docs {
        /// Optional `build` or `dev` subcommand (defaults to building all project `.md` files).
        #[command(subcommand)]
        action: Option<DocsAction>,
        /// Shared source, output, title, base URL, and WASM flags.
        #[command(flatten)]
        build: DocsBuildArgs,
        /// Enable live watch and SSE hot-reload dev server directly from `euv docs --watch`.
        #[arg(short = 'w', long, default_value_t = false)]
        watch: bool,
        /// Shared dev server bind, poll interval, and smoke-run flags when `--watch` is active.
        #[command(flatten)]
        server: ServerBindArgs,
    },
    /// Builds native, mobile, simulator, terminal, wearable, HarmonyOS, Mini-Program, QuickApp, or Web bundles for one, multiple, or all targets.
    Build {
        /// Target platform(s) or group(s) (repeatable and comma-separated, e.g. `--target web,android,macos`).
        #[arg(long, value_enum, value_delimiter = ',', action = ArgAction::Append)]
        target: Vec<TargetArg>,
        /// Shorthand for `--target all` across every supported production platform.
        #[arg(long, default_value_t = false)]
        all: bool,
        /// Print the target readiness table for the current host and exit without building.
        #[arg(long, default_value_t = false)]
        list_targets: bool,
        /// Optional Cargo package name to build.
        #[arg(short = 'p', long)]
        package: Option<String>,
        /// Optional output directory for packaged artifacts.
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// Optional exact output file path (e.g. APK path for single-file artifacts).
        #[arg(long)]
        out_file: Option<PathBuf>,
        /// Optional archive file path (`.tar.gz` or `.zip`) packing the staged output directory.
        #[arg(long)]
        archive: Option<PathBuf>,
        /// Optional native PC installer output path (`.dmg` on macOS, `-setup.exe` on Windows, `.deb` on Linux).
        #[arg(long)]
        installer: Option<PathBuf>,
        /// Skip native desktop installer generation (`.dmg`, `-setup.exe`, `.deb`) and emit raw staged binaries only.
        #[arg(long, default_value_t = false)]
        no_installer: bool,
        /// Optional explicit Rust target triple override for desktop cross-builds (e.g. `x86_64-apple-darwin`, `aarch64-pc-windows-msvc`).
        #[arg(long)]
        rust_target: Option<String>,
        /// Optional human-readable desktop application display name used in installers (e.g. `Euv Showcase`, `Euv Agent`).
        #[arg(long)]
        app_name: Option<String>,
        /// Optional reverse-DNS bundle/application identifier used in desktop installers (e.g. `dev.euv.showcase`).
        #[arg(long)]
        bundle_id: Option<String>,
        /// Optional asset URL base prefix for Web bundles (e.g. `./` or `/euv/`).
        #[arg(long)]
        base: Option<String>,
        /// Skip targets whose required host OS or SDK toolchain is unavailable instead of aborting.
        #[arg(long, default_value_t = false)]
        skip_unavailable: bool,
        /// Execute independent target builds in parallel across worker threads.
        #[arg(long, default_value_t = false)]
        parallel: bool,
        /// Maximum concurrent target build jobs when `--parallel` is active.
        #[arg(short = 'j', long)]
        jobs: Option<usize>,
        /// Emit a deterministic SHA-256 `euv-release.json` artifact inventory after building.
        #[arg(long, default_value_t = false)]
        manifest: bool,
        /// Verify generated bundle integrity, SHA-256 manifest, zero-JS rules, and release AI-schema stripping.
        #[arg(long, default_value_t = false)]
        verify: bool,
        /// Emit raw `.wasm` + icons + `build-plan.json` without running `wasm-bindgen-cli`.
        #[arg(long, default_value_t = false)]
        raw_wasm: bool,
        /// Skip optional binaryen `wasm-opt` size optimization on Web builds.
        #[arg(long, default_value_t = false)]
        skip_wasm_opt: bool,
        /// Opt into WebAssembly `+simd128` codegen on Web builds (disabled by default for older mobile browsers).
        #[arg(long, default_value_t = false)]
        simd128: bool,
        /// Build all compiled theme variants (`default` + `theme-*` features) for Web targets.
        #[arg(long, default_value_t = false)]
        theme_variants: bool,
        /// Skip automatic simulator/emulator launch after mobile builds.
        #[arg(long, default_value_t = false)]
        no_launch: bool,
        /// Install the built mobile/wearable/Harmony bundle onto a connected device or emulator.
        #[arg(long, default_value_t = false)]
        install: bool,
        /// Run a headless smoke verification (`--headless --software`) after building native binaries.
        #[arg(long, default_value_t = false)]
        smoke: bool,
        /// Include the `euv` CLI binary alongside the app binary in desktop bundles.
        #[arg(long, default_value_t = false)]
        include_cli: bool,
        /// Expected Cargo package version for release builds; overrides the default in debug builds.
        #[arg(long)]
        version: Option<String>,
        /// Target native ABIs (repeatable/comma-separated, e.g. `--abi arm64-v8a,x86_64`).
        #[arg(long, value_delimiter = ',', action = ArgAction::Append)]
        abi: Vec<String>,
        /// Additional Cargo feature flags to enable (repeatable/comma-separated).
        #[arg(long, value_delimiter = ',', action = ArgAction::Append)]
        features: Vec<String>,
        /// Optional device or simulator identifier for `--install` or launch steps.
        #[arg(long)]
        device: Option<String>,
        /// Optional custom PNG icon source path replacing the default euv brand mark.
        #[arg(long)]
        icon: Option<PathBuf>,
        /// Optional HarmonyOS device form factor (`phone`, `tablet`, `pc`, `foldable`, `tv`, `car`, `wearable`).
        #[arg(long, value_enum, default_value_t = HarmonyFormFactorArg::Phone)]
        form_factor: HarmonyFormFactorArg,
        /// Rendering pipeline mode override (defaults to `hardware` on Apple mobile/watch targets and `auto` elsewhere).
        #[arg(long, value_enum)]
        render: Option<RenderArg>,
        /// Enable release optimization profile.
        #[arg(long, default_value_t = false)]
        release: bool,
        /// Print structured JSON build plans without executing.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Checks Rust compilation across one, multiple, or all cross-platform targets.
    Check {
        /// Check all supported platform targets in sequence.
        #[arg(long, default_value_t = false)]
        all_targets: bool,
        /// Target platform(s) or group(s) to check (repeatable and comma-separated).
        #[arg(long, value_enum, value_delimiter = ',', action = ArgAction::Append)]
        target: Vec<TargetArg>,
        /// Treat Rust compiler warnings as errors (`RUSTFLAGS="-D warnings"`).
        #[arg(long, default_value_t = false)]
        deny_warnings: bool,
        /// Optional Cargo package name(s) to check (repeatable and comma-separated).
        #[arg(short = 'p', long, value_delimiter = ',', action = ArgAction::Append)]
        package: Vec<String>,
        /// Print the planned commands without running Cargo.
        #[arg(long, default_value_t = false)]
        plan: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Runs unified `crate-cli` text/Rust formatting first, then normalizes indentation inside all `euv` macro blocks (`view!`, `style!`, etc.).
    Fmt {
        /// Verify formatting without modifying files.
        #[arg(long, default_value_t = false)]
        check: bool,
        /// Optional root directory or file path (defaults to current directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Format only `euv` procedural macro bodies without invoking `crate-cli` or `cargo fmt`.
        #[arg(long, default_value_t = false)]
        macros_only: bool,
    },
    /// Inspects installed Rust targets, SDKs, and cross-platform tooling readiness.
    Doctor {
        /// Automatically install missing `rustup` targets applicable to this host OS.
        #[arg(long, default_value_t = false)]
        fix: bool,
        /// Display the expanded per-target readiness matrix and install hints.
        #[arg(long, default_value_t = false)]
        targets: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Scaffolds a new cross-platform euv native project using keyless `style!` and `view!`.
    New {
        /// Name of the new project directory and crate.
        name: String,
        /// Optional parent directory (defaults to current working directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Project template preset (`app`, `web`, `dynamic-widget`, `docs`).
        #[arg(long, value_enum, default_value_t = ProjectTemplateArg::App)]
        template: ProjectTemplateArg,
        /// Optional reverse-DNS mobile/desktop bundle identifier (e.g. `com.example.myapp`).
        #[arg(long)]
        bundle_id: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Displays the per-target buildability matrix and required SDKs for the current host.
    Targets {
        /// Optional target or group filter(s) (repeatable and comma-separated).
        #[arg(long, value_enum, value_delimiter = ',', action = ArgAction::Append)]
        target: Vec<TargetArg>,
        /// Show only targets that are ready to build on the current host.
        #[arg(long, default_value_t = false)]
        ready_only: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Cleans generated bundles (`dist/`), mobile host caches, icon caches, and stale OTA staging directories.
    Clean {
        /// Also invoke `cargo clean` for the current workspace or project.
        #[arg(long, default_value_t = false)]
        all: bool,
        /// Optional project root directory (defaults to current working directory).
        #[arg(long)]
        path: Option<PathBuf>,
        /// Preview directories and bytes to reclaim without deleting files.
        #[arg(long, default_value_t = false)]
        dry_run: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Generates shell tab-completion scripts (`bash`, `zsh`, `fish`, `powershell`) for all `euv` subcommands and targets.
    Completions {
        /// Target shell dialect.
        #[arg(value_enum)]
        shell: ShellKindArg,
    },
    /// Queries a live `DevAutomationBridge` for AI Schema / layout anomalies or audits a local `dist/` artifact directory.
    Inspect {
        /// Live `DevAutomationBridge` base HTTP URL.
        #[arg(long, default_value = DEFAULT_INSPECT_URL)]
        url: String,
        /// Local build output directory to audit (`euv-release.json`, SHA-256 integrity, zero-JS check, sizes).
        #[arg(long)]
        dist: Option<PathBuf>,
        /// Focus output on layout anomalies returned by the live automation bridge.
        #[arg(long, default_value_t = false)]
        anomalies: bool,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Manages Blender 4.x/5.x asset inspection, headless glTF import, `.euv3d` baking, Live-Link SSE sync, and add-on installation.
    Blender {
        /// Blender toolchain subcommand to run.
        #[command(subcommand)]
        action: BlenderAction,
    },
    /// Executes the deterministic EuvVerifyProtocol v1 QA suite (UI, interaction, perf, visual, 3D) against versioned baselines.
    Verify {
        /// Verification suite selector (`all`, `ui`, `interaction`, `perf`, `visual`, `3d`).
        #[arg(long, value_enum, default_value_t = VerifySuiteArg::All)]
        suite: VerifySuiteArg,
        /// Optional path to a versioned `euv-verify-baseline/v1` JSON baseline file.
        #[arg(long)]
        baseline: Option<PathBuf>,
        /// Optional live `DevAutomationBridge` HTTP base URL (e.g. `http://127.0.0.1:4174`).
        #[arg(long)]
        live_url: Option<String>,
        /// Optional output file path where pretty `VerifyProtocolReportV1` JSON will be written.
        #[arg(long)]
        json_out: Option<PathBuf>,
        /// Optional previous-round `VerifyProtocolReportV1` JSON file for hard observable metric comparison.
        #[arg(long)]
        compare: Option<PathBuf>,
        /// Sweep all 7 canonical responsive viewports under strict zero-warning auditing.
        #[arg(long, default_value_t = false)]
        viewports: bool,
        /// Stop executing remaining suites immediately on the first suite failure.
        #[arg(long, default_value_t = false)]
        fail_fast: bool,
        /// Emit raw `VerifyProtocolReportV1` JSON to stdout instead of the tabular summary.
        #[arg(long, default_value_t = false)]
        json: bool,
        /// Fetch rich live AI diagnostics from `GET /ai/diagnostics` on `--live-url`.
        #[arg(long, default_value_t = false)]
        diagnostics: bool,
        /// Forward a raw JSON `AiSchemaRequest` payload to `POST /ai/query` on `--live-url`.
        #[arg(long)]
        query: Option<String>,
    },
    /// Manages third-party `euv` plugin manifests (`init`, `validate`, `list`).
    Plugin {
        /// Plugin management subcommand to run.
        #[command(subcommand)]
        action: PluginAction,
    },
    /// Compares performance benchmark snapshots against a baseline JSON with a hard regression gate.
    Bench {
        /// Path to the current benchmark or `VerifyProtocolReportV1` JSON snapshot.
        #[arg(long)]
        current: PathBuf,
        /// Path to the baseline benchmark or `VerifyProtocolReportV1` JSON snapshot to compare against.
        #[arg(long)]
        compare: PathBuf,
        /// Maximum permitted regression percentage before exiting with an error.
        #[arg(long, default_value_t = BENCH_DEFAULT_MAX_REGRESSION_PCT)]
        max_regression_pct: u32,
        /// Emit machine-readable JSON output.
        #[arg(long, default_value_t = false)]
        json: bool,
    },
}
