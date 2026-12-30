use super::*;

/// Root CLI parser for the `euv` cross-platform native toolchain.
#[derive(Clone, Debug, Eq, Getter, Parser, PartialEq)]
#[command(
    name = "euv",
    version,
    about = "Cross-platform native Rust UI CLI for euv"
)]
pub struct Cli {
    /// Selected subcommand to execute.
    #[command(subcommand)]
    pub(crate) command: Commands,
}

/// Shared documentation source, output, title, base URL, and WASM site build arguments.
#[derive(Args, Clone, Debug, Eq, Getter, PartialEq)]
pub struct DocsBuildArgs {
    /// Optional source project or Markdown directory (defaults to `euv.toml` `[docs].src` or current working directory).
    pub(crate) src: Option<PathBuf>,
    /// Output directory for generated HTML, search index, sitemap, and assets (defaults to `euv.toml` `[docs].out` or `dist/docs`).
    #[arg(long)]
    pub(crate) out: Option<PathBuf>,
    /// Optional site brand title overriding `euv.toml`, frontmatter, and folder name.
    #[arg(long)]
    pub(crate) title: Option<String>,
    /// Optional URL base prefix (for example `/docs`; defaults to `euv.toml` `[docs].base` or empty).
    #[arg(long)]
    pub(crate) base: Option<String>,
    /// Build a zero-JS multi-locale WebAssembly documentation site via `euv-docs`.
    #[arg(long, default_value_t = false)]
    #[get(type(copy))]
    pub(crate) wasm: bool,
    /// Force static HTML site output even when multi-locale frontmatter is detected.
    #[arg(long, default_value_t = false)]
    #[get(type(copy))]
    pub(crate) static_html: bool,
    /// Optional single-locale filter (`dir`, `prefix`, `lang`, or `label`) for WASM docs builds.
    #[arg(long)]
    pub(crate) locale: Option<String>,
    /// Compile WASM documentation bundles with the optimized release profile.
    #[arg(long, default_value_t = false)]
    #[get(type(copy))]
    pub(crate) release: bool,
}

/// Shared local HTTP dev server bind, watcher poll interval, and smoke-run arguments.
#[derive(Args, Clone, Debug, Eq, Getter, PartialEq)]
pub struct ServerBindArgs {
    /// Host bind interface (defaults to `127.0.0.1`).
    #[arg(long)]
    pub(crate) host: Option<String>,
    /// HTTP dev and SSE HMR server port (`0` selects an ephemeral port; defaults to `8080`).
    #[arg(long)]
    #[get(type(copy))]
    pub(crate) port: Option<u16>,
    /// File watcher polling interval in milliseconds (defaults to `250`).
    #[arg(long)]
    #[get(type(copy))]
    pub(crate) poll_ms: Option<u64>,
    /// Run initial build and server readiness check then exit immediately.
    #[arg(long, default_value_t = false)]
    #[get(type(copy))]
    pub(crate) once: bool,
}
