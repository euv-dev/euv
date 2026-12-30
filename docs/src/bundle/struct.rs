use super::*;

/// Parsed CLI options for building a static HTML or multi-locale WASM documentation site.
#[derive(Clone, Debug, Eq, Getter, PartialEq)]
pub struct DocsCliBuildArgs {
    /// Documentation Markdown source directory.
    pub(crate) src_dir: PathBuf,
    /// Destination output directory.
    pub(crate) out_dir: PathBuf,
    /// Optional explicit site title override.
    pub(crate) title: Option<String>,
    /// Optional URL base prefix for static HTML generation.
    pub(crate) base_url: String,
    /// Optional single-locale filter for multi-locale WASM builds.
    pub(crate) locale_filter: Option<String>,
    /// When `true`, builds WASM bundles with `--release`; otherwise `--dev`.
    #[get(type(copy))]
    pub(crate) release_mode: bool,
    /// When `true`, forces static HTML generation even if `locales:` is declared.
    #[get(type(copy))]
    pub(crate) force_static_html: bool,
}

/// Parsed CLI options for launching the native documentation viewer.
#[derive(Clone, Debug, Eq, Getter, PartialEq)]
pub struct DocsCliViewArgs {
    /// Documentation Markdown source directory.
    pub(crate) src_dir: PathBuf,
    /// Optional explicit site title override.
    pub(crate) title: Option<String>,
    /// When `true`, runs a single headless smoke render and exits.
    #[get(type(copy))]
    pub(crate) headless: bool,
    /// When `true`, runs an interactive native viewer window event loop.
    #[get(type(copy))]
    pub(crate) interactive: bool,
}
