use super::*;

/// Result summary emitted after generating a static documentation bundle.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct GeneratedSiteReport {
    /// Total HTML pages written.
    #[get(type(copy))]
    pub(crate) page_count: usize,
    /// UTC RFC-3339 build timestamp.
    pub(crate) generated_at: String,
    /// Path to the generated JSON search index.
    pub(crate) index_path: String,
}

/// Configuration controlling static documentation site generation and optional dev live-reload.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DocsBuildOptions {
    /// Optional explicit site brand title overriding frontmatter and directory heuristics.
    pub(crate) title: Option<String>,
    /// Optional URL base prefix (for example `""` or `"/docs"`).
    pub(crate) base_url: String,
    /// Optional SSE live-reload endpoint injected in dev mode (for example `Some("/__euv_hmr")`).
    pub(crate) hmr_endpoint: Option<String>,
    /// Optional source root directory whose static assets are copied into the build output.
    pub(crate) assets_root: Option<PathBuf>,
    /// When `true`, writes both `<route>/index.html` and `<route>.html` for universal static hosting.
    /// When `false`, emits `.html` links that match the generated files exactly.
    #[get(type(copy))]
    pub(crate) clean_urls: bool,
}

/// Pre-escaped sidebar navigation link metadata shared across all rendered pages.
#[derive(Clone, Debug, Getter)]
pub(crate) struct SidebarNavEntry<'a> {
    /// Canonical page route used to mark the active link.
    #[get(pub(crate), type(copy))]
    pub(crate) route: &'a str,
    /// Section category label used to compute headers dynamically on filtered slices.
    #[get(pub(crate), type(copy))]
    pub(crate) section: &'a str,
    /// Pre-escaped link suffix (`"<href>\"><title></a>"`) appended after the open anchor prefix.
    #[get(pub(crate))]
    pub(crate) link_tail_html: String,
}

/// Shared immutable context passed into page HTML generation to keep helper signatures compact.
#[derive(Clone, Copy, Debug, Getter)]
pub(crate) struct PageRenderContext<'a> {
    /// Parent documentation site containing navigation metadata.
    #[get(pub(crate), type(copy))]
    pub(crate) site: &'a DocSite,
    /// Pre-sorted and pre-escaped sidebar navigation entries shared across all pages.
    #[get(pub(crate), type(copy))]
    pub(crate) sidebar_entries: &'a [SidebarNavEntry<'a>],
    /// Precomputed recursive directory catalog tree shared across all pages.
    #[get(pub(crate), type(copy))]
    pub(crate) catalog_tree: &'a [DocCatalogNode],
    /// Effective normalized or depth-aware base URL prefix for the active page.
    #[get(pub(crate), type(copy))]
    pub(crate) effective_base: &'a str,
    /// Pre-escaped site title string.
    #[get(pub(crate), type(copy))]
    pub(crate) site_title_escaped: &'a str,
    /// Pre-escaped root home href attribute string.
    #[get(pub(crate), type(copy))]
    pub(crate) home_href_escaped: &'a str,
    /// Pre-escaped full directory href attribute string.
    #[get(pub(crate), type(copy))]
    pub(crate) directory_href_escaped: &'a str,
    /// Pre-escaped RFC-3339 build timestamp string.
    #[get(pub(crate), type(copy))]
    pub(crate) generated_at_escaped: &'a str,
    /// JSON-serialized base URL prefix injected into the search script.
    #[get(pub(crate), type(copy))]
    pub(crate) base_json: &'a str,
    /// Previous page in canonical sidebar reading order.
    #[get(pub(crate), type(copy))]
    pub(crate) prev_page: Option<&'a DocPage>,
    /// Next page in canonical sidebar reading order.
    #[get(pub(crate), type(copy))]
    pub(crate) next_page: Option<&'a DocPage>,
    /// Script-safe compact JSON search index payload.
    #[get(pub(crate), type(copy))]
    pub(crate) search_json_compact: &'a str,
    /// Active documentation build options.
    #[get(pub(crate), type(copy))]
    pub(crate) options: &'a DocsBuildOptions,
}

/// Mutable state threaded through Markdown chunk rendering for a single page.
pub(crate) struct MarkdownRenderState<'a> {
    /// Current documentation page being rendered.
    pub(crate) page: &'a DocPage,
    /// Normalized base URL prefix without trailing slash.
    pub(crate) base: &'a str,
    /// Whether generated links use clean directory URLs.
    pub(crate) clean_urls: bool,
    /// Per-page heading anchor slug counter for deduplication.
    pub(crate) seen_slugs: BTreeMap<String, usize>,
    /// Whether the leading H1 matching `page.title` has already been skipped.
    pub(crate) skipped_title_h1: bool,
    /// Per-page counter suffixing inline SVG marker definitions to prevent DOM ID collisions.
    pub(crate) diagram_counter: usize,
    /// Destination HTML buffer.
    pub(crate) out: &'a mut String,
}
