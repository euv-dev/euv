/// Default title assigned when a document omits frontmatter title.
pub const DEFAULT_DOC_TITLE: &str = "Untitled Document";
/// Default site title for generated documentation bundles.
pub const DOCS_SITE_TITLE: &str = "Euv Documentation";
/// Default site tagline displayed on the documentation home page.
pub const DOCS_SITE_TAGLINE: &str = "Cross-platform native Rust UI framework across Web, Android, iOS, iPadOS, macOS, Windows, and Linux.";
/// Official Euv brand logo image URL used in documentation headers and favicons.
pub const DOCS_OFFICIAL_LOGO_URL: &str = "https://devhub.vip/pages/docs/img/euv.png";
/// Stable release version marker embedded in compiled documentation WASM bundles.
pub const EUV_DOCS_RELEASE_MARKER: &str = concat!("euv-ui-", env!("CARGO_PKG_VERSION"));
/// Stable class identifier marker for the compiled Rust public catalog component.
pub const DOCS_CATALOG_CARD_CLASS: &str = "docs-catalog-card";
/// Public JSON endpoint path supplying stored page artifacts to the home catalog.
pub const DOCS_CATALOG_API_PATH: &str = "/api/page-artifacts";

pub(crate) const DOCS_WORDS_PER_MINUTE: usize = 200;
pub(crate) const DOCS_DEFAULT_LANG: &str = "en-US";
pub(crate) const DOCS_DEFAULT_TOC_LABEL: &str = "On this page";
pub(crate) const DOCS_DEFAULT_PREV_LABEL: &str = "Previous";
pub(crate) const DOCS_DEFAULT_NEXT_LABEL: &str = "Next";
pub(crate) const DOCS_EXT_MD: &str = ".md";
pub(crate) const DOCS_EXT_HTML: &str = ".html";
pub(crate) const DOCS_INDEX_SUFFIX: &str = "/index";
