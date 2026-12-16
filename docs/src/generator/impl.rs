use super::*;

/// Static documentation site generation and multi-locale WASM build entrypoints.
impl DocsBuildOptions {
    /// Loads all Markdown files beneath `src_dir` (excluding `out_dir`) and builds a complete static docs site.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Source project or Markdown directory.
    /// - `&Path` - Output static site directory.
    /// - `&DocsBuildOptions` - Site title, base URL, clean URL, asset copy, and optional dev HMR configuration.
    ///
    /// # Returns
    ///
    /// - `io::Result<GeneratedSiteReport>` - Summary of generated artifacts or I/O error.
    pub fn build_docs_bundle(
        src_dir: &Path,
        out_dir: &Path,
        options: &DocsBuildOptions,
    ) -> io::Result<GeneratedSiteReport> {
        build_docs_bundle(src_dir, out_dir, options)
    }

    /// Generates static HTML pages, search index, and sitemap for `site` into `out_dir` using default options.
    ///
    /// # Arguments
    ///
    /// - `&DocSite` - Loaded documentation site.
    /// - `&Path` - Destination output directory.
    ///
    /// # Returns
    ///
    /// - `io::Result<GeneratedSiteReport>` - Summary of written artifacts or I/O error.
    pub fn generate_static_docs(site: &DocSite, out_dir: &Path) -> io::Result<GeneratedSiteReport> {
        generate_static_docs(site, out_dir)
    }

    /// Generates a complete static documentation site with clean URLs, instant search, TOC, asset copying, and optional dev HMR.
    ///
    /// # Arguments
    ///
    /// - `&DocSite` - Loaded documentation site.
    /// - `&Path` - Destination output directory.
    /// - `&DocsBuildOptions` - Build options controlling base URL, asset copying, clean URLs, and dev HMR.
    ///
    /// # Returns
    ///
    /// - `io::Result<GeneratedSiteReport>` - Summary of written artifacts or I/O error.
    pub fn generate_static_docs_with_options(
        site: &DocSite,
        out_dir: &Path,
        options: &DocsBuildOptions,
    ) -> io::Result<GeneratedSiteReport> {
        generate_static_docs_with_options(site, out_dir, options)
    }

    /// Renders a single documentation page into a standalone HTML document.
    ///
    /// # Arguments
    ///
    /// - `&DocSite` - Parent documentation site.
    /// - `&DocPage` - Target documentation page.
    /// - `&str` - Build timestamp string.
    ///
    /// # Returns
    ///
    /// - `String` - Complete HTML document string.
    #[must_use]
    pub fn render_page_html(site: &DocSite, page: &DocPage, generated_at: &str) -> String {
        render_page_html(site, page, generated_at)
    }

    /// Renders a self-contained zero-JS/zero-CSS locale HTML shell referencing `./pkg/<wasm_file>`.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP 47 HTML language tag.
    /// - `&str` - Page title.
    /// - `&str` - Page description.
    /// - `&str` - Inlined wasm-bindgen glue script.
    /// - `&str` - WASM binary filename.
    ///
    /// # Returns
    ///
    /// - `String` - Complete HTML document string.
    #[cfg(any(test, not(target_arch = "wasm32")))]
    #[must_use]
    pub fn render_wasm_locale_shell_html(
        lang: &str,
        title: &str,
        description: &str,
        inline_glue: &str,
        wasm_file: &str,
    ) -> String {
        render_wasm_locale_shell_html(lang, title, description, inline_glue, wasm_file)
    }

    /// Compiles and packages a multi-locale zero-JS/zero-CSS WebAssembly documentation site.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Root Markdown source directory.
    /// - `&Path` - Destination artifact output directory.
    /// - `bool` - When `true`, builds optimized release WASM bundles.
    /// - `Option<&str>` - Optional single-locale filter.
    ///
    /// # Returns
    ///
    /// - `io::Result<GeneratedSiteReport>` - Summary of total built pages and output index path.
    #[cfg(any(test, not(target_arch = "wasm32")))]
    pub fn build_multilocale_wasm_site(
        src_dir: &Path,
        out_dir: &Path,
        release: bool,
        single_locale: Option<&str>,
    ) -> io::Result<GeneratedSiteReport> {
        build_multilocale_wasm_site(src_dir, out_dir, release, single_locale)
    }
}

/// Default build options enabling clean directory URLs with no base prefix or dev HMR script.
impl Default for DocsBuildOptions {
    /// Returns default `DocsBuildOptions` with `clean_urls = true`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default documentation build options.
    fn default() -> Self {
        Self {
            title: None,
            base_url: String::new(),
            hmr_endpoint: None,
            assets_root: None,
            clean_urls: true,
        }
    }
}
