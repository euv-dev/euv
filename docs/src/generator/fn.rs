use super::*;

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
pub(crate) fn build_docs_bundle(
    src_dir: &Path,
    out_dir: &Path,
    options: &DocsBuildOptions,
) -> io::Result<GeneratedSiteReport> {
    let site: DocSite =
        load_doc_site_excluding(src_dir, options.try_get_title().as_deref(), Some(out_dir))?;
    if site.get_pages().is_empty() {
        return Err(Error::new(ErrorKind::NotFound, ERR_NO_MARKDOWN_FOUND));
    }
    let mut resolved: DocsBuildOptions = options.clone();
    if resolved.try_get_assets_root().is_none() {
        resolved.set_assets_root(Some(src_dir.to_path_buf()));
    }
    DocsBuildOptions::generate_static_docs_with_options(&site, out_dir, &resolved)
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
pub(crate) fn generate_static_docs(
    site: &DocSite,
    out_dir: &Path,
) -> io::Result<GeneratedSiteReport> {
    let opts: DocsBuildOptions = DocsBuildOptions::default();
    DocsBuildOptions::generate_static_docs_with_options(site, out_dir, &opts)
}

/// Serializes a string as a script-safe JSON literal escaping `</`, U+2028, and U+2029.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 string to encode for inline `<script>` embedding.
///
/// # Returns
///
/// - `String` - JSON string literal safe inside HTML `<script>` blocks.
fn serialize_script_json_string(raw: &str) -> String {
    to_string(raw)
        .unwrap_or_else(|_| EMPTY_JSON_STRING.to_string())
        .replace(SCRIPT_ESC_CLOSE_FROM, SCRIPT_ESC_CLOSE_TO)
        .replace(UNICODE_LINE_SEP, UNICODE_LINE_SEP_ESC)
        .replace(UNICODE_PARA_SEP, UNICODE_PARA_SEP_ESC)
}

/// Normalizes a configured `base_url`, prepending `/` for non-empty non-HTTP(S) paths and flagging relative `"."`/`"./"` mode.
///
/// # Arguments
///
/// - `&str` - Raw `base_url` option string.
///
/// # Returns
///
/// - `(String, bool)` - Normalized base string without trailing slash and whether depth-aware relative prefixes apply.
fn normalize_base_url(raw: &str) -> (String, bool) {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() || trimmed == ROOT_ROUTE_STR {
        return (String::new(), false);
    }
    if trimmed == RELATIVE_BASE_DOT || trimmed == RELATIVE_BASE_DOT_SLASH {
        return (RELATIVE_BASE_DOT.to_string(), true);
    }
    if is_external_url(trimmed) {
        return (trimmed.trim_end_matches('/').to_string(), false);
    }
    let cleaned: &str = trimmed.trim_matches('/');
    if cleaned.is_empty() {
        (String::new(), false)
    } else {
        (format!("/{cleaned}"), false)
    }
}

/// Computes the effective base URL prefix for a page at `route`, resolving depth-aware `..` segments in relative mode.
///
/// # Arguments
///
/// - `&str` - Normalized base URL string returned by `normalize_base_url`.
/// - `bool` - Whether depth-aware relative mode (`"."`/`"./"`) is active.
/// - `&str` - Canonical route path of the page being rendered.
/// - `bool` - Whether clean directory URLs (`<route>/index.html`) are active.
///
/// # Returns
///
/// - `String` - Effective base prefix without trailing slash for links and assets on `route`.
fn effective_base_for_route(
    base_norm: &str,
    is_relative: bool,
    route: &str,
    clean_urls: bool,
) -> String {
    if !is_relative {
        return base_norm.to_string();
    }
    let seg_count: usize = route
        .trim_matches('/')
        .split('/')
        .filter(|seg: &&str| !seg.is_empty())
        .count();
    let depth: usize = if clean_urls {
        seg_count
    } else {
        seg_count.saturating_sub(1)
    };
    if depth == 0 {
        RELATIVE_BASE_DOT.to_string()
    } else {
        vec![RELATIVE_BASE_PARENT; depth].join("/")
    }
}

/// Joins an absolute site path (`/foo/bar`) onto an effective base URL prefix without duplicate slashes.
///
/// # Arguments
///
/// - `&str` - Effective base URL prefix without trailing slash.
/// - `&str` - Root-relative path beginning with `/`.
///
/// # Returns
///
/// - `String` - Prefixed path or URL.
fn prefix_base(base: &str, abs_path: &str) -> String {
    if base.is_empty() {
        abs_path.to_string()
    } else if abs_path.starts_with('/') {
        format!("{base}{abs_path}")
    } else {
        format!("{base}/{abs_path}")
    }
}

/// Computes previous and next reading-order pages for `route` within its section catalog tree.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `&[DocCatalogNode]` - Precomputed directory catalog tree.
/// - `&HashMap<&str, &'a DocPage>` - Route-to-page lookup table.
/// - `&str` - Canonical route of the active page.
///
/// # Returns
///
/// - `(Option<&'a DocPage>, Option<&'a DocPage>)` - Previous and next neighbor pages.
fn prev_next_pages_for_route<'a>(
    site: &DocSite,
    catalog_tree: &[DocCatalogNode],
    page_by_route: &HashMap<&str, &'a DocPage>,
    route: &str,
) -> (Option<&'a DocPage>, Option<&'a DocPage>) {
    let section_routes: Vec<String> = site.section_ordered_routes_from_tree(catalog_tree, route);
    section_routes
        .iter()
        .position(|r: &String| r.as_str() == route)
        .map(|pos: usize| {
            let prev_p: Option<&'a DocPage> = if pos > 0 {
                section_routes
                    .get(pos - 1)
                    .and_then(|r: &String| page_by_route.get(r.as_str()).copied())
            } else {
                None
            };
            let next_p: Option<&'a DocPage> = section_routes
                .get(pos + 1)
                .and_then(|r: &String| page_by_route.get(r.as_str()).copied());
            (prev_p, next_p)
        })
        .unwrap_or((None, None))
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
pub(crate) fn generate_static_docs_with_options(
    site: &DocSite,
    out_dir: &Path,
    options: &DocsBuildOptions,
) -> io::Result<GeneratedSiteReport> {
    fs::create_dir_all(out_dir)?;
    #[cfg(not(target_arch = "wasm32"))]
    let generated_at: String = Utc::now().to_rfc3339();
    #[cfg(target_arch = "wasm32")]
    let generated_at: String = String::new();
    let (base_norm, is_relative_base): (String, bool) = normalize_base_url(options.get_base_url());
    let entries: Vec<SearchIndexEntry> = search_entries_for_build(site, options.get_clean_urls());
    let search_json_compact: String = if entries.len() > 24 {
        JSON_NULL_STR.to_string()
    } else {
        match to_string(&entries) {
            Ok(text) => text
                .replace('<', SCRIPT_ESC_LT_TO)
                .replace(UNICODE_LINE_SEP, UNICODE_LINE_SEP_ESC)
                .replace(UNICODE_PARA_SEP, UNICODE_PARA_SEP_ESC),
            Err(err) => return Err(Error::other(err.to_string())),
        }
    };
    let catalog_tree: Vec<DocCatalogNode> = site.catalog_tree();
    let ordered_pages: Vec<&DocPage> = ordered_site_pages(site);
    let mut page_by_route: HashMap<&str, &DocPage> = HashMap::with_capacity(ordered_pages.len());
    for &p in ordered_pages.iter() {
        let _: Option<&DocPage> = page_by_route.insert(p.get_route().as_str(), p);
    }
    let shared_sidebar_entries: Vec<SidebarNavEntry<'_>> =
        build_sidebar_entries(&ordered_pages, &base_norm, options.get_clean_urls());
    let site_title_escaped: String = escape_html(site.get_title());
    let shared_home_href_escaped: String = escape_html(&href_for_route_with_clean_urls(
        &base_norm,
        ROOT_ROUTE_STR,
        options.get_clean_urls(),
    ));
    let shared_dir_href_escaped: String = escape_html(&href_for_route_with_clean_urls(
        &base_norm,
        DOCS_DIRECTORY_ROUTE,
        options.get_clean_urls(),
    ));
    let generated_at_escaped: String = escape_html(&generated_at);
    let shared_base_json: String = serialize_script_json_string(&base_norm);
    let mut wrote_root_index: bool = false;
    for &page in ordered_pages.iter() {
        if page.get_route() == ROOT_ROUTE_STR {
            wrote_root_index = true;
        }
        let (prev_page, next_page): (Option<&DocPage>, Option<&DocPage>) =
            prev_next_pages_for_route(site, &catalog_tree, &page_by_route, page.get_route());
        let html: String = if is_relative_base {
            let page_base: String = effective_base_for_route(
                &base_norm,
                true,
                page.get_route(),
                options.get_clean_urls(),
            );
            let page_sidebar: Vec<SidebarNavEntry<'_>> =
                build_sidebar_entries(&ordered_pages, &page_base, options.get_clean_urls());
            let page_home_escaped: String = escape_html(&href_for_route_with_clean_urls(
                &page_base,
                ROOT_ROUTE_STR,
                options.get_clean_urls(),
            ));
            let page_dir_escaped: String = escape_html(&href_for_route_with_clean_urls(
                &page_base,
                DOCS_DIRECTORY_ROUTE,
                options.get_clean_urls(),
            ));
            let page_base_json: String = serialize_script_json_string(&page_base);
            let ctx: PageRenderContext<'_> = PageRenderContext {
                site,
                sidebar_entries: page_sidebar.as_slice(),
                catalog_tree: catalog_tree.as_slice(),
                effective_base: &page_base,
                site_title_escaped: &site_title_escaped,
                home_href_escaped: &page_home_escaped,
                directory_href_escaped: &page_dir_escaped,
                generated_at_escaped: &generated_at_escaped,
                base_json: &page_base_json,
                prev_page,
                next_page,
                search_json_compact: &search_json_compact,
                options,
            };
            render_page_html_with_context(page, &ctx)
        } else {
            let ctx: PageRenderContext<'_> = PageRenderContext {
                site,
                sidebar_entries: shared_sidebar_entries.as_slice(),
                catalog_tree: catalog_tree.as_slice(),
                effective_base: &base_norm,
                site_title_escaped: &site_title_escaped,
                home_href_escaped: &shared_home_href_escaped,
                directory_href_escaped: &shared_dir_href_escaped,
                generated_at_escaped: &generated_at_escaped,
                base_json: &shared_base_json,
                prev_page,
                next_page,
                search_json_compact: &search_json_compact,
                options,
            };
            render_page_html_with_context(page, &ctx)
        };
        let rel_file: PathBuf = html_path_for_route(out_dir, page.get_route());
        if let Some(parent) = rel_file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&rel_file, &html)?;
        if options.get_clean_urls() && page.get_route() != ROOT_ROUTE_STR {
            let clean_file: PathBuf = clean_html_path_for_route(out_dir, page.get_route());
            if let Some(parent) = clean_file.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&clean_file, &html)?;
        }
    }
    let has_custom_directory: bool = page_by_route.contains_key(DOCS_DIRECTORY_ROUTE);
    if !has_custom_directory {
        let dir_html: String = if is_relative_base {
            let dir_base: String = effective_base_for_route(
                &base_norm,
                true,
                DOCS_DIRECTORY_ROUTE,
                options.get_clean_urls(),
            );
            let dir_sidebar: Vec<SidebarNavEntry<'_>> =
                build_sidebar_entries(&ordered_pages, &dir_base, options.get_clean_urls());
            let dir_home_escaped: String = escape_html(&href_for_route_with_clean_urls(
                &dir_base,
                ROOT_ROUTE_STR,
                options.get_clean_urls(),
            ));
            let dir_self_escaped: String = escape_html(&href_for_route_with_clean_urls(
                &dir_base,
                DOCS_DIRECTORY_ROUTE,
                options.get_clean_urls(),
            ));
            let dir_base_json: String = serialize_script_json_string(&dir_base);
            let dir_ctx: PageRenderContext<'_> = PageRenderContext {
                site,
                sidebar_entries: dir_sidebar.as_slice(),
                catalog_tree: catalog_tree.as_slice(),
                effective_base: &dir_base,
                site_title_escaped: &site_title_escaped,
                home_href_escaped: &dir_home_escaped,
                directory_href_escaped: &dir_self_escaped,
                generated_at_escaped: &generated_at_escaped,
                base_json: &dir_base_json,
                prev_page: None,
                next_page: None,
                search_json_compact: &search_json_compact,
                options,
            };
            render_directory_page_html(&dir_ctx)
        } else {
            let dir_ctx: PageRenderContext<'_> = PageRenderContext {
                site,
                sidebar_entries: shared_sidebar_entries.as_slice(),
                catalog_tree: catalog_tree.as_slice(),
                effective_base: &base_norm,
                site_title_escaped: &site_title_escaped,
                home_href_escaped: &shared_home_href_escaped,
                directory_href_escaped: &shared_dir_href_escaped,
                generated_at_escaped: &generated_at_escaped,
                base_json: &shared_base_json,
                prev_page: None,
                next_page: None,
                search_json_compact: &search_json_compact,
                options,
            };
            render_directory_page_html(&dir_ctx)
        };
        let dir_file: PathBuf = html_path_for_route(out_dir, DOCS_DIRECTORY_ROUTE);
        if let Some(parent) = dir_file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dir_file, &dir_html)?;
        if options.get_clean_urls() {
            let dir_clean_file: PathBuf = clean_html_path_for_route(out_dir, DOCS_DIRECTORY_ROUTE);
            if let Some(parent) = dir_clean_file.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&dir_clean_file, &dir_html)?;
        }
    }
    if !wrote_root_index
        && let Some(first_page) = ordered_pages
            .iter()
            .copied()
            .find(|p: &&DocPage| p.try_get_password().is_none())
            .or_else(|| ordered_pages.first().copied())
    {
        let (_, fallback_next): (Option<&DocPage>, Option<&DocPage>) =
            prev_next_pages_for_route(site, &catalog_tree, &page_by_route, first_page.get_route());
        let fallback_ctx: PageRenderContext<'_> = PageRenderContext {
            site,
            sidebar_entries: shared_sidebar_entries.as_slice(),
            catalog_tree: catalog_tree.as_slice(),
            effective_base: &base_norm,
            site_title_escaped: &site_title_escaped,
            home_href_escaped: &shared_home_href_escaped,
            directory_href_escaped: &shared_dir_href_escaped,
            generated_at_escaped: &generated_at_escaped,
            base_json: &shared_base_json,
            prev_page: None,
            next_page: fallback_next,
            search_json_compact: &search_json_compact,
            options,
        };
        let fallback_html: String = render_page_html_with_context(first_page, &fallback_ctx);
        fs::write(out_dir.join(INDEX_HTML_NAME), fallback_html)?;
    }
    let not_found_ctx: PageRenderContext<'_> = PageRenderContext {
        site,
        sidebar_entries: shared_sidebar_entries.as_slice(),
        catalog_tree: catalog_tree.as_slice(),
        effective_base: &base_norm,
        site_title_escaped: &site_title_escaped,
        home_href_escaped: &shared_home_href_escaped,
        directory_href_escaped: &shared_dir_href_escaped,
        generated_at_escaped: &generated_at_escaped,
        base_json: &shared_base_json,
        prev_page: None,
        next_page: None,
        search_json_compact: &search_json_compact,
        options,
    };
    let not_found_html: String = render_not_found_page_html(&not_found_ctx);
    fs::write(out_dir.join(NOT_FOUND_HTML_NAME), not_found_html)?;
    let index_path: PathBuf = out_dir.join(INDEX_JSON_NAME);
    let json: String = match to_string_pretty(&entries) {
        Ok(text) => text,
        Err(err) => return Err(Error::other(err.to_string())),
    };
    fs::write(&index_path, json)?;
    let sitemap_xml: String =
        build_sitemap_xml(&ordered_pages, &base_norm, options.get_clean_urls());
    fs::write(out_dir.join(SITEMAP_XML_NAME), sitemap_xml)?;
    if let Some(assets_root) = options.try_get_assets_root() {
        copy_static_assets(assets_root, out_dir)?;
    }
    let nojekyll_path: PathBuf = out_dir.join(NOJEKYLL_NAME);
    if !nojekyll_path.exists() {
        fs::write(&nojekyll_path, "")?;
    }
    Ok(GeneratedSiteReport::new(
        site.get_pages().len(),
        generated_at,
        index_path.display().to_string(),
    ))
}

/// Renders a single `DocPage` into a self-contained static HTML document using default build options.
///
/// # Arguments
///
/// - `&DocSite` - Parent site for navigation links.
/// - `&DocPage` - Page to render.
/// - `&str` - Build timestamp string.
///
/// # Returns
///
/// - `String` - Complete HTML document string.
#[must_use]
pub(crate) fn render_page_html(site: &DocSite, page: &DocPage, generated_at: &str) -> String {
    let entries: Vec<SearchIndexEntry> = site.search_entries();
    let compact: String = to_string(&entries)
        .unwrap_or_else(|_| EMPTY_JSON_ARRAY.to_string())
        .replace('<', SCRIPT_ESC_LT_TO)
        .replace(UNICODE_LINE_SEP, UNICODE_LINE_SEP_ESC)
        .replace(UNICODE_PARA_SEP, UNICODE_PARA_SEP_ESC);
    let opts: DocsBuildOptions = DocsBuildOptions::default();
    let (base_norm, _): (String, bool) = normalize_base_url(opts.get_base_url());
    let catalog_tree: Vec<DocCatalogNode> = site.catalog_tree();
    let ordered_pages: Vec<&DocPage> = ordered_site_pages(site);
    let mut page_by_route: HashMap<&str, &DocPage> = HashMap::with_capacity(ordered_pages.len());
    for &p in ordered_pages.iter() {
        let _: Option<&DocPage> = page_by_route.insert(p.get_route().as_str(), p);
    }
    let (prev_page, next_page): (Option<&DocPage>, Option<&DocPage>) =
        prev_next_pages_for_route(site, &catalog_tree, &page_by_route, page.get_route());
    let sidebar_entries: Vec<SidebarNavEntry<'_>> =
        build_sidebar_entries(&ordered_pages, &base_norm, true);
    let site_title_escaped: String = escape_html(site.get_title());
    let home_href: String = href_for_route(&base_norm, ROOT_ROUTE_STR);
    let home_href_escaped: String = escape_html(&home_href);
    let dir_href: String = href_for_route(&base_norm, DOCS_DIRECTORY_ROUTE);
    let directory_href_escaped: String = escape_html(&dir_href);
    let generated_at_escaped: String = escape_html(generated_at);
    let base_json: String = serialize_script_json_string(&base_norm);
    let ctx: PageRenderContext<'_> = PageRenderContext {
        site,
        sidebar_entries: sidebar_entries.as_slice(),
        catalog_tree: catalog_tree.as_slice(),
        effective_base: &base_norm,
        site_title_escaped: &site_title_escaped,
        home_href_escaped: &home_href_escaped,
        directory_href_escaped: &directory_href_escaped,
        generated_at_escaped: &generated_at_escaped,
        base_json: &base_json,
        prev_page,
        next_page,
        search_json_compact: &compact,
        options: &opts,
    };
    render_page_html_with_context(page, &ctx)
}

/// Precomputes sorted, pre-escaped sidebar navigation entries shared across every rendered page.
///
/// # Arguments
///
/// - `&[&'a DocPage]` - Site pages already sorted in canonical sidebar order.
/// - `&str` - Normalized base URL without trailing slash.
/// - `bool` - Whether generated links use clean directory URLs.
///
/// # Returns
///
/// - `Vec<SidebarNavEntry<'a>>` - Pre-escaped sidebar entries ready for direct HTML emission.
fn build_sidebar_entries<'a>(
    ordered: &[&'a DocPage],
    base: &str,
    clean_urls: bool,
) -> Vec<SidebarNavEntry<'a>> {
    let mut entries: Vec<SidebarNavEntry<'a>> = Vec::with_capacity(ordered.len());
    for &nav_page in ordered.iter() {
        if nav_page.get_hide_sidebar() {
            continue;
        }
        let href: String = href_for_route_with_clean_urls(base, nav_page.get_route(), clean_urls);
        let title: &str = nav_page.get_title().as_str();
        let mut tail: String = String::with_capacity(
            href.len() + HTML_LINK_MID.len() + title.len() + HTML_LINK_CLOSE.len(),
        );
        push_escaped_html(&mut tail, &href);
        tail.push_str(HTML_LINK_MID);
        push_escaped_html(&mut tail, title);
        tail.push_str(HTML_LINK_CLOSE);
        entries.push(SidebarNavEntry {
            route: nav_page.get_route().as_str(),
            section: nav_page.get_section().as_str(),
            link_tail_html: tail,
        });
    }
    entries
}

/// Builds search records whose routes match the generated static URL mode.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site supplying canonical search records.
/// - `bool` - Whether generated links use clean directory URLs.
///
/// # Returns
///
/// - `Vec<SearchIndexEntry>` - Search records with root-relative generated routes.
fn search_entries_for_build(site: &DocSite, clean_urls: bool) -> Vec<SearchIndexEntry> {
    site.search_entries()
        .into_iter()
        .map(|entry: SearchIndexEntry| {
            let route: String = if clean_urls {
                entry.get_route().clone()
            } else {
                href_for_route_with_clean_urls("", entry.get_route(), false)
            };
            SearchIndexEntry::new(
                route,
                entry.get_title().clone(),
                entry.get_section().clone(),
                entry.get_summary().clone(),
                entry.get_headings().clone(),
                entry.get_excerpt().clone(),
            )
        })
        .collect()
}

/// Emits the universal mobile navigation drawer shared by every static page.
///
/// # Arguments
///
/// - `&PageRenderContext<'_>` - Shared site and build options context.
/// - `&str` - Canonical route of the currently active page.
/// - `&[&SidebarNavEntry<'_>]` - Primary documentation entries for the active scope.
/// - `&mut String` - HTML output buffer.
fn render_mobile_nav(
    ctx: &PageRenderContext<'_>,
    active_route: &str,
    entries: &[&SidebarNavEntry<'_>],
    out: &mut String,
) {
    out.push_str(HTML_MOBILE_NAV_OPEN);
    out.push_str(HTML_MOBILE_NAV_HOME_LINK_OPEN);
    out.push_str(ctx.get_home_href_escaped());
    out.push_str(HTML_MOBILE_NAV_HOME_LINK_CLOSE);
    out.push_str(HTML_MOBILE_NAV_DIRECTORY_LINK_OPEN);
    out.push_str(ctx.get_directory_href_escaped());
    out.push_str(HTML_MOBILE_NAV_DIRECTORY_LINK_CLOSE);
    out.push_str(HTML_MOBILE_NAV_SECTIONS_OPEN);
    render_sidebar_nav_scoped(entries, active_route, out);
    out.push_str(HTML_MOBILE_NAV_CLOSE);
}

/// Renders flat table-of-contents links with nested heading indentation.
///
/// # Arguments
///
/// - `&[DocTocItem]` - Heading items emitted in document order.
/// - `&mut String` - HTML output buffer.
fn render_toc_links(items: &[DocTocItem], out: &mut String) {
    for item in items.iter() {
        let cls: &str = match item.get_level() {
            3 => TOC_LVL3_CLASS,
            lvl if lvl >= 4 => TOC_LVL4_CLASS,
            _ => "",
        };
        out.push_str(HTML_TOC_A_OPEN);
        out.push_str(cls);
        out.push_str(HTML_TOC_HREF_HASH);
        push_escaped_html(out, item.get_slug());
        out.push_str(HTML_LINK_MID);
        push_escaped_html(out, item.get_title());
        out.push_str(HTML_LINK_CLOSE);
    }
}

/// Returns all site pages in canonical sidebar and pagination order.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
///
/// # Returns
///
/// - `Vec<&DocPage>` - Pages ordered by section rank, section label, page order, and route.
fn ordered_site_pages(site: &DocSite) -> Vec<&DocPage> {
    let mut ordered: Vec<&DocPage> = site.get_pages().iter().collect();
    ordered.sort_by(|alpha_val: &&DocPage, blue_val: &&DocPage| {
        section_sort_rank(alpha_val.get_section())
            .cmp(&section_sort_rank(blue_val.get_section()))
            .then_with(|| alpha_val.get_section().cmp(blue_val.get_section()))
            .then_with(|| alpha_val.get_order().cmp(&blue_val.get_order()))
            .then_with(|| alpha_val.get_route().cmp(blue_val.get_route()))
    });
    ordered
}

/// Resolves the configured site logo URL safely against `base`, returning `None` when unset or unsafe.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site providing optional brand logo metadata.
/// - `&str` - Effective base URL prefix without trailing slash.
///
/// # Returns
///
/// - `Option<String>` - Safe logo URL suitable for favicon and topbar `<img src>`.
fn resolve_site_logo_href(site: &DocSite, base: &str) -> Option<String> {
    let cleaned: String = strip_c0_controls(site.get_logo().trim());
    let raw: &str = cleaned.trim();
    if raw.is_empty() {
        return None;
    }
    let probe: String = strip_c0_and_ascii_ws(raw);
    if starts_with_ascii_ignore_case(&probe, SCHEME_JAVASCRIPT)
        || starts_with_ascii_ignore_case(&probe, SCHEME_VBSCRIPT)
        || starts_with_ascii_ignore_case(&probe, SCHEME_DATA_HTML)
    {
        return None;
    }
    if is_external_url(raw) || starts_with_ascii_ignore_case(raw, SCHEME_DATA) {
        return Some(raw.to_string());
    }
    let rel: &str = raw.trim_start_matches("./");
    if rel.starts_with('/') {
        Some(prefix_base(base, rel))
    } else {
        Some(prefix_base(base, &format!("/{rel}")))
    }
}

/// Resolves a site-level navbar, footer, or locale link safely against `base`.
///
/// # Arguments
///
/// - `&str` - Effective base URL prefix without trailing slash.
/// - `&str` - Raw destination link string.
/// - `bool` - Whether clean directory URLs are enabled.
///
/// # Returns
///
/// - `String` - Safe navigable HTML `href` attribute value.
fn resolve_site_nav_href(base: &str, raw_dest: &str, clean_urls: bool) -> String {
    let cleaned: String = strip_c0_controls(raw_dest.trim());
    let dest: &str = cleaned.trim();
    let probe: String = strip_c0_and_ascii_ws(dest);
    if dest.is_empty()
        || starts_with_ascii_ignore_case(&probe, SCHEME_JAVASCRIPT)
        || starts_with_ascii_ignore_case(&probe, SCHEME_VBSCRIPT)
        || starts_with_ascii_ignore_case(&probe, SCHEME_DATA)
    {
        return HASH_STR.to_string();
    }
    if dest.starts_with('#')
        || is_external_url(dest)
        || starts_with_ascii_ignore_case(dest, SCHEME_MAILTO)
    {
        return dest.to_string();
    }
    if dest.starts_with('/') && Path::new(dest).extension().is_none() {
        return href_for_route_with_clean_urls(base, dest, clean_urls);
    }
    if dest.starts_with('/') {
        prefix_base(base, dest)
    } else {
        dest.to_string()
    }
}

/// Emits the `<head>` prologue with localized `lang`, site-configured or inline data-URI favicon, theme init script, and page title.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site supplying language and optional logo metadata.
/// - `&str` - Unescaped page title prefix.
/// - `&str` - Effective base URL prefix without trailing slash.
/// - `&str` - Pre-escaped site title suffix.
/// - `&mut String` - Destination HTML buffer.
fn render_html_head(
    site: &DocSite,
    title: &str,
    base: &str,
    site_title_escaped: &str,
    out: &mut String,
) {
    let custom_logo: Option<String> = resolve_site_logo_href(site, base);
    let icon_href: &str = custom_logo.as_deref().unwrap_or(EUV_BRAND_LOGO_DATA_URI);
    let is_png: bool = ends_with_ascii_ignore_case(icon_href, PNG_EXT)
        || starts_with_ascii_ignore_case(icon_href, DATA_PNG_PREFIX);
    out.push_str(HTML_DOCTYPE_OPEN);
    push_escaped_html(out, site.resolved_lang());
    out.push_str(HTML_HEAD_META_OPEN);
    if is_png {
        out.push_str(HTML_ICON_TYPE_PNG);
    }
    out.push_str(HTML_ICON_HREF_OPEN);
    push_escaped_html(out, icon_href);
    out.push_str(HTML_APPLE_ICON_OPEN);
    push_escaped_html(out, icon_href);
    out.push_str(HTML_THEME_INIT_SCRIPT);
    push_escaped_html(out, title);
    out.push_str(HTML_TITLE_SEP);
    out.push_str(site_title_escaped);
    out.push_str(HTML_STYLES_AND_HEAD_END);
}

/// Emits the sticky topbar with brand mark/logo, optional navbar links, optional locale switcher, directory button, search, theme toggle, and mobile menu button.
///
/// # Arguments
///
/// - `&PageRenderContext<'_>` - Shared page render context.
/// - `&mut String` - Destination HTML buffer.
fn render_topbar_html(ctx: &PageRenderContext<'_>, out: &mut String) {
    let site: &DocSite = ctx.get_site();
    let base: &str = ctx.get_effective_base();
    let clean_urls: bool = ctx.get_options().get_clean_urls();
    let brand_char: char = brand_monogram(site.get_title());
    out.push_str(HTML_TOPBAR_START);
    out.push_str(ctx.get_home_href_escaped());
    if let Some(logo_href) = resolve_site_logo_href(site, base) {
        out.push_str(HTML_TOPBAR_LOGO_PREFIX);
        push_escaped_html(out, &logo_href);
        out.push_str(HTML_TOPBAR_LOGO_ALT);
        out.push_str(ctx.get_site_title_escaped());
        out.push_str(HTML_TOPBAR_LOGO_SUFFIX);
    } else if starts_with_ascii_ignore_case(site.get_title().trim(), BRAND_PREFIX_EUV) {
        out.push_str(HTML_TOPBAR_LOGO_PREFIX);
        out.push_str(EUV_BRAND_LOGO_DATA_URI);
        out.push_str(HTML_TOPBAR_LOGO_ALT);
        out.push_str(EUV_LOGO_ALT);
        out.push_str(HTML_TOPBAR_LOGO_SUFFIX);
    } else {
        out.push_str(HTML_TOPBAR_MARK_OPEN);
        out.push(brand_char);
        out.push_str(HTML_TOPBAR_MARK_CLOSE);
    }
    out.push_str(ctx.get_site_title_escaped());
    out.push_str(HTML_TOPBAR_BRAND_END);
    if !site.get_navbar().is_empty() {
        out.push_str(HTML_TOPBAR_NAV_OPEN);
        for item in site.get_navbar().iter() {
            if item.get_text().trim().is_empty() {
                continue;
            }
            let href: String = resolve_site_nav_href(base, item.get_link(), clean_urls);
            out.push_str(HTML_TOPBAR_NAV_LINK_OPEN);
            push_escaped_html(out, &href);
            if is_external_url(&href) {
                out.push_str(HTML_EXT_LINK_ATTRS);
            } else {
                out.push_str(HTML_LINK_MID);
            }
            push_escaped_html(out, item.get_text());
            out.push_str(HTML_LINK_CLOSE);
        }
        out.push_str(HTML_TOPBAR_NAV_CLOSE);
    }
    out.push_str(HTML_TOPBAR_ACTIONS_OPEN);
    if site.get_locales().len() > 1 {
        let active_lang: &str = site.resolved_lang();
        let active_prefix: &str = site.get_locale_prefix().trim();
        let current_label: &str = site
            .get_locales()
            .iter()
            .find(|loc: &&DocLocaleConfig| {
                (!active_prefix.is_empty() && loc.get_prefix().trim() == active_prefix)
                    || loc.get_lang().trim().eq_ignore_ascii_case(active_lang)
            })
            .map(|loc: &DocLocaleConfig| loc.get_label().as_str())
            .filter(|lbl: &&str| !lbl.trim().is_empty())
            .unwrap_or(active_lang);
        out.push_str(HTML_LOCALE_OPEN);
        push_escaped_html(out, current_label);
        out.push_str(HTML_LOCALE_LIST_OPEN);
        for loc in site.get_locales().iter() {
            let is_active: bool = (!active_prefix.is_empty()
                && loc.get_prefix().trim() == active_prefix)
                || loc.get_lang().trim().eq_ignore_ascii_case(active_lang);
            let target_prefix: &str = if loc.get_prefix().trim().is_empty() {
                ROOT_ROUTE_STR
            } else {
                loc.get_prefix().trim()
            };
            let loc_href: String = href_for_route_with_clean_urls(base, target_prefix, clean_urls);
            out.push_str(if is_active {
                HTML_LOCALE_LINK_ACTIVE_OPEN
            } else {
                HTML_LOCALE_LINK_OPEN
            });
            push_escaped_html(out, &loc_href);
            out.push_str(HTML_LINK_MID);
            let label: &str = if loc.get_label().trim().is_empty() {
                loc.get_lang().as_str()
            } else {
                loc.get_label().as_str()
            };
            push_escaped_html(out, label);
            out.push_str(HTML_LINK_CLOSE);
        }
        out.push_str(HTML_LOCALE_CLOSE);
    }
    out.push_str(HTML_TOPBAR_DIR_BTN_OPEN);
    out.push_str(ctx.get_directory_href_escaped());
    out.push_str(HTML_TOPBAR_DIR_CLOSE);
}

/// Emits the static HTML footer respecting site `footer`, `footer_link`, and `footer_items`.
///
/// # Arguments
///
/// - `&PageRenderContext<'_>` - Shared page render context.
/// - `&mut String` - Destination HTML buffer.
fn render_footer_html(ctx: &PageRenderContext<'_>, out: &mut String) {
    let site: &DocSite = ctx.get_site();
    let base: &str = ctx.get_effective_base();
    let clean_urls: bool = ctx.get_options().get_clean_urls();
    out.push_str(HTML_FOOTER_OPEN);
    let footer_text: &str = site.get_footer().trim();
    if !footer_text.is_empty() {
        let footer_link: &str = site.get_footer_link().trim();
        if !footer_link.is_empty() {
            let href: String = resolve_site_nav_href(base, footer_link, clean_urls);
            out.push_str(HTML_A_HREF_OPEN);
            push_escaped_html(out, &href);
            if is_external_url(&href) {
                out.push_str(HTML_EXT_LINK_ATTRS);
            } else {
                out.push_str(HTML_LINK_MID);
            }
            push_escaped_html(out, footer_text);
            out.push_str(HTML_LINK_CLOSE);
        } else {
            push_escaped_html(out, footer_text);
        }
    } else {
        out.push_str(HTML_FOOTER_DEFAULT_PREFIX);
        out.push_str(ctx.get_generated_at_escaped());
    }
    for item in site.get_footer_items().iter() {
        let text: &str = item.get_text().trim();
        if text.is_empty() {
            continue;
        }
        out.push_str(HTML_FOOTER_SEP);
        let link: &str = item.get_link().trim();
        let icon: &str = item.get_icon().trim();
        let has_link: bool = !link.is_empty();
        if has_link {
            let href: String = resolve_site_nav_href(base, link, clean_urls);
            out.push_str(HTML_FOOTER_LINK_OPEN);
            push_escaped_html(out, &href);
            if is_external_url(&href) {
                out.push_str(HTML_EXT_LINK_ATTRS);
            } else {
                out.push_str(HTML_LINK_MID);
            }
        } else {
            out.push_str(HTML_FOOTER_ITEM_OPEN);
        }
        if !icon.is_empty() {
            let icon_href: String = resolve_site_nav_href(base, icon, false);
            if icon_href != HASH_STR {
                out.push_str(HTML_FOOTER_ICON_OPEN);
                push_escaped_html(out, &icon_href);
                out.push_str(HTML_IMG_ALT_MID);
                push_escaped_html(out, item.get_alt());
                out.push_str(HTML_FOOTER_ICON_CLOSE);
            }
        }
        push_escaped_html(out, text);
        out.push_str(if has_link {
            HTML_LINK_CLOSE
        } else {
            HTML_SPAN_CLOSE
        });
    }
    out.push_str(HTML_FOOTER_SUFFIX);
}

/// Emits a localized locked-page placeholder card without leaking password-protected body text.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site providing resolved language code.
/// - `&mut String` - Destination HTML buffer.
fn render_locked_notice_html(site: &DocSite, out: &mut String) {
    let lang: &str = site.resolved_lang();
    let (title, desc): (&str, &str) = if starts_with_ascii_ignore_case(lang, DOCS_LANG_PREFIX_ZH) {
        (STATIC_LOCK_TITLE_ZH, STATIC_LOCK_DESC_ZH)
    } else if starts_with_ascii_ignore_case(lang, DOCS_LANG_PREFIX_JA) {
        (STATIC_LOCK_TITLE_JA, STATIC_LOCK_DESC_JA)
    } else if starts_with_ascii_ignore_case(lang, DOCS_LANG_PREFIX_KO) {
        (STATIC_LOCK_TITLE_KO, STATIC_LOCK_DESC_KO)
    } else {
        (STATIC_LOCK_TITLE_EN, STATIC_LOCK_DESC_EN)
    };
    out.push_str(HTML_LOCKED_CARD_OPEN);
    push_escaped_html(out, title);
    out.push_str(HTML_LOCKED_CARD_MID);
    push_escaped_html(out, desc);
    out.push_str(HTML_LOCKED_CARD_CLOSE);
}

/// Appends the inline search/navigation script and optional JSON-encoded dev HMR EventSource script.
///
/// # Arguments
///
/// - `&PageRenderContext<'_>` - Shared page render context.
/// - `&mut String` - Destination HTML buffer.
fn render_page_scripts(ctx: &PageRenderContext<'_>, out: &mut String) {
    out.push_str(HTML_SCRIPT_PREFIX);
    out.push_str(ctx.get_search_json_compact());
    out.push_str(HTML_SCRIPT_BASE_PREFIX);
    out.push_str(ctx.get_base_json());
    out.push_str(HTML_SCRIPT_BODY);
    if let Some(hmr_url) = ctx.get_options().try_get_hmr_endpoint() {
        let hmr_json: String = serialize_script_json_string(hmr_url);
        out.push_str(HTML_HMR_PREFIX);
        out.push_str(&hmr_json);
        out.push_str(HTML_HMR_SUFFIX);
    }
    out.push_str(HTML_BODY_END);
}

/// Renders a styled static `404.html` document with topbar, mobile navigation, and links back to home and directory.
///
/// # Arguments
///
/// - `&PageRenderContext<'_>` - Shared site and build options context.
///
/// # Returns
///
/// - `String` - Complete static HTML document for `404.html`.
fn render_not_found_page_html(ctx: &PageRenderContext<'_>) -> String {
    let site: &DocSite = ctx.get_site();
    let base: &str = ctx.get_effective_base();
    let mut out: String = String::with_capacity(16384 + ctx.get_search_json_compact().len());
    render_html_head(
        site,
        HTML_NOT_FOUND_TITLE,
        base,
        ctx.get_site_title_escaped(),
        &mut out,
    );
    render_topbar_html(ctx, &mut out);
    let mobile_entries: Vec<&SidebarNavEntry<'_>> =
        primary_sidebar_entries(ctx.get_sidebar_entries());
    render_mobile_nav(ctx, ROOT_ROUTE_STR, &mobile_entries, &mut out);
    out.push_str(HTML_SHELL_NO_SIDEBAR_OPEN);
    out.push_str(HTML_MAIN_OPEN);
    out.push_str(HTML_BADGE_OPEN);
    out.push_str(ctx.get_site_title_escaped());
    out.push_str(HTML_BADGE_CLOSE);
    out.push_str(HTML_NOT_FOUND_HEADING);
    out.push_str(HTML_H1_CLOSE);
    out.push_str(HTML_LEAD_OPEN);
    out.push_str(HTML_NOT_FOUND_SUBTITLE);
    out.push_str(HTML_P_CLOSE);
    out.push_str(HTML_HOME_ACTIONS_OPEN);
    out.push_str(HTML_HOME_BTN_PRIMARY_OPEN);
    out.push_str(ctx.get_home_href_escaped());
    out.push_str(HTML_LINK_MID);
    out.push_str(HTML_NOT_FOUND_HOME_LABEL);
    out.push_str(HTML_LINK_CLOSE);
    out.push_str(HTML_HOME_BTN_OPEN);
    out.push_str(ctx.get_directory_href_escaped());
    out.push_str(HTML_LINK_MID);
    out.push_str(HTML_NOT_FOUND_DIR_LABEL);
    out.push_str(HTML_LINK_CLOSE);
    out.push_str(HTML_DIV_CLOSE);
    render_footer_html(ctx, &mut out);
    out.push_str(HTML_SHELL_CLOSE);
    render_page_scripts(ctx, &mut out);
    out
}

/// Renders a full styled HTML page with sidebar sections, TOC, live search index, pagination, and optional HMR.
///
/// # Arguments
///
/// - `&DocPage` - Active page being rendered.
/// - `&PageRenderContext<'_>` - Shared site, pagination, timestamp, search index, and build options context.
///
/// # Returns
///
/// - `String` - Complete HTML document string.
fn render_page_html_with_context(page: &DocPage, ctx: &PageRenderContext<'_>) -> String {
    let site: &DocSite = ctx.get_site();
    let options: &DocsBuildOptions = ctx.get_options();
    let base: &str = ctx.get_effective_base();
    let is_locked: bool = page.try_get_password().is_some();
    let has_toc: bool = !is_locked && !page.get_toc().is_empty();
    let mut out: String = String::with_capacity(
        16384 + ctx.get_search_json_compact().len() + page.get_markdown_body().len() * 2,
    );
    render_html_head(
        site,
        page.get_title(),
        base,
        ctx.get_site_title_escaped(),
        &mut out,
    );
    render_topbar_html(ctx, &mut out);
    let hide_sidebar: bool =
        page.get_hide_sidebar() || page.get_is_home() || page.get_route() == ROOT_ROUTE_STR;
    let scoped_entries: Vec<&SidebarNavEntry<'_>> = if hide_sidebar {
        Vec::new()
    } else {
        filter_sidebar_entries_for_page(ctx.get_sidebar_entries(), page, ctx.get_catalog_tree())
    };
    let show_sidebar: bool = !hide_sidebar && !scoped_entries.is_empty();
    let mobile_entries: Vec<&SidebarNavEntry<'_>> = if hide_sidebar {
        primary_sidebar_entries(ctx.get_sidebar_entries())
    } else {
        scoped_entries.clone()
    };
    render_mobile_nav(ctx, page.get_route(), &mobile_entries, &mut out);
    if !show_sidebar {
        if has_toc {
            out.push_str(HTML_SHELL_NO_SIDEBAR_TOC_OPEN);
        } else {
            out.push_str(HTML_SHELL_NO_SIDEBAR_OPEN);
        }
        out.push_str(HTML_MAIN_OPEN);
    } else {
        if has_toc {
            out.push_str(HTML_SHELL_OPEN);
        } else {
            out.push_str(HTML_SHELL_NO_TOC_OPEN);
        }
        out.push_str(HTML_SIDEBAR_OPEN);
        render_sidebar_nav_scoped(&scoped_entries, page.get_route(), &mut out);
        out.push_str(HTML_SIDEBAR_CLOSE);
    }
    if is_locked {
        out.push_str(HTML_BADGE_OPEN);
        push_escaped_html(&mut out, page.get_section());
        out.push_str(HTML_BADGE_CLOSE);
        push_escaped_html(&mut out, page.get_title());
        out.push_str(HTML_H1_CLOSE);
        render_locked_notice_html(site, &mut out);
    } else if page.get_is_home() {
        let hero_title: &str = page
            .try_get_hero_text()
            .as_deref()
            .filter(|t: &&str| !t.trim().is_empty())
            .unwrap_or_else(|| page.get_title().as_str());
        let hero_sub: &str = if !page.get_summary().trim().is_empty() {
            page.get_summary().as_str()
        } else {
            site.get_tagline().as_str()
        };
        out.push_str(HTML_HOME_HERO_OPEN);
        out.push_str(HTML_BADGE_OPEN);
        out.push_str(ctx.get_site_title_escaped());
        out.push_str(HTML_BADGE_CLOSE);
        push_escaped_html(&mut out, hero_title);
        out.push_str(HTML_H1_CLOSE);
        if !hero_sub.trim().is_empty() {
            out.push_str(HTML_LEAD_OPEN);
            push_escaped_html(&mut out, hero_sub);
            out.push_str(HTML_P_CLOSE);
        }
        if !page.get_actions().is_empty() {
            out.push_str(HTML_HOME_ACTIONS_OPEN);
            for act in page.get_actions().iter() {
                let raw_link: &str = act.get_link().trim();
                let resolved_href: String =
                    resolve_link_href(base, page, raw_link, options.get_clean_urls());
                let is_prim: bool = act
                    .get_kind()
                    .eq_ignore_ascii_case(DOCS_HOME_ACTION_PRIMARY);
                out.push_str(if is_prim {
                    HTML_HOME_BTN_PRIMARY_OPEN
                } else {
                    HTML_HOME_BTN_OPEN
                });
                push_escaped_html(&mut out, &resolved_href);
                if is_external_url(&resolved_href) {
                    out.push_str(HTML_EXT_LINK_ATTRS);
                } else {
                    out.push_str(HTML_LINK_MID);
                }
                push_escaped_html(&mut out, act.get_text());
                out.push_str(HTML_LINK_CLOSE);
            }
            out.push_str(HTML_DIV_CLOSE);
        }
        out.push_str(HTML_SECTION_CLOSE);
        if !page.get_stats().is_empty() {
            let stats: &[DocHomeStat] = page.get_stats().as_slice();
            let row_sizes: Vec<usize> = DocSite::balanced_row_sizes(stats.len(), 4);
            out.push_str(HTML_HOME_STATS_OPEN);
            let mut offset: usize = 0;
            for row_len in row_sizes.into_iter() {
                let end: usize = (offset + row_len).min(stats.len());
                out.push_str(HTML_HOME_CARD_ROW_OPEN);
                for stat in stats[offset..end].iter() {
                    out.push_str(HTML_HOME_STAT_OPEN);
                    push_escaped_html(&mut out, stat.get_value());
                    out.push_str(HTML_HOME_STAT_MID);
                    if !stat.get_icon().is_empty() {
                        push_escaped_html(&mut out, stat.get_icon());
                        out.push(' ');
                    }
                    push_escaped_html(&mut out, stat.get_label());
                    out.push_str(HTML_HOME_STAT_CLOSE);
                }
                out.push_str(HTML_DIV_CLOSE);
                offset = end;
            }
            out.push_str(HTML_DIV_CLOSE);
        }
        if !page.get_features().is_empty() {
            let features: &[DocHomeFeature] = page.get_features().as_slice();
            let row_sizes: Vec<usize> = DocSite::balanced_row_sizes(features.len(), 4);
            out.push_str(HTML_HOME_FEATURES_OPEN);
            let mut offset: usize = 0;
            for row_len in row_sizes.into_iter() {
                let end: usize = (offset + row_len).min(features.len());
                out.push_str(HTML_HOME_CARD_ROW_OPEN);
                for feat in features[offset..end].iter() {
                    let raw_link: &str = feat.get_link().trim();
                    if raw_link.is_empty() {
                        out.push_str(HTML_HOME_FEAT_DIV_OPEN);
                        push_escaped_html(&mut out, feat.get_title());
                        out.push_str(HTML_HOME_FEAT_TITLE_MID);
                        push_escaped_html(&mut out, feat.get_details());
                        out.push_str(HTML_HOME_FEAT_CLOSE_DIV);
                    } else {
                        let resolved_href: String =
                            resolve_link_href(base, page, raw_link, options.get_clean_urls());
                        out.push_str(HTML_HOME_FEAT_LINK_OPEN);
                        push_escaped_html(&mut out, &resolved_href);
                        if is_external_url(&resolved_href) {
                            out.push_str(HTML_EXT_LINK_ATTRS);
                        } else {
                            out.push_str(HTML_LINK_MID);
                        }
                        out.push_str(HTML_HOME_FEAT_TITLE_OPEN);
                        push_escaped_html(&mut out, feat.get_title());
                        out.push_str(HTML_HOME_FEAT_TITLE_MID);
                        push_escaped_html(&mut out, feat.get_details());
                        out.push_str(HTML_HOME_FEAT_CLOSE_LINK);
                    }
                }
                out.push_str(HTML_DIV_CLOSE);
                offset = end;
            }
            out.push_str(HTML_DIV_CLOSE);
        }
        render_home_directory_tree_html(
            ctx.get_catalog_tree(),
            base,
            options.get_clean_urls(),
            &mut out,
        );
    } else {
        out.push_str(HTML_BADGE_OPEN);
        push_escaped_html(&mut out, page.get_section());
        out.push_str(HTML_BADGE_CLOSE);
        push_escaped_html(&mut out, page.get_title());
        out.push_str(HTML_H1_CLOSE);
        if should_render_lead(page) {
            out.push_str(HTML_LEAD_OPEN);
            push_escaped_html(&mut out, page.get_summary());
            out.push_str(HTML_P_CLOSE);
        }
    }
    if has_toc {
        out.push_str(HTML_TOC_DISCLOSURE_PREFIX);
        push_escaped_html(&mut out, site.resolved_toc_label());
        out.push_str(HTML_TOC_DISCLOSURE_MID);
        render_toc_links(page.get_toc(), &mut out);
        out.push_str(HTML_TOC_DISCLOSURE_CLOSE);
    }
    if !is_locked {
        if !page.get_markdown_body().is_empty() {
            render_markdown_body_html(page, base, options.get_clean_urls(), &mut out);
        } else {
            render_fallback_blocks_html(page, base, &mut out);
        }
    }
    if !page.get_is_home() {
        render_pager_nav(
            site,
            ctx.get_prev_page(),
            ctx.get_next_page(),
            base,
            options.get_clean_urls(),
            &mut out,
        );
    }
    render_footer_html(ctx, &mut out);
    if has_toc {
        out.push_str(HTML_TOC_PREFIX);
        push_escaped_html(&mut out, site.resolved_toc_label());
        out.push_str(HTML_DIV_CLOSE);
        render_toc_links(page.get_toc(), &mut out);
        out.push_str(HTML_TOC_CLOSE);
    }
    out.push_str(HTML_SHELL_CLOSE);
    render_page_scripts(ctx, &mut out);
    out
}

/// Filters static sidebar entries strictly to the active top-level project when inside a multi-project directory.
///
/// # Arguments
///
/// - `&'a [SidebarNavEntry<'a>]` - All pre-escaped site sidebar entries.
/// - `&DocPage` - Active page being rendered.
/// - `&[DocCatalogNode]` - Precomputed directory catalog tree.
///
/// # Returns
///
/// - `Vec<&'a SidebarNavEntry<'a>>` - Scoped sidebar entries for the active project or standalone root pages.
fn filter_sidebar_entries_for_page<'a>(
    sidebar_entries: &'a [SidebarNavEntry<'a>],
    page: &DocPage,
    catalog: &[DocCatalogNode],
) -> Vec<&'a SidebarNavEntry<'a>> {
    let active_route: &str = page.get_route();
    let first_seg: Option<&str> = active_route
        .trim_start_matches('/')
        .split('/')
        .next()
        .filter(|seg: &&str| !seg.is_empty());
    let first_seg_slug: Option<String> = first_seg
        .map(DocCatalogNode::slugify_key_path)
        .filter(|seg: &String| !seg.is_empty());
    let project_node: Option<&DocCatalogNode> = catalog.iter().find(|node: &&DocCatalogNode| {
        if !node.get_is_dir() {
            return false;
        }
        let key_slug: String = DocCatalogNode::slugify_key_path(node.get_key());
        let seg_matched: bool = first_seg.is_some_and(|seg: &str| {
            seg.eq_ignore_ascii_case(node.get_key().as_str())
                || first_seg_slug
                    .as_deref()
                    .is_some_and(|slug: &str| slug == key_slug.as_str())
        });
        node.contains_route(active_route) || seg_matched
    });
    if let Some(proj_node) = project_node {
        let proj_slug: String = DocCatalogNode::slugify_key_path(proj_node.get_key());
        let prefix: String = format!("/{proj_slug}/");
        let exact: String = format!("/{proj_slug}");
        return sidebar_entries
            .iter()
            .filter(|entry: &&SidebarNavEntry<'a>| {
                let route: &str = entry.get_route();
                proj_node.contains_route(route)
                    || (!proj_slug.is_empty()
                        && (route == exact.as_str() || route.starts_with(prefix.as_str())))
            })
            .collect();
    }
    sidebar_entries
        .iter()
        .filter(|entry: &&SidebarNavEntry<'a>| {
            let route: &str = entry.get_route();
            route != ROOT_ROUTE_STR && !route.trim_start_matches('/').contains('/')
        })
        .collect()
}

/// Selects the first non-root documentation entry for each section for site-wide mobile navigation.
///
/// # Arguments
///
/// - `&'a [SidebarNavEntry<'a>]` - All pre-escaped site sidebar entries.
///
/// # Returns
///
/// - `Vec<&'a SidebarNavEntry<'a>>` - Primary section destination entries.
fn primary_sidebar_entries<'a>(
    sidebar_entries: &'a [SidebarNavEntry<'a>],
) -> Vec<&'a SidebarNavEntry<'a>> {
    let mut seen_sections: HashSet<&'a str> = HashSet::new();
    let mut result: Vec<&'a SidebarNavEntry<'a>> = Vec::new();
    for entry in sidebar_entries.iter() {
        if entry.get_route() == ROOT_ROUTE_STR {
            continue;
        }
        if seen_sections.insert(entry.get_section()) {
            result.push(entry);
        }
    }
    result
}

/// Renders scoped sidebar links into `out`, computing section headers dynamically on the filtered slice.
///
/// # Arguments
///
/// - `&[&SidebarNavEntry<'_>]` - Scoped sidebar entries for the active project.
/// - `&str` - Canonical route of the currently active page.
/// - `&mut String` - HTML output buffer.
fn render_sidebar_nav_scoped(
    sidebar_entries: &[&SidebarNavEntry<'_>],
    active_route: &str,
    out: &mut String,
) {
    let mut current_section: Option<&str> = None;
    for &entry in sidebar_entries.iter() {
        let sec: &str = entry.get_section();
        if current_section != Some(sec) {
            current_section = Some(sec);
            out.push_str(HTML_SEC_OPEN);
            push_escaped_html(out, sec);
            out.push_str(HTML_SEC_CLOSE);
        }
        if entry.get_route() == active_route {
            out.push_str(HTML_NAV_LINK_ACTIVE_OPEN);
        } else {
            out.push_str(HTML_NAV_LINK_OPEN);
        }
        out.push_str(entry.get_link_tail_html());
    }
}

/// Counts readable pages inside a catalog tree node recursively for static HTML badges, skipping `index: false` directory indexes.
///
/// # Arguments
///
/// - `&DocCatalogNode` - Root catalog tree node to inspect.
///
/// # Returns
///
/// - `usize` - Total readable page count beneath `node`.
fn count_static_catalog_pages(node: &DocCatalogNode) -> usize {
    let own: usize = usize::from(
        node.get_has_own_content()
            && node.try_get_route().is_some()
            && (!node.get_is_dir() || !node.get_index_disabled()),
    );
    let sub: usize = node
        .get_children()
        .iter()
        .map(count_static_catalog_pages)
        .sum();
    own + sub
}

/// Renders recursive collapsible static HTML directory tree nodes into `out`, keeping level-1 branches collapsed by default.
///
/// # Arguments
///
/// - `&[DocCatalogNode]` - Catalog tree slice to render.
/// - `usize` - Nesting depth (`0` for root level).
/// - `&str` - Normalized base URL prefix without trailing slash.
/// - `bool` - Whether generated links use clean directory URLs.
/// - `&mut String` - Destination HTML output buffer.
fn render_home_directory_tree_nodes_html(
    nodes: &[DocCatalogNode],
    depth: usize,
    base: &str,
    clean_urls: bool,
    out: &mut String,
) {
    for node in nodes.iter() {
        if depth == 0
            && !node.get_is_dir()
            && node.try_get_route().as_deref() == Some(ROOT_ROUTE_STR)
        {
            continue;
        }
        let target_opt: Option<&str> =
            if !node.get_is_dir() || (node.get_has_own_content() && !node.get_index_disabled()) {
                node.try_get_route()
                    .as_deref()
                    .or_else(|| node.try_get_first_child_route().as_deref())
            } else {
                node.try_get_first_child_route()
                    .as_deref()
                    .or_else(|| node.try_get_route().as_deref())
            };
        if node.get_is_dir() && !node.get_children().is_empty() {
            let page_count: usize = count_static_catalog_pages(node);
            out.push_str(HTML_DIR_TREE_ITEM_OPEN);
            out.push_str(HTML_DIR_TREE_BRANCH_OPEN);
            if let Some(target) = target_opt {
                let href: String = href_for_route_with_clean_urls(base, target, clean_urls);
                out.push_str(HTML_DIR_TREE_LINK_OPEN);
                push_escaped_html(out, &href);
                out.push_str(HTML_LINK_MID);
                push_escaped_html(out, node.get_title());
                out.push_str(HTML_LINK_CLOSE);
            } else {
                out.push_str(HTML_DIR_TREE_LABEL_OPEN);
                push_escaped_html(out, node.get_title());
                out.push_str(HTML_SPAN_CLOSE);
            }
            if page_count > 0 {
                out.push_str(HTML_DIR_TREE_BADGE_OPEN);
                let _ = write!(out, "{page_count}");
                out.push_str(HTML_SPAN_CLOSE);
            }
            out.push_str(HTML_DIR_TREE_CHILDREN_OPEN);
            render_home_directory_tree_nodes_html(
                node.get_children(),
                depth + 1,
                base,
                clean_urls,
                out,
            );
            out.push_str(HTML_DIR_TREE_BRANCH_CLOSE);
        } else if let Some(target) = target_opt {
            let href: String = href_for_route_with_clean_urls(base, target, clean_urls);
            out.push_str(HTML_DIR_TREE_ITEM_OPEN);
            out.push_str(HTML_DIR_TREE_LEAF_OPEN);
            push_escaped_html(out, &href);
            out.push_str(HTML_LINK_MID);
            push_escaped_html(out, node.get_title());
            out.push_str(HTML_LINK_CLOSE);
            out.push_str(HTML_LI_CLOSE);
        }
    }
}

/// Renders the static HTML home page directory as a collapsible tree (instead of cards) when any non-root entry exists.
///
/// # Arguments
///
/// - `&[DocCatalogNode]` - Top-level catalog tree nodes.
/// - `&str` - Normalized base URL prefix without trailing slash.
/// - `bool` - Whether generated links use clean directory URLs.
/// - `&mut String` - Destination HTML output buffer.
fn render_home_directory_tree_html(
    catalog: &[DocCatalogNode],
    base: &str,
    clean_urls: bool,
    out: &mut String,
) {
    let has_entries: bool = catalog.iter().any(|node: &DocCatalogNode| {
        node.get_is_dir() || node.try_get_route().as_deref() != Some(ROOT_ROUTE_STR)
    });
    if !has_entries {
        return;
    }
    out.push_str(HTML_DIR_TREE_OPEN);
    render_home_directory_tree_nodes_html(catalog, 0, base, clean_urls, out);
    out.push_str(HTML_DIR_TREE_CLOSE);
}

/// Appends static HTML directory list items for one catalog subtree into `out` with nested hierarchy indentation.
///
/// # Arguments
///
/// - `&DocCatalogNode` - Catalog tree node to emit.
/// - `usize` - Nesting depth beneath the project card.
/// - `&str` - Normalized base URL prefix without trailing slash.
/// - `bool` - Whether generated links use clean directory URLs.
/// - `&mut String` - Destination HTML output buffer.
fn render_directory_node_items_html(
    node: &DocCatalogNode,
    depth: usize,
    base: &str,
    clean_urls: bool,
    out: &mut String,
) {
    let target_opt: Option<&str> =
        if !node.get_is_dir() || (node.get_has_own_content() && !node.get_index_disabled()) {
            node.try_get_route()
                .as_deref()
                .or_else(|| node.try_get_first_child_route().as_deref())
        } else {
            node.try_get_first_child_route()
                .as_deref()
                .or_else(|| node.try_get_route().as_deref())
        };
    if let Some(target) = target_opt {
        let href: String = href_for_route_with_clean_urls(base, target, clean_urls);
        if depth > 0 {
            out.push_str(HTML_DIR_SUB_OPEN);
        } else if !node.get_children().is_empty() {
            out.push_str(HTML_DIR_GROUP_OPEN);
        } else {
            out.push_str(HTML_LI_OPEN);
        }
        out.push_str(HTML_A_HREF_OPEN);
        push_escaped_html(out, &href);
        out.push_str(HTML_LINK_MID);
        push_escaped_html(out, node.get_title());
        out.push_str(HTML_LINK_CLOSE);
        out.push_str(HTML_LI_CLOSE);
    }
    for child in node.get_children().iter() {
        render_directory_node_items_html(child, depth + 1, base, clean_urls, out);
    }
}

/// Appends a styled collapsible static HTML directory card for one top-level catalog node into `out`.
///
/// # Arguments
///
/// - `&DocCatalogNode` - Top-level catalog directory or standalone node.
/// - `&str` - Normalized base URL prefix without trailing slash.
/// - `bool` - Whether the collapsible card starts expanded by default.
/// - `bool` - Whether generated links use clean directory URLs.
/// - `&mut String` - Destination HTML output buffer.
fn render_directory_card_html(
    node: &DocCatalogNode,
    base: &str,
    default_open: bool,
    clean_urls: bool,
    out: &mut String,
) {
    let target_opt: Option<&str> =
        if !node.get_is_dir() || (node.get_has_own_content() && !node.get_index_disabled()) {
            node.try_get_route()
                .as_deref()
                .or_else(|| node.try_get_first_child_route().as_deref())
        } else {
            node.try_get_first_child_route()
                .as_deref()
                .or_else(|| node.try_get_route().as_deref())
        };
    let page_count: usize = count_static_catalog_pages(node);
    out.push_str(if default_open {
        HTML_DIR_CARD_OPEN
    } else {
        HTML_DIR_CARD_COLLAPSED_OPEN
    });
    if let Some(target) = target_opt {
        let href: String = href_for_route_with_clean_urls(base, target, clean_urls);
        out.push_str(HTML_A_HREF_OPEN);
        push_escaped_html(out, &href);
        out.push_str(HTML_LINK_MID);
        push_escaped_html(out, node.get_title());
        out.push_str(HTML_LINK_CLOSE);
    } else {
        push_escaped_html(out, node.get_title());
    }
    if page_count > 0 {
        out.push_str(HTML_DIR_BADGE_OPEN);
        let _: fmt::Result = write!(out, "{page_count}");
        out.push_str(HTML_SPAN_CLOSE);
    }
    out.push_str(HTML_DIR_CARD_LIST_OPEN);
    if node.get_children().is_empty() {
        render_directory_node_items_html(node, 0, base, clean_urls, out);
    } else {
        for child in node.get_children().iter() {
            render_directory_node_items_html(child, 0, base, clean_urls, out);
        }
    }
    out.push_str(HTML_DIR_CARD_CLOSE);
}

/// Renders the standalone static HTML full-directory page (`directory.html`) without a left sidebar.
///
/// # Arguments
///
/// - `&PageRenderContext<'_>` - Shared site and build options context.
///
/// # Returns
///
/// - `String` - Complete static HTML document for `/directory`.
fn render_directory_page_html(ctx: &PageRenderContext<'_>) -> String {
    let site: &DocSite = ctx.get_site();
    let options: &DocsBuildOptions = ctx.get_options();
    let base: &str = ctx.get_effective_base();
    let mut out: String = String::with_capacity(16384 + ctx.get_search_json_compact().len());
    render_html_head(
        site,
        HTML_DIR_TITLE,
        base,
        ctx.get_site_title_escaped(),
        &mut out,
    );
    render_topbar_html(ctx, &mut out);
    let mobile_entries: Vec<&SidebarNavEntry<'_>> =
        primary_sidebar_entries(ctx.get_sidebar_entries());
    render_mobile_nav(ctx, DOCS_DIRECTORY_ROUTE, &mobile_entries, &mut out);
    out.push_str(HTML_SHELL_NO_SIDEBAR_OPEN);
    out.push_str(HTML_MAIN_OPEN);
    out.push_str(HTML_BADGE_OPEN);
    out.push_str(ctx.get_site_title_escaped());
    out.push_str(HTML_BADGE_CLOSE);
    out.push_str(HTML_DIR_TITLE);
    out.push_str(HTML_H1_CLOSE);
    out.push_str(HTML_LEAD_OPEN);
    out.push_str(HTML_DIR_SUBTITLE);
    out.push_str(HTML_P_CLOSE);
    out.push_str(HTML_DIR_FILTER_INPUT);
    out.push_str(HTML_DIR_GRID_OPEN);
    let dir_project_count: usize = ctx
        .get_catalog_tree()
        .iter()
        .filter(|node: &&DocCatalogNode| node.get_is_dir())
        .count();
    let dir_default_open: bool = dir_project_count <= 6 && site.get_pages().len() <= 40;
    for node in ctx.get_catalog_tree().iter() {
        if node.try_get_route().as_deref() == Some(ROOT_ROUTE_STR) && !node.get_is_dir() {
            continue;
        }
        render_directory_card_html(
            node,
            base,
            dir_default_open,
            options.get_clean_urls(),
            &mut out,
        );
    }
    out.push_str(HTML_DIV_CLOSE);
    render_footer_html(ctx, &mut out);
    out.push_str(HTML_SHELL_CLOSE);
    render_page_scripts(ctx, &mut out);
    out
}

/// Renders previous and next pagination cards when either neighbor exists.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site supplying localized pager labels.
/// - `Option<&DocPage>` - Previous page in reading order.
/// - `Option<&DocPage>` - Next page in reading order.
/// - `&str` - Normalized base URL without trailing slash.
/// - `bool` - Whether generated links use clean directory URLs.
/// - `&mut String` - HTML output buffer.
fn render_pager_nav(
    site: &DocSite,
    prev_page: Option<&DocPage>,
    next_page: Option<&DocPage>,
    base: &str,
    clean_urls: bool,
    out: &mut String,
) {
    if prev_page.is_none() && next_page.is_none() {
        return;
    }
    out.push_str(HTML_PAGER_OPEN);
    if let Some(prev) = prev_page {
        out.push_str(HTML_PAGER_PREV_OPEN);
        let prev_href: String = href_for_route_with_clean_urls(base, prev.get_route(), clean_urls);
        push_escaped_html(out, &prev_href);
        out.push_str(HTML_PAGER_LABEL_OPEN);
        push_escaped_html(out, site.resolved_prev_label());
        out.push_str(HTML_PAGER_TITLE_OPEN);
        push_escaped_html(out, prev.get_title());
        out.push_str(HTML_PAGER_CARD_CLOSE);
    } else {
        out.push_str(HTML_PAGER_EMPTY);
    }
    if let Some(next) = next_page {
        out.push_str(HTML_PAGER_NEXT_OPEN);
        let next_href: String = href_for_route_with_clean_urls(base, next.get_route(), clean_urls);
        push_escaped_html(out, &next_href);
        out.push_str(HTML_PAGER_LABEL_OPEN);
        push_escaped_html(out, site.resolved_next_label());
        out.push_str(HTML_PAGER_TITLE_OPEN);
        push_escaped_html(out, next.get_title());
        out.push_str(HTML_PAGER_CARD_CLOSE);
    } else {
        out.push_str(HTML_PAGER_EMPTY);
    }
    out.push_str(HTML_PAGER_CLOSE);
}

/// Returns `true` when `page.summary` is non-empty and does not duplicate the first body paragraph.
///
/// # Arguments
///
/// - `&DocPage` - Candidate documentation page.
///
/// # Returns
///
/// - `bool` - Whether a separate `<p class="lead">` should be rendered.
fn should_render_lead(page: &DocPage) -> bool {
    let summary: &str = page.get_summary().trim();
    if summary.is_empty() {
        return false;
    }
    let first_prose: Option<&str> =
        page.get_blocks()
            .iter()
            .find_map(|blue_val: &DocBlock| match blue_val {
                DocBlock::Paragraph(point_val) | DocBlock::BlockQuote(point_val) => {
                    Some(point_val.trim())
                }
                _ => None,
            });
    first_prose != Some(summary)
}

/// Computes the uppercase single-character brand monogram for the topbar badge.
///
/// # Arguments
///
/// - `&str` - Site brand title.
///
/// # Returns
///
/// - `char` - Uppercase alphanumeric initial or `'E'`.
fn brand_monogram(title: &str) -> char {
    title
        .chars()
        .find(|ch: &char| ch.is_alphanumeric())
        .and_then(|ch: char| ch.to_uppercase().next())
        .unwrap_or(DEFAULT_BRAND_MONOGRAM)
}

/// Parses a Markdown fenced code line prefix (`>= 3` backticks or tildes) and its remainder info string.
///
/// # Arguments
///
/// - `&str` - Trimmed source line.
///
/// # Returns
///
/// - `Option<(u8, usize, &str)>` - Tuple `(fence_byte, run_len, info_tail)` when the line starts with a fence run.
fn parse_code_fence_line(trimmed: &str) -> Option<(u8, usize, &str)> {
    let first: u8 = *trimmed.as_bytes().first()?;
    if first != BYTE_BACKTICK && first != BYTE_TILDE {
        return None;
    }
    let run_len: usize = trimmed
        .bytes()
        .take_while(|byte: &u8| *byte == first)
        .count();
    if run_len < 3 {
        return None;
    }
    let info: &str = trimmed.get(run_len..).unwrap_or_default();
    Some((first, run_len, info))
}

/// Updates fenced code block tracking state for a single Markdown line, ignoring single-line inline backtick/tilde spans.
///
/// # Arguments
///
/// - `&str` - Trimmed Markdown line.
/// - `&mut Option<(u8, usize)>` - Active opening fence `(byte, min_len)` state.
fn update_code_fence_state(trimmed: &str, active_fence: &mut Option<(u8, usize)>) {
    let Some((fence_ch, run_len, info)) = parse_code_fence_line(trimmed) else {
        return;
    };
    if let Some((open_ch, open_len)) = *active_fence {
        if fence_ch == open_ch && run_len >= open_len && info.trim().is_empty() {
            *active_fence = None;
        }
        return;
    }
    if fence_ch == BYTE_BACKTICK && info.contains('`') {
        return;
    }
    if fence_ch == BYTE_TILDE && info.trim().len() > 3 && info.trim().ends_with(FENCE_TILDE) {
        return;
    }
    *active_fence = Some((fence_ch, run_len));
}

/// Parses a `::: kind [title]` container opener suffix after leading colons.
///
/// # Arguments
///
/// - `&str` - Remainder of the line following leading colons (`>= 3`).
///
/// # Returns
///
/// - `Option<(&'static str, &'static str, &str)>` - Normalized `(kind, default_title, custom_title)` when recognized.
fn parse_callout_opener(after_colons: &str) -> Option<(&'static str, &'static str, &str)> {
    let spec: &str = after_colons.trim();
    if spec.is_empty() {
        return None;
    }
    let (raw_kind, custom_title): (&str, &str) = match spec.find(char::is_whitespace) {
        Some(pos) => (
            SafeSync::utf8_prefix(spec, pos),
            spec.get(pos..).unwrap_or_default().trim(),
        ),
        None => (spec, ""),
    };
    let normalized: Option<(&'static str, &'static str)> =
        if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_TIP) {
            Some((CALLOUT_KIND_TIP, CALLOUT_TITLE_TIP))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_WARNING) {
            Some((CALLOUT_KIND_WARNING, CALLOUT_TITLE_WARNING))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_DANGER) {
            Some((CALLOUT_KIND_DANGER, CALLOUT_TITLE_DANGER))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_INFO) {
            Some((CALLOUT_KIND_INFO, CALLOUT_TITLE_INFO))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_NOTE) {
            Some((CALLOUT_KIND_NOTE, CALLOUT_TITLE_NOTE))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_IMPORTANT) {
            Some((CALLOUT_KIND_IMPORTANT, CALLOUT_TITLE_IMPORTANT))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_CAUTION) {
            Some((CALLOUT_KIND_CAUTION, CALLOUT_TITLE_CAUTION))
        } else if raw_kind.eq_ignore_ascii_case(CALLOUT_KIND_DETAILS) {
            Some((CALLOUT_KIND_DETAILS, CALLOUT_TITLE_DETAILS))
        } else {
            None
        };
    normalized.map(|(kind, default_title): (&'static str, &'static str)| {
        (kind, default_title, custom_title)
    })
}

/// Collects CommonMark link reference definitions (`[label]: url`) and synthetic footnote stubs (`[^label]: .`) outside fenced code blocks so container splits preserve both reference links and footnote references.
///
/// # Arguments
///
/// - `&str` - Raw Markdown document body.
///
/// # Returns
///
/// - `String` - Newline-joined link reference definitions and synthetic footnote stubs.
fn collect_markdown_ref_defs(body: &str) -> String {
    let mut defs: String = String::new();
    let mut active_fence: Option<(u8, usize)> = None;
    for line in body.lines() {
        let trimmed: &str = line.trim();
        update_code_fence_state(trimmed, &mut active_fence);
        if active_fence.is_some() {
            continue;
        }
        let leading_spaces: usize = line.bytes().take_while(|byte: &u8| *byte == b' ').count();
        if leading_spaces > 3 {
            continue;
        }
        let rest: &str = line.get(leading_spaces..).unwrap_or_default();
        if let Some(after_open) = rest.strip_prefix('[')
            && let Some(close_pos) = after_open.find("]:")
            && close_pos > 0
        {
            if let Some(fn_label) = after_open
                .get(..close_pos)
                .and_then(|s: &str| s.strip_prefix('^'))
            {
                if !fn_label.is_empty() {
                    let _: fmt::Result = writeln!(defs, "[^{fn_label}]: .");
                }
            } else {
                let dest: &str = after_open.get(close_pos + 2..).unwrap_or_default().trim();
                if !dest.is_empty() {
                    defs.push_str(rest);
                    defs.push('\n');
                }
            }
        }
    }
    defs
}

/// Renders Markdown text recursively through custom container splitting while propagating link reference definitions.
///
/// # Arguments
///
/// - `&str` - Markdown body or inner callout chunk.
/// - `&str` - Collected link reference definitions appended to split chunks.
/// - `&mut MarkdownRenderState<'_>` - Mutable page rendering state and HTML output buffer.
fn render_markdown_segments(body: &str, refs_suffix: &str, state: &mut MarkdownRenderState<'_>) {
    if !body.contains(CALLOUT_FENCE) {
        if refs_suffix.is_empty() {
            render_markdown_chunk(body, body.len(), state);
        } else {
            let combined: String = format!("{body}\n\n{refs_suffix}");
            render_markdown_chunk(&combined, body.len(), state);
        }
        return;
    }
    let segments: Vec<BodySegment> = split_custom_containers(body);
    for seg in segments.into_iter() {
        match seg {
            BodySegment::Markdown(md) => {
                if refs_suffix.is_empty() {
                    render_markdown_chunk(&md, md.len(), state);
                } else {
                    let combined: String = format!("{md}\n\n{refs_suffix}");
                    render_markdown_chunk(&combined, md.len(), state);
                }
            }
            BodySegment::Callout { kind, title, body } => {
                if kind == CALLOUT_KIND_DETAILS {
                    state.out.push_str(HTML_CALLOUT_DETAILS_OPEN);
                    push_escaped_html(state.out, &title);
                    state.out.push_str(HTML_SUMMARY_CLOSE);
                    render_markdown_segments(&body, refs_suffix, state);
                    state.out.push_str(HTML_DETAILS_CLOSE);
                } else {
                    state.out.push_str(HTML_CALLOUT_DIV_OPEN);
                    push_escaped_html(state.out, &kind);
                    state.out.push_str(HTML_CALLOUT_TITLE_MID);
                    push_escaped_html(state.out, &title);
                    state.out.push_str(HTML_DIV_CLOSE);
                    render_markdown_segments(&body, refs_suffix, state);
                    state.out.push_str(HTML_DIV_CLOSE);
                }
            }
        }
    }
}

/// Renders full-fidelity Markdown HTML preserving inline formatting, links, images, lists, tables, code blocks, and custom containers.
///
/// # Arguments
///
/// - `&DocPage` - Parsed page carrying raw Markdown body text.
/// - `&str` - Normalized base URL prefix.
/// - `bool` - Whether generated links use clean directory URLs.
/// - `&mut String` - HTML output buffer.
fn render_markdown_body_html(page: &DocPage, base: &str, clean_urls: bool, out: &mut String) {
    let body_raw: &str = page.get_markdown_body();
    let mut state: MarkdownRenderState<'_> = MarkdownRenderState {
        page,
        base,
        clean_urls,
        seen_slugs: BTreeMap::new(),
        skipped_title_h1: false,
        diagram_counter: 0,
        out,
    };
    if !body_raw.contains(CALLOUT_FENCE) {
        render_markdown_chunk(body_raw, body_raw.len(), &mut state);
        return;
    }
    let refs_suffix: String = collect_markdown_ref_defs(body_raw);
    render_markdown_segments(body_raw, &refs_suffix, &mut state);
}

/// Splits VuePress-style `::: kind [title]` custom containers while tracking fenced code blocks and nested containers.
///
/// # Arguments
///
/// - `&str` - Raw Markdown document body.
///
/// # Returns
///
/// - `Vec<BodySegment>` - Ordered plain Markdown and callout segments.
fn split_custom_containers(body: &str) -> Vec<BodySegment> {
    let mut segments: Vec<BodySegment> = Vec::new();
    let mut plain: String = String::new();
    let mut active: Option<(String, String, String, usize)> = None;
    let mut active_fence: Option<(u8, usize)> = None;
    for line in body.lines() {
        let trimmed: &str = line.trim();
        let was_in_fence: bool = active_fence.is_some();
        update_code_fence_state(trimmed, &mut active_fence);
        let in_fence: bool = was_in_fence || active_fence.is_some();
        let colon_len: usize = trimmed
            .bytes()
            .take_while(|byte: &u8| *byte == BYTE_COLON)
            .count();
        if let Some((kind, title, inner, nested_depth)) = active.as_mut() {
            if !in_fence && colon_len >= 3 {
                let after: &str = trimmed.get(colon_len..).unwrap_or_default();
                if after.trim().is_empty() {
                    if *nested_depth > 0 {
                        *nested_depth -= 1;
                        inner.push_str(line);
                        inner.push('\n');
                        continue;
                    }
                    let done_kind: String = take(kind);
                    let done_title: String = take(title);
                    let done_body: String = take(inner);
                    active = None;
                    segments.push(BodySegment::Callout {
                        kind: done_kind,
                        title: done_title,
                        body: done_body,
                    });
                    continue;
                }
                if parse_callout_opener(after).is_some() {
                    *nested_depth += 1;
                }
            }
            inner.push_str(line);
            inner.push('\n');
            continue;
        }
        if !in_fence
            && colon_len >= 3
            && let Some((kind_str, default_title, custom_title)) =
                parse_callout_opener(trimmed.get(colon_len..).unwrap_or_default())
        {
            if !plain.is_empty() {
                segments.push(BodySegment::Markdown(take(&mut plain)));
            }
            let title: String = if custom_title.is_empty() {
                default_title.to_string()
            } else {
                custom_title.to_string()
            };
            active = Some((kind_str.to_string(), title, String::new(), 0));
            continue;
        }
        plain.push_str(line);
        plain.push('\n');
    }
    if let Some((kind, title, inner, _)) = active {
        segments.push(BodySegment::Callout {
            kind,
            title,
            body: inner,
        });
    }
    if !plain.is_empty() {
        segments.push(BodySegment::Markdown(plain));
    }
    segments
}

/// Renders a single Markdown chunk through `pulldown_cmark` into semantic, XSS-safe HTML.
///
/// # Arguments
///
/// - `&str` - Markdown chunk text (optionally followed by synthetic reference definitions).
/// - `usize` - Byte length of the original Markdown chunk before any appended synthetic suffix.
/// - `&mut MarkdownRenderState<'_>` - Mutable page rendering state and HTML output buffer.
fn render_markdown_chunk(chunk: &str, original_len: usize, state: &mut MarkdownRenderState<'_>) {
    let md_opts: Options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_MATH
        | Options::ENABLE_GFM
        | Options::ENABLE_DEFINITION_LIST
        | Options::ENABLE_SUPERSCRIPT
        | Options::ENABLE_SUBSCRIPT;
    let parser: Parser<'_> = Parser::new_ext(chunk, md_opts);
    let mut active_heading: Option<(u8, Option<String>, String, String, String)> = None;
    let mut heading_image: Option<(String, String, String)> = None;
    let mut active_code: Option<(String, String)> = None;
    let mut active_image: Option<(String, String, String)> = None;
    let mut table_alignments: Vec<Alignment> = Vec::new();
    let mut blockquote_alerts: Vec<bool> = Vec::new();
    let mut in_table_head: bool = false;
    let mut cell_index: usize = 0;
    let mut pending_text: String = String::new();
    for (event, range) in parser.into_offset_iter() {
        if range.start >= original_len {
            continue;
        }
        if let Some((_, _, ref mut heading_html, ref mut heading_plain, ref mut heading_pending)) =
            active_heading
        {
            if let Some((_, _, ref mut img_alt)) = heading_image {
                match event {
                    pulldown_cmark::Event::End(TagEnd::Image) => {
                        if let Some((src, title, alt)) = heading_image.take()
                            && let Some(resolved) = resolve_asset_src(state.base, state.page, &src)
                        {
                            heading_html.push_str(HTML_IMG_SRC_OPEN);
                            push_escaped_html(heading_html, &resolved);
                            heading_html.push_str(HTML_IMG_ALT_MID);
                            push_escaped_html(heading_html, alt.trim());
                            if !title.is_empty() {
                                heading_html.push_str(HTML_IMG_TITLE_MID);
                                push_escaped_html(heading_html, &title);
                            }
                            heading_html.push_str(HTML_IMG_LAZY_CLOSE);
                        }
                    }
                    pulldown_cmark::Event::Text(text) | pulldown_cmark::Event::Code(text) => {
                        img_alt.push_str(&text);
                        heading_plain.push_str(&text);
                    }
                    pulldown_cmark::Event::SoftBreak | pulldown_cmark::Event::HardBreak => {
                        img_alt.push(' ');
                        heading_plain.push(' ');
                    }
                    _ => {}
                }
                continue;
            }
            if let pulldown_cmark::Event::Text(text) = event {
                heading_plain.push_str(&text);
                heading_pending.push_str(&text);
                continue;
            }
            if !heading_pending.is_empty() {
                render_extended_inline_text_html(heading_pending, heading_html);
                heading_pending.clear();
            }
            match event {
                pulldown_cmark::Event::End(TagEnd::Heading(_)) => {
                    if let Some((level, custom_id, inner_html, plain, _)) = active_heading.take() {
                        let trimmed_plain: &str = plain.trim();
                        if !trimmed_plain.is_empty() {
                            let raw_slug: String = custom_id
                                .map(|text_value: String| slugify(&text_value))
                                .filter(|label_str: &String| !label_str.is_empty())
                                .unwrap_or_else(|| slugify(trimmed_plain));
                            let slug: String = deduplicate_slug(raw_slug, &mut state.seen_slugs);
                            let skip_promoted_h2: bool = level == 2
                                && !state.page.get_blocks().is_empty()
                                && !state.page.get_toc().iter().any(|item: &DocTocItem| {
                                    item.get_level() == 2 && item.get_slug() == &slug
                                });
                            if (level == 1 || skip_promoted_h2)
                                && !state.skipped_title_h1
                                && state.seen_slugs.len() == 1
                                && trimmed_plain.eq_ignore_ascii_case(state.page.get_title().trim())
                            {
                                state.skipped_title_h1 = true;
                            } else {
                                let tag_lvl: u8 = level.clamp(2, 6);
                                let _: fmt::Result =
                                    write!(state.out, "<h{tag_lvl}{HTML_HEADING_ID_MID}");
                                push_escaped_html(state.out, &slug);
                                state.out.push_str(HTML_LINK_MID);
                                state.out.push_str(&inner_html);
                                state.out.push_str(HTML_ANCHOR_MID);
                                push_escaped_html(state.out, &slug);
                                state.out.push_str(HTML_ANCHOR_CLOSE);
                                let _: fmt::Result = write!(state.out, "</h{tag_lvl}>");
                            }
                        }
                    }
                }
                pulldown_cmark::Event::Code(text) => {
                    heading_plain.push_str(&text);
                    heading_html.push_str(HTML_INLINE_CODE_OPEN);
                    push_escaped_html(heading_html, &text);
                    heading_html.push_str(HTML_INLINE_CODE_CLOSE);
                }
                pulldown_cmark::Event::InlineMath(math) => {
                    heading_plain.push_str(&math);
                    let formatted: String = EuvMarkdown::format_latex_math(&math);
                    heading_html.push_str(HTML_MATH_INLINE_OPEN);
                    push_escaped_html(heading_html, &formatted);
                    heading_html.push_str(HTML_MATH_INLINE_CLOSE);
                }
                pulldown_cmark::Event::Start(Tag::Link {
                    dest_url, title, ..
                }) => {
                    let resolved: String =
                        resolve_link_href(state.base, state.page, &dest_url, state.clean_urls);
                    let external: bool = is_external_url(&resolved);
                    heading_html.push_str(HTML_A_HREF_OPEN);
                    push_escaped_html(heading_html, &resolved);
                    heading_html.push('"');
                    if !title.is_empty() {
                        heading_html.push_str(HTML_TITLE_ATTR_OPEN);
                        push_escaped_html(heading_html, &title);
                        heading_html.push('"');
                    }
                    if external {
                        heading_html.push_str(HTML_EXTERNAL_LINK_ATTRS);
                    }
                    heading_html.push('>');
                }
                pulldown_cmark::Event::End(TagEnd::Link) => heading_html.push_str(HTML_LINK_CLOSE),
                pulldown_cmark::Event::Start(Tag::Image {
                    dest_url, title, ..
                }) => {
                    heading_image =
                        Some((dest_url.into_string(), title.into_string(), String::new()));
                }
                pulldown_cmark::Event::Start(Tag::Strong) => {
                    heading_html.push_str(HTML_STRONG_OPEN)
                }
                pulldown_cmark::Event::End(TagEnd::Strong) => {
                    heading_html.push_str(HTML_STRONG_CLOSE)
                }
                pulldown_cmark::Event::Start(Tag::Emphasis) => heading_html.push_str(HTML_EM_OPEN),
                pulldown_cmark::Event::End(TagEnd::Emphasis) => {
                    heading_html.push_str(HTML_EM_CLOSE)
                }
                pulldown_cmark::Event::Start(Tag::Strikethrough) => {
                    heading_html.push_str(HTML_DEL_OPEN)
                }
                pulldown_cmark::Event::End(TagEnd::Strikethrough) => {
                    heading_html.push_str(HTML_DEL_CLOSE)
                }
                pulldown_cmark::Event::Start(Tag::Superscript) => {
                    heading_html.push_str(HTML_SUP_OPEN)
                }
                pulldown_cmark::Event::End(TagEnd::Superscript) => {
                    heading_html.push_str(HTML_SUP_CLOSE)
                }
                pulldown_cmark::Event::Start(Tag::Subscript) => {
                    heading_html.push_str(HTML_SUB_OPEN)
                }
                pulldown_cmark::Event::End(TagEnd::Subscript) => {
                    heading_html.push_str(HTML_SUB_CLOSE)
                }
                pulldown_cmark::Event::FootnoteReference(label) => {
                    let fn_slug: String = slugify(&label);
                    heading_html.push_str(HTML_FOOTNOTE_REF_OPEN);
                    push_escaped_html(heading_html, &fn_slug);
                    heading_html.push_str(HTML_FOOTNOTE_REF_MID);
                    push_escaped_html(heading_html, &label);
                    heading_html.push_str(HTML_FOOTNOTE_REF_CLOSE);
                }
                pulldown_cmark::Event::SoftBreak | pulldown_cmark::Event::HardBreak => {
                    heading_plain.push(' ');
                    heading_html.push(' ');
                }
                _ => {}
            }
            continue;
        }
        if let Some((_, ref mut code_buf)) = active_code {
            match event {
                pulldown_cmark::Event::End(TagEnd::CodeBlock) => {
                    if let Some((info, code)) = active_code.take() {
                        let trimmed: &str = code.trim_end_matches('\n');
                        let (lang, title_opt, hl_lines): (String, Option<String>, Vec<usize>) =
                            EuvMarkdown::parse_code_fence_info(&info);
                        if lang.eq_ignore_ascii_case(CODE_LANG_MERMAID) {
                            state.diagram_counter += 1;
                            render_mermaid_svg_html(trimmed, state.diagram_counter, state.out);
                        } else if lang.eq_ignore_ascii_case(CODE_LANG_ECHART)
                            || lang.eq_ignore_ascii_case(CODE_LANG_ECHARTS)
                        {
                            render_echart_svg_html(trimmed, state.out);
                        } else {
                            render_highlighted_code_html_with_meta(
                                &lang,
                                title_opt.as_deref(),
                                &hl_lines,
                                trimmed,
                                state.out,
                            );
                        }
                    }
                }
                pulldown_cmark::Event::Text(text) | pulldown_cmark::Event::Code(text) => {
                    code_buf.push_str(&text)
                }
                pulldown_cmark::Event::SoftBreak | pulldown_cmark::Event::HardBreak => {
                    code_buf.push('\n')
                }
                _ => {}
            }
            continue;
        }
        if let Some((_, _, ref mut alt_buf)) = active_image {
            match event {
                pulldown_cmark::Event::End(TagEnd::Image) => {
                    if let Some((src, title, alt)) = active_image.take()
                        && let Some(resolved) = resolve_asset_src(state.base, state.page, &src)
                    {
                        state.out.push_str(HTML_IMG_SRC_OPEN);
                        push_escaped_html(state.out, &resolved);
                        state.out.push_str(HTML_IMG_ALT_MID);
                        push_escaped_html(state.out, alt.trim());
                        if !title.is_empty() {
                            state.out.push_str(HTML_IMG_TITLE_MID);
                            push_escaped_html(state.out, &title);
                        }
                        state.out.push_str(HTML_IMG_LAZY_CLOSE);
                    }
                }
                pulldown_cmark::Event::Text(text) | pulldown_cmark::Event::Code(text) => {
                    alt_buf.push_str(&text)
                }
                pulldown_cmark::Event::SoftBreak | pulldown_cmark::Event::HardBreak => {
                    alt_buf.push(' ')
                }
                _ => {}
            }
            continue;
        }
        if let pulldown_cmark::Event::Text(text) = event {
            pending_text.push_str(&text);
            continue;
        }
        if !pending_text.is_empty() {
            render_extended_inline_text_html(&pending_text, state.out);
            pending_text.clear();
        }
        match event {
            pulldown_cmark::Event::Start(Tag::Heading { level, id, .. }) => {
                active_heading = Some((
                    heading_level_num(level),
                    id.map(CowStr::into_string),
                    String::new(),
                    String::new(),
                    String::new(),
                ));
            }
            pulldown_cmark::Event::Start(Tag::Paragraph) => state.out.push_str(HTML_P_OPEN),
            pulldown_cmark::Event::End(TagEnd::Paragraph) => state.out.push_str(HTML_P_CLOSE),
            pulldown_cmark::Event::Start(Tag::BlockQuote(kind_opt)) => {
                if let Some(kind) = kind_opt {
                    let (cls, title): (&str, &str) = match kind {
                        BlockQuoteKind::Note => (CALLOUT_KIND_NOTE, CALLOUT_TITLE_NOTE),
                        BlockQuoteKind::Tip => (CALLOUT_KIND_TIP, CALLOUT_TITLE_TIP),
                        BlockQuoteKind::Important => {
                            (CALLOUT_KIND_IMPORTANT, CALLOUT_TITLE_IMPORTANT)
                        }
                        BlockQuoteKind::Warning => (CALLOUT_KIND_WARNING, CALLOUT_TITLE_WARNING),
                        BlockQuoteKind::Caution => (CALLOUT_KIND_CAUTION, CALLOUT_TITLE_CAUTION),
                    };
                    state.out.push_str(HTML_CALLOUT_DIV_OPEN);
                    state.out.push_str(cls);
                    state.out.push_str(HTML_CALLOUT_TITLE_MID);
                    state.out.push_str(title);
                    state.out.push_str(HTML_DIV_CLOSE);
                    blockquote_alerts.push(true);
                } else {
                    state.out.push_str(HTML_QUOTE_OPEN);
                    blockquote_alerts.push(false);
                }
            }
            pulldown_cmark::Event::End(TagEnd::BlockQuote(_)) => {
                if blockquote_alerts.pop().unwrap_or(false) {
                    state.out.push_str(HTML_DIV_CLOSE);
                } else {
                    state.out.push_str(HTML_QUOTE_CLOSE);
                }
            }
            pulldown_cmark::Event::Start(Tag::List(None)) => state.out.push_str(HTML_UL_OPEN),
            pulldown_cmark::Event::Start(Tag::List(Some(start))) => {
                if start == 1 {
                    state.out.push_str(HTML_OL_OPEN);
                } else {
                    state.out.push_str(HTML_OL_START_OPEN);
                    let _: fmt::Result = write!(state.out, "{start}");
                    state.out.push_str(HTML_LINK_MID);
                }
            }
            pulldown_cmark::Event::End(TagEnd::List(ordered)) => {
                if ordered {
                    state.out.push_str(HTML_OL_CLOSE);
                } else {
                    state.out.push_str(HTML_UL_CLOSE);
                }
            }
            pulldown_cmark::Event::Start(Tag::Item) => state.out.push_str(HTML_LI_OPEN),
            pulldown_cmark::Event::End(TagEnd::Item) => state.out.push_str(HTML_LI_CLOSE),
            pulldown_cmark::Event::Start(Tag::Strong) => state.out.push_str(HTML_STRONG_OPEN),
            pulldown_cmark::Event::End(TagEnd::Strong) => state.out.push_str(HTML_STRONG_CLOSE),
            pulldown_cmark::Event::Start(Tag::Emphasis) => state.out.push_str(HTML_EM_OPEN),
            pulldown_cmark::Event::End(TagEnd::Emphasis) => state.out.push_str(HTML_EM_CLOSE),
            pulldown_cmark::Event::Start(Tag::Strikethrough) => state.out.push_str(HTML_DEL_OPEN),
            pulldown_cmark::Event::End(TagEnd::Strikethrough) => state.out.push_str(HTML_DEL_CLOSE),
            pulldown_cmark::Event::Start(Tag::Superscript) => state.out.push_str(HTML_SUP_OPEN),
            pulldown_cmark::Event::End(TagEnd::Superscript) => state.out.push_str(HTML_SUP_CLOSE),
            pulldown_cmark::Event::Start(Tag::Subscript) => state.out.push_str(HTML_SUB_OPEN),
            pulldown_cmark::Event::End(TagEnd::Subscript) => state.out.push_str(HTML_SUB_CLOSE),
            pulldown_cmark::Event::Start(Tag::DefinitionList) => state.out.push_str(HTML_DL_OPEN),
            pulldown_cmark::Event::End(TagEnd::DefinitionList) => state.out.push_str(HTML_DL_CLOSE),
            pulldown_cmark::Event::Start(Tag::DefinitionListTitle) => {
                state.out.push_str(HTML_DT_OPEN)
            }
            pulldown_cmark::Event::End(TagEnd::DefinitionListTitle) => {
                state.out.push_str(HTML_DT_CLOSE)
            }
            pulldown_cmark::Event::Start(Tag::DefinitionListDefinition) => {
                state.out.push_str(HTML_DD_OPEN)
            }
            pulldown_cmark::Event::End(TagEnd::DefinitionListDefinition) => {
                state.out.push_str(HTML_DD_CLOSE)
            }
            pulldown_cmark::Event::Start(Tag::CodeBlock(kind)) => {
                let info: String = match kind {
                    CodeBlockKind::Fenced(tag) => {
                        let content_text: &str = tag.trim();
                        if content_text.is_empty() {
                            DEFAULT_CODE_LABEL.to_string()
                        } else {
                            content_text.to_string()
                        }
                    }
                    CodeBlockKind::Indented => DEFAULT_CODE_LABEL.to_string(),
                };
                active_code = Some((info, String::new()));
            }
            pulldown_cmark::Event::Start(Tag::Link {
                dest_url, title, ..
            }) => {
                let resolved: String =
                    resolve_link_href(state.base, state.page, &dest_url, state.clean_urls);
                let external: bool = is_external_url(&resolved);
                state.out.push_str(HTML_A_HREF_OPEN);
                push_escaped_html(state.out, &resolved);
                state.out.push('"');
                if !title.is_empty() {
                    state.out.push_str(HTML_TITLE_ATTR_OPEN);
                    push_escaped_html(state.out, &title);
                    state.out.push('"');
                }
                if external {
                    state.out.push_str(HTML_EXTERNAL_LINK_ATTRS);
                }
                state.out.push('>');
            }
            pulldown_cmark::Event::End(TagEnd::Link) => state.out.push_str(HTML_LINK_CLOSE),
            pulldown_cmark::Event::Start(Tag::Image {
                dest_url, title, ..
            }) => {
                active_image = Some((dest_url.into_string(), title.into_string(), String::new()));
            }
            pulldown_cmark::Event::Start(Tag::Table(aligns)) => {
                table_alignments = aligns;
                in_table_head = false;
                state.out.push_str(HTML_TABLE_OPEN);
            }
            pulldown_cmark::Event::End(TagEnd::Table) => {
                table_alignments.clear();
                state.out.push_str(HTML_TBODY_CLOSE);
                state.out.push_str(HTML_TABLE_CLOSE);
            }
            pulldown_cmark::Event::Start(Tag::TableHead) => {
                in_table_head = true;
                cell_index = 0;
                state.out.push_str(HTML_THEAD_OPEN);
            }
            pulldown_cmark::Event::End(TagEnd::TableHead) => {
                in_table_head = false;
                state.out.push_str(HTML_THEAD_CLOSE);
                state.out.push_str(HTML_TBODY_OPEN);
            }
            pulldown_cmark::Event::Start(Tag::TableRow) => {
                cell_index = 0;
                state.out.push_str(HTML_TR_OPEN);
            }
            pulldown_cmark::Event::End(TagEnd::TableRow) => state.out.push_str(HTML_TR_CLOSE),
            pulldown_cmark::Event::Start(Tag::TableCell) => {
                let align_attr: &str = match table_alignments.get(cell_index).copied() {
                    Some(Alignment::Center) => HTML_ALIGN_CENTER,
                    Some(Alignment::Right) => HTML_ALIGN_RIGHT,
                    _ => "",
                };
                cell_index += 1;
                if in_table_head {
                    state.out.push_str(HTML_TH_PREFIX);
                } else {
                    state.out.push_str(HTML_TD_PREFIX);
                }
                state.out.push_str(align_attr);
                state.out.push('>');
            }
            pulldown_cmark::Event::End(TagEnd::TableCell) => {
                if in_table_head {
                    state.out.push_str(HTML_TH_CLOSE);
                } else {
                    state.out.push_str(HTML_TD_CLOSE);
                }
            }
            pulldown_cmark::Event::Start(Tag::FootnoteDefinition(label)) => {
                let fn_slug: String = slugify(&label);
                state.out.push_str(HTML_FOOTNOTE_DEF_OPEN);
                push_escaped_html(state.out, &fn_slug);
                state.out.push_str(HTML_FOOTNOTE_DEF_MID);
                push_escaped_html(state.out, &label);
                state.out.push_str(HTML_FOOTNOTE_DEF_CLOSE);
            }
            pulldown_cmark::Event::End(TagEnd::FootnoteDefinition) => {
                state.out.push_str(HTML_QUOTE_CLOSE)
            }
            pulldown_cmark::Event::FootnoteReference(label) => {
                let fn_slug: String = slugify(&label);
                state.out.push_str(HTML_FOOTNOTE_REF_OPEN);
                push_escaped_html(state.out, &fn_slug);
                state.out.push_str(HTML_FOOTNOTE_REF_MID);
                push_escaped_html(state.out, &label);
                state.out.push_str(HTML_FOOTNOTE_REF_CLOSE);
            }
            pulldown_cmark::Event::TaskListMarker(checked) => {
                if checked {
                    state.out.push_str(HTML_TASK_CHECKED);
                } else {
                    state.out.push_str(HTML_TASK_UNCHECKED);
                }
            }
            pulldown_cmark::Event::Rule => state.out.push_str(HTML_HR),
            pulldown_cmark::Event::Code(text) => {
                state.out.push_str(HTML_INLINE_CODE_OPEN);
                push_escaped_html(state.out, &text);
                state.out.push_str(HTML_INLINE_CODE_CLOSE);
            }
            pulldown_cmark::Event::SoftBreak => state.out.push(' '),
            pulldown_cmark::Event::HardBreak => state.out.push_str(HTML_BR),
            pulldown_cmark::Event::InlineMath(math) => {
                let formatted: String = EuvMarkdown::format_latex_math(&math);
                state.out.push_str(HTML_MATH_INLINE_OPEN);
                push_escaped_html(state.out, &formatted);
                state.out.push_str(HTML_MATH_INLINE_CLOSE);
            }
            pulldown_cmark::Event::DisplayMath(math) => {
                let formatted: String = EuvMarkdown::format_latex_math(&math);
                state.out.push_str(HTML_MATH_DISPLAY_OPEN);
                push_escaped_html(state.out, &formatted);
                state.out.push_str(HTML_MATH_DISPLAY_CLOSE);
            }
            pulldown_cmark::Event::Html(raw_html) | pulldown_cmark::Event::InlineHtml(raw_html) => {
                if is_safe_raw_html(&raw_html) {
                    state.out.push_str(&raw_html);
                } else {
                    push_escaped_html(state.out, &raw_html);
                }
            }
            _ => {}
        }
    }
    if !pending_text.is_empty() {
        render_extended_inline_text_html(&pending_text, state.out);
    }
}

/// Renders structured `DocBlock` entries when a `DocPage` was constructed without raw Markdown text.
///
/// # Arguments
///
/// - `&DocPage` - Documentation page containing structured blocks.
/// - `&str` - Normalized base URL prefix without trailing slash.
/// - `&mut String` - HTML output buffer.
fn render_fallback_blocks_html(page: &DocPage, base: &str, out: &mut String) {
    let mut in_ul: bool = false;
    for block in page.get_blocks().iter() {
        let is_item: bool = matches!(block, DocBlock::ListItem(_));
        if is_item && !in_ul {
            out.push_str(HTML_UL_OPEN);
            in_ul = true;
        } else if !is_item && in_ul {
            out.push_str(HTML_UL_CLOSE);
            in_ul = false;
        }
        match block {
            DocBlock::Heading { level, slug, text } => {
                let tag_lvl: u8 = (*level).clamp(2, 6);
                let _: fmt::Result = write!(out, "<h{tag_lvl}{HTML_HEADING_ID_MID}");
                push_escaped_html(out, slug);
                out.push_str(HTML_LINK_MID);
                push_escaped_html(out, text);
                let _: fmt::Result = write!(out, "</h{tag_lvl}>");
            }
            DocBlock::Paragraph(text) => {
                out.push_str(HTML_P_OPEN);
                push_escaped_html(out, text);
                out.push_str(HTML_P_CLOSE);
            }
            DocBlock::ListItem(text) => {
                out.push_str(HTML_LI_OPEN);
                push_escaped_html(out, text);
                out.push_str(HTML_LI_CLOSE);
            }
            DocBlock::BlockQuote(text) => {
                out.push_str(HTML_QUOTE_OPEN);
                push_escaped_html(out, text);
                out.push_str(HTML_QUOTE_CLOSE);
            }
            DocBlock::Image { alt, src } => {
                if let Some(resolved) = resolve_asset_src(base, page, src) {
                    out.push_str(HTML_P_IMG_OPEN);
                    push_escaped_html(out, &resolved);
                    out.push_str(HTML_IMG_ALT_MID);
                    push_escaped_html(out, alt);
                    out.push_str(HTML_P_IMG_CLOSE);
                }
            }
            DocBlock::HorizontalRule => out.push_str(HTML_HR),
            DocBlock::Code { language, code } => {
                render_highlighted_code_html(language, code, out);
            }
            DocBlock::Table { headers, rows } => {
                out.push_str(HTML_TABLE_OPEN);
                if !headers.is_empty() {
                    out.push_str(HTML_THEAD_OPEN);
                    for height_val in headers.iter() {
                        out.push_str(HTML_TH_OPEN);
                        push_escaped_html(out, height_val);
                        out.push_str(HTML_TH_CLOSE);
                    }
                    out.push_str(HTML_THEAD_CLOSE);
                }
                out.push_str(HTML_TBODY_OPEN);
                for row in rows.iter() {
                    out.push_str(HTML_TR_OPEN);
                    for cell in row.iter() {
                        out.push_str(HTML_TD_OPEN);
                        push_escaped_html(out, cell);
                        out.push_str(HTML_TD_CLOSE);
                    }
                    out.push_str(HTML_TR_CLOSE);
                }
                out.push_str(HTML_TBODY_CLOSE);
                out.push_str(HTML_TABLE_CLOSE);
            }
        }
    }
    if in_ul {
        out.push_str(HTML_UL_CLOSE);
    }
}

/// Returns `true` when `haystack` starts with `prefix` ignoring ASCII letter case without heap allocation.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
/// - `&str` - ASCII prefix to match.
///
/// # Returns
///
/// - `bool` - `true` when `haystack` begins with `prefix` ignoring ASCII case.
fn starts_with_ascii_ignore_case(haystack: &str, prefix: &str) -> bool {
    let height_val: &[u8] = haystack.as_bytes();
    let point_val: &[u8] = prefix.as_bytes();
    height_val.len() >= point_val.len()
        && height_val
            .get(..point_val.len())
            .unwrap_or_default()
            .eq_ignore_ascii_case(point_val)
}

/// Returns `true` when `haystack` ends with `suffix` ignoring ASCII letter case without heap allocation.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
/// - `&str` - ASCII suffix to match.
///
/// # Returns
///
/// - `bool` - `true` when `haystack` ends with `suffix` ignoring ASCII case.
fn ends_with_ascii_ignore_case(haystack: &str, suffix: &str) -> bool {
    let height_val: &[u8] = haystack.as_bytes();
    let source_val: &[u8] = suffix.as_bytes();
    height_val.len() >= source_val.len()
        && height_val
            .get(height_val.len() - source_val.len()..)
            .unwrap_or_default()
            .eq_ignore_ascii_case(source_val)
}

/// Returns `true` when `haystack` contains lowercase ASCII `needle` ignoring ASCII letter case without heap allocation.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
/// - `&str` - Lowercase ASCII needle to search for.
///
/// # Returns
///
/// - `bool` - `true` when `needle` occurs inside `haystack` ignoring ASCII case.
fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    let height_val: &[u8] = haystack.as_bytes();
    let item_count: &[u8] = needle.as_bytes();
    let n_len: usize = item_count.len();
    if n_len == 0 {
        return true;
    }
    if n_len > height_val.len() {
        return false;
    }
    let first: u8 = item_count[0];
    let tail: &[u8] = &item_count[1..];
    let limit: usize = height_val.len() - n_len;
    let mut pos: usize = 0;
    while pos <= limit {
        if height_val[pos].to_ascii_lowercase() == first
            && height_val[pos + 1..pos + n_len].eq_ignore_ascii_case(tail)
        {
            return true;
        }
        pos += 1;
    }
    false
}

/// Strips C0 control characters (`<= 0x1F` and `0x7F`) from a string.
///
/// # Arguments
///
/// - `&str` - Raw input slice.
///
/// # Returns
///
/// - `String` - Input string with all C0 control bytes removed.
fn strip_c0_controls(raw: &str) -> String {
    raw.chars()
        .filter(|ch: &char| !(*ch <= '\u{1f}' || *ch == '\u{7f}'))
        .collect()
}

/// Strips C0 control characters and ASCII whitespace from a string for URI scheme security checks.
///
/// # Arguments
///
/// - `&str` - Raw input slice.
///
/// # Returns
///
/// - `String` - Compacted string with C0 controls and ASCII whitespace removed.
fn strip_c0_and_ascii_ws(raw: &str) -> String {
    raw.chars()
        .filter(|ch: &char| !(*ch <= '\u{20}' || *ch == '\u{7f}'))
        .collect()
}

/// Decodes numeric (`&#x...;`, `&#...;`) and common named HTML entities for XSS scheme/attribute inspection.
///
/// # Arguments
///
/// - `&str` - Raw HTML fragment.
///
/// # Returns
///
/// - `String` - Decoded text used solely for security checks.
fn decode_html_entities_for_security(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let bytes: &[u8] = raw.as_bytes();
    let mut out: String = String::with_capacity(raw.len());
    let mut idx: usize = 0;
    while idx < bytes.len() {
        if bytes[idx] == BYTE_AMP {
            let tail: &str = raw.get(idx + 1..).unwrap_or_default();
            if let Some(after_hash) = tail.strip_prefix('#') {
                let (is_hex, digits_src): (bool, &str) = if let Some(rest) = after_hash
                    .strip_prefix('x')
                    .or_else(|| after_hash.strip_prefix('X'))
                {
                    (true, rest)
                } else {
                    (false, after_hash)
                };
                let digit_len: usize = digits_src
                    .bytes()
                    .take_while(|byte: &u8| {
                        if is_hex {
                            byte.is_ascii_hexdigit()
                        } else {
                            byte.is_ascii_digit()
                        }
                    })
                    .count();
                if digit_len > 0 {
                    let digits: &str = digits_src.get(..digit_len).unwrap_or_default();
                    let radix: u32 = if is_hex { 16 } else { 10 };
                    if let Ok(code_val) = u32::from_str_radix(digits, radix)
                        && let Some(decoded_ch) = char::from_u32(code_val)
                    {
                        out.push(decoded_ch);
                        let prefix_len: usize = 2 + usize::from(is_hex) + digit_len;
                        let has_semi: bool = bytes.get(idx + prefix_len) == Some(&b';');
                        idx += prefix_len + usize::from(has_semi);
                        continue;
                    }
                }
            } else {
                let name_len: usize = tail
                    .bytes()
                    .take_while(|byte: &u8| byte.is_ascii_alphabetic())
                    .count();
                if name_len > 0 && bytes.get(idx + 1 + name_len) == Some(&b';') {
                    let name: &str = tail.get(..name_len).unwrap_or_default();
                    let mapped: Option<char> = if name.eq_ignore_ascii_case(HTML_ENTITY_COLON) {
                        Some(':')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_TAB) {
                        Some('\t')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_NEWLINE) {
                        Some('\n')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_AMP) {
                        Some('&')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_LT) {
                        Some('<')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_GT) {
                        Some('>')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_QUOT) {
                        Some('"')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_APOS) {
                        Some('\'')
                    } else if name.eq_ignore_ascii_case(HTML_ENTITY_NBSP) {
                        Some(' ')
                    } else {
                        None
                    };
                    if let Some(decoded_ch) = mapped {
                        out.push(decoded_ch);
                        idx += 2 + name_len;
                        continue;
                    }
                }
            }
        }
        if let Some(ch) = raw.get(idx..).unwrap_or_default().chars().next() {
            out.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Returns `true` when `raw` contains an inline `on*=` HTML event handler preceded by any non-alphanumeric delimiter.
///
/// # Arguments
///
/// - `&str` - Raw or entity-decoded HTML fragment.
///
/// # Returns
///
/// - `bool` - `true` when an `on*=` handler pattern is present.
fn has_inline_event_handler(raw: &str) -> bool {
    let bytes: &[u8] = raw.as_bytes();
    for item_index in 0..bytes.len().saturating_sub(3) {
        let before_ok: bool = item_index == 0 || !bytes[item_index - 1].is_ascii_alphanumeric();
        if before_ok
            && bytes[item_index].to_ascii_lowercase() == BYTE_LOWER_O
            && bytes[item_index + 1].to_ascii_lowercase() == BYTE_LOWER_N
            && bytes[item_index + 2].is_ascii_alphabetic()
        {
            let rest: &str = raw.get(item_index + 2..).unwrap_or_default();
            let attr_len: usize = rest
                .bytes()
                .take_while(|blue_val: &u8| blue_val.is_ascii_alphabetic())
                .count();
            let after_attr: &str = rest.get(attr_len..).unwrap_or_default();
            if after_attr
                .bytes()
                .find(|byte: &u8| !(*byte <= 0x20 || *byte == 0x7f))
                == Some(BYTE_EQ)
            {
                return true;
            }
        }
    }
    false
}

/// Checks whether a raw Markdown HTML fragment is free of active script, dangerous tag, or event-handler vectors.
///
/// # Arguments
///
/// - `&str` - Raw HTML fragment emitted by `pulldown_cmark`.
///
/// # Returns
///
/// - `bool` - `true` when safe to pass through verbatim.
fn is_safe_raw_html(raw: &str) -> bool {
    let decoded: String = decode_html_entities_for_security(raw);
    let compact_raw: String = strip_c0_and_ascii_ws(raw);
    let compact_decoded: String = strip_c0_and_ascii_ws(&decoded);
    if UNSAFE_HTML_TAGS.iter().any(|tag: &&str| {
        contains_ascii_ignore_case(raw, tag)
            || contains_ascii_ignore_case(&decoded, tag)
            || contains_ascii_ignore_case(&compact_decoded, tag)
    }) {
        return false;
    }
    if contains_ascii_ignore_case(&compact_raw, SCHEME_JAVASCRIPT)
        || contains_ascii_ignore_case(&compact_raw, SCHEME_VBSCRIPT)
        || contains_ascii_ignore_case(&compact_raw, SCHEME_DATA_HTML)
        || contains_ascii_ignore_case(&compact_decoded, SCHEME_JAVASCRIPT)
        || contains_ascii_ignore_case(&compact_decoded, SCHEME_VBSCRIPT)
        || contains_ascii_ignore_case(&compact_decoded, SCHEME_DATA_HTML)
    {
        return false;
    }
    if has_inline_event_handler(raw) || has_inline_event_handler(&decoded) {
        return false;
    }
    true
}

/// Resolves Markdown link targets, rewriting document routes and relative assets to the active static URL mode and blocking unsafe schemes.
///
/// # Arguments
///
/// - `&str` - Normalized base URL prefix.
/// - `&DocPage` - Source page, including whether its route represents a directory.
/// - `&str` - Raw Markdown link destination.
/// - `bool` - Whether generated links use clean directory URLs.
///
/// # Returns
///
/// - `String` - Safe navigable HTML `href` attribute value.
fn resolve_link_href(base: &str, page: &DocPage, raw_dest: &str, clean_urls: bool) -> String {
    let stripped_ctrl: String = strip_c0_controls(raw_dest.trim());
    let dest: &str = stripped_ctrl.trim();
    let scheme_probe: String = strip_c0_and_ascii_ws(dest);
    if starts_with_ascii_ignore_case(&scheme_probe, SCHEME_JAVASCRIPT)
        || starts_with_ascii_ignore_case(&scheme_probe, SCHEME_VBSCRIPT)
        || starts_with_ascii_ignore_case(&scheme_probe, SCHEME_DATA)
    {
        return HASH_STR.to_string();
    }
    if dest.starts_with('#')
        || starts_with_ascii_ignore_case(dest, SCHEME_HTTP)
        || starts_with_ascii_ignore_case(dest, SCHEME_HTTPS)
        || starts_with_ascii_ignore_case(dest, SCHEME_MAILTO)
    {
        return dest.to_string();
    }
    let (path_part, fragment): (&str, Option<&str>) = match dest.split_once('#') {
        Some((point_val, factor_val)) => (point_val, Some(factor_val)),
        None => (dest, None),
    };
    let (path_part, query): (&str, Option<&str>) = match path_part.split_once('?') {
        Some((point_val, factor_val)) => (point_val, Some(factor_val)),
        None => (path_part, None),
    };
    if path_part.is_empty() {
        return dest.to_string();
    }
    let markdown_link: bool = ends_with_ascii_ignore_case(path_part, MARKDOWN_EXT_SUFFIX);
    let route_link: bool = !markdown_link && Path::new(path_part).extension().is_none();
    if markdown_link || route_link {
        let route: String = canonical_route_for_link_path(page, path_part);
        let mut href: String = href_for_route_with_clean_urls(base, &route, clean_urls);
        append_link_suffix(&mut href, query, fragment);
        return href;
    }
    if path_part.starts_with('/') {
        let mut href: String = prefix_base(base, path_part);
        append_link_suffix(&mut href, query, fragment);
        href
    } else {
        let joined: String = join_relative_route(page, path_part);
        let mut href: String = prefix_base(base, &joined);
        append_link_suffix(&mut href, query, fragment);
        href
    }
}

/// Converts a Markdown or extensionless link path into its canonical documentation route.
///
/// # Arguments
///
/// - `&DocPage` - Source page, including whether its route represents a directory.
/// - `&str` - Root-relative or page-relative link path.
///
/// # Returns
///
/// - `String` - Canonical route beginning with `/`.
fn canonical_route_for_link_path(page: &DocPage, path_part: &str) -> String {
    let decoded: String = DocSite::decode_percent_utf8(path_part);
    let joined: String = if decoded.starts_with('/') {
        decoded
    } else {
        join_relative_route(page, &decoded)
    };
    let stripped: &str = if ends_with_ascii_ignore_case(&joined, MARKDOWN_EXT_SUFFIX) {
        joined
            .get(..joined.len() - MARKDOWN_EXT_SUFFIX.len())
            .unwrap_or(&joined)
    } else {
        &joined
    };
    let mut segs: Vec<String> = stripped
        .split('/')
        .filter(|source_val: &&str| !source_val.is_empty())
        .map(slugify_path_segment)
        .collect();
    if let Some(last) = segs.last()
        && (last.eq_ignore_ascii_case(STEM_README_LOWER)
            || last.eq_ignore_ascii_case(STEM_INDEX_LOWER))
    {
        let _: Option<String> = segs.pop();
    }
    if segs.is_empty() {
        ROOT_ROUTE_STR.to_string()
    } else {
        format!("/{}", segs.join("/"))
    }
}

/// Appends optional query and fragment components to a resolved document href.
///
/// # Arguments
///
/// - `&mut String` - Resolved href buffer.
/// - `Option<&str>` - Optional query string without the leading delimiter.
/// - `Option<&str>` - Optional fragment without the leading delimiter.
fn append_link_suffix(href: &mut String, query: Option<&str>, fragment: Option<&str>) {
    if let Some(query) = query {
        href.push('?');
        href.push_str(query);
    }
    if let Some(fragment) = fragment {
        href.push('#');
        href.push_str(fragment);
    }
}

/// Resolves Markdown image `src` attributes against `page` and `base`, blocking unsafe schemes.
///
/// # Arguments
///
/// - `&str` - Normalized base URL prefix.
/// - `&DocPage` - Source page, including whether its route represents a directory.
/// - `&str` - Raw Markdown image destination.
///
/// # Returns
///
/// - `Option<String>` - Safe `src` attribute value or `None` when blocked.
fn resolve_asset_src(base: &str, page: &DocPage, raw_src: &str) -> Option<String> {
    let stripped_ctrl: String = strip_c0_controls(raw_src.trim());
    let src: &str = stripped_ctrl.trim();
    let probe: String = strip_c0_and_ascii_ws(src);
    if src.is_empty()
        || starts_with_ascii_ignore_case(&probe, SCHEME_JAVASCRIPT)
        || starts_with_ascii_ignore_case(&probe, SCHEME_VBSCRIPT)
        || starts_with_ascii_ignore_case(&probe, SCHEME_DATA_HTML)
    {
        return None;
    }
    if starts_with_ascii_ignore_case(src, SCHEME_HTTP)
        || starts_with_ascii_ignore_case(src, SCHEME_HTTPS)
        || starts_with_ascii_ignore_case(src, SCHEME_DATA)
    {
        return Some(src.to_string());
    }
    if src.starts_with('/') {
        return Some(prefix_base(base, src));
    }
    let resolved: String = join_relative_route(page, src);
    Some(prefix_base(base, &resolved))
}

/// Resolves a relative link or asset path against a page's canonical directory route.
///
/// # Arguments
///
/// - `&DocPage` - Source page and directory-index flag.
/// - `&str` - Relative path reference (for example `./getting-started.md` or `../img/logo.png`).
///
/// # Returns
///
/// - `String` - Normalized root-relative path beginning with `/`.
fn join_relative_route(page: &DocPage, rel_path: &str) -> String {
    let mut stack: Vec<&str> = page
        .get_route()
        .trim_matches('/')
        .split('/')
        .filter(|source_val: &&str| !source_val.is_empty())
        .collect();
    if !page.get_is_dir_index() && !stack.is_empty() {
        let _: Option<&str> = stack.pop();
    }
    for seg in rel_path.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            let _: Option<&str> = stack.pop();
        } else {
            stack.push(seg);
        }
    }
    if stack.is_empty() {
        ROOT_ROUTE_STR.to_string()
    } else {
        format!("/{}", stack.join("/"))
    }
}

/// Returns `true` when `href` points to an external HTTP(S) origin.
///
/// # Arguments
///
/// - `&str` - Resolved href string.
///
/// # Returns
///
/// - `bool` - Whether the link should open in a new tab.
fn is_external_url(href: &str) -> bool {
    starts_with_ascii_ignore_case(href, SCHEME_HTTP)
        || starts_with_ascii_ignore_case(href, SCHEME_HTTPS)
}

/// Builds a standard XML sitemap containing every public generated page route plus `/directory` in canonical order.
///
/// # Arguments
///
/// - `&[&DocPage]` - Ordered site pages.
/// - `&str` - Optional base URL prefix.
/// - `bool` - Whether generated links use clean directory URLs.
///
/// # Returns
///
/// - `String` - Complete `sitemap.xml` document.
fn build_sitemap_xml(pages: &[&DocPage], base_url: &str, clean_urls: bool) -> String {
    let (base_norm, _): (String, bool) = normalize_base_url(base_url);
    let mut xml: String = String::with_capacity(SITEMAP_HEADER.len() + (pages.len() + 1) * 64 + 16);
    xml.push_str(SITEMAP_HEADER);
    let mut has_directory: bool = false;
    for page in pages.iter() {
        if page.try_get_password().is_some() {
            continue;
        }
        if page.get_route() == DOCS_DIRECTORY_ROUTE {
            has_directory = true;
        }
        let loc: String = href_for_route_with_clean_urls(&base_norm, page.get_route(), clean_urls);
        xml.push_str(SITEMAP_URL_OPEN);
        push_escaped_html(&mut xml, &loc);
        xml.push_str(SITEMAP_URL_CLOSE);
    }
    if !has_directory {
        let dir_loc: String =
            href_for_route_with_clean_urls(&base_norm, DOCS_DIRECTORY_ROUTE, clean_urls);
        xml.push_str(SITEMAP_URL_OPEN);
        push_escaped_html(&mut xml, &dir_loc);
        xml.push_str(SITEMAP_URL_CLOSE);
    }
    xml.push_str(SITEMAP_FOOTER);
    xml
}

/// Slugifies one directory path segment consistently with `route_and_section_from_rel_path`.
///
/// # Arguments
///
/// - `&str` - Raw filesystem directory segment.
///
/// # Returns
///
/// - `String` - Slugified path segment or ASCII-lowercased fallback.
fn slugify_path_segment(seg: &str) -> String {
    let cleaned: String = slugify(seg);
    if cleaned.is_empty() {
        seg.to_ascii_lowercase()
    } else {
        cleaned
    }
}

/// Recursively copies `public/` files directly into `dst`, skipping `.DS_Store`, `.md`, and hidden dotfiles other than `.nojekyll`/`.well-known`.
///
/// # Arguments
///
/// - `&Path` - Source `public` directory.
/// - `&Path` - Destination output root directory.
/// - `&Path` - Canonical output root skipped to avoid self-recursion.
///
/// # Returns
///
/// - `io::Result<()>` - Copy result.
fn copy_public_dir_to_root(src: &Path, dst: &Path, canonical_out: &Path) -> io::Result<()> {
    let src_canon: PathBuf = fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    if src_canon == canonical_out || src_canon.starts_with(canonical_out) {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry_res in fs::read_dir(src)? {
        let entry: DirEntry = entry_res?;
        let file_name: OsString = entry.file_name();
        let name_str: Cow<'_, str> = file_name.to_string_lossy();
        if name_str.eq_ignore_ascii_case(DS_STORE_NAME) {
            continue;
        }
        if name_str.starts_with('.') && name_str != NOJEKYLL_NAME && name_str != WELL_KNOWN_DIR_NAME
        {
            continue;
        }
        let path: PathBuf = entry.path();
        let target: PathBuf = dst.join(&file_name);
        if path.is_dir() {
            copy_public_dir_to_root(&path, &target, canonical_out)?;
        } else if path
            .extension()
            .and_then(|source_val: &OsStr| source_val.to_str())
            .is_none_or(|ext: &str| !ext.eq_ignore_ascii_case(MARKDOWN_EXT_CHECK))
        {
            let resolved_src: PathBuf = fs::canonicalize(&path).unwrap_or(path);
            let _: u64 = fs::copy(&resolved_src, &target)?;
        }
    }
    Ok(())
}

/// Copies recognized static asset directories, `<src>/public/*` (or `<src>/../public/*`) into `out_dir/` root, and co-located media assets into `out_dir`.
///
/// # Arguments
///
/// - `&Path` - Source project or docs root directory.
/// - `&Path` - Output site directory.
///
/// # Returns
///
/// - `io::Result<()>` - Copy result.
fn copy_static_assets(src_root: &Path, out_dir: &Path) -> io::Result<()> {
    let canonical_out: PathBuf =
        fs::canonicalize(out_dir).unwrap_or_else(|_| out_dir.to_path_buf());
    for dir_name in ASSET_COPY_DIRS.iter() {
        let candidate: PathBuf = src_root.join(dir_name);
        if candidate.is_dir() {
            copy_dir_recursive(&candidate, &out_dir.join(dir_name), &canonical_out)?;
        }
    }
    let direct_public: PathBuf = src_root.join(PUBLIC_DIR_NAME);
    if direct_public.is_dir() {
        copy_public_dir_to_root(&direct_public, out_dir, &canonical_out)?;
    } else if let Some(parent) = src_root.parent() {
        let parent_public: PathBuf = parent.join(PUBLIC_DIR_NAME);
        if parent_public.is_dir() {
            copy_public_dir_to_root(&parent_public, out_dir, &canonical_out)?;
        }
    }
    copy_colocated_media(src_root, src_root, out_dir, &canonical_out)
}

/// Recursively copies non-Markdown static asset files from `src` into `dst`.
///
/// # Arguments
///
/// - `&Path` - Source directory.
/// - `&Path` - Destination directory.
/// - `&Path` - Canonical output root skipped to avoid self-recursion.
///
/// # Returns
///
/// - `io::Result<()>` - Copy result.
fn copy_dir_recursive(src: &Path, dst: &Path, canonical_out: &Path) -> io::Result<()> {
    let src_canon: PathBuf = fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    if src_canon == canonical_out || src_canon.starts_with(canonical_out) {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry_res in fs::read_dir(src)? {
        let entry: DirEntry = entry_res?;
        let path: PathBuf = entry.path();
        let target: PathBuf = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target, canonical_out)?;
        } else if path
            .extension()
            .and_then(|source_val: &OsStr| source_val.to_str())
            .is_none_or(|ext: &str| !ext.eq_ignore_ascii_case(MARKDOWN_EXT_CHECK))
        {
            let _: u64 = fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

/// Recursively copies co-located media files alongside Markdown documents with slugified directory segments while skipping ignored dirs and `out_dir`.
///
/// # Arguments
///
/// - `&Path` - Original source root directory.
/// - `&Path` - Current directory being walked.
/// - `&Path` - Output site directory.
/// - `&Path` - Canonical output root skipped to avoid self-recursion.
///
/// # Returns
///
/// - `io::Result<()>` - Copy result.
pub(crate) fn copy_colocated_media(
    src_root: &Path,
    cur_dir: &Path,
    out_dir: &Path,
    canonical_out: &Path,
) -> io::Result<()> {
    for entry_res in fs::read_dir(cur_dir)? {
        let entry: DirEntry = entry_res?;
        let path: PathBuf = entry.path();
        if path.is_dir() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if should_skip_dir(&name) {
                continue;
            }
            if cur_dir == src_root
                && (name.eq_ignore_ascii_case(PUBLIC_DIR_NAME)
                    || ASSET_COPY_DIRS
                        .iter()
                        .any(|delta_val: &&str| name.eq_ignore_ascii_case(delta_val)))
            {
                continue;
            }
            let canon: PathBuf = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if canon == canonical_out || canon.starts_with(canonical_out) {
                continue;
            }
            copy_colocated_media(src_root, &path, out_dir, canonical_out)?;
        } else if path
            .extension()
            .and_then(|source_val: &OsStr| source_val.to_str())
            .is_some_and(|ext: &str| {
                CO_LOCATED_ASSET_EXTS
                    .iter()
                    .any(|allowed: &&str| ext.eq_ignore_ascii_case(allowed))
            })
            && let Ok(rel) = path.strip_prefix(src_root)
        {
            let mut target: PathBuf = out_dir.to_path_buf();
            if let Some(parent_rel) = rel.parent() {
                for comp in parent_rel.components() {
                    if let path::Component::Normal(seg_os) = comp {
                        let seg_cow: Cow<'_, str> = seg_os.to_string_lossy();
                        target.push(slugify_path_segment(&seg_cow));
                    }
                }
            }
            if let Some(file_name) = rel.file_name() {
                target.push(file_name);
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            let _: u64 = fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

/// Formats a clean link href for `route` under `base`.
///
/// # Arguments
///
/// - `&str` - Normalized base URL without trailing slash.
/// - `&str` - Canonical route path.
///
/// # Returns
///
/// - `String` - Clean navigable href string.
fn href_for_route(base: &str, route: &str) -> String {
    href_for_route_with_clean_urls(base, route, true)
}

/// Formats a link href using the requested static URL mode.
///
/// # Arguments
///
/// - `&str` - Normalized base URL without trailing slash.
/// - `&str` - Canonical route path.
/// - `bool` - Whether generated links use clean directory URLs.
///
/// # Returns
///
/// - `String` - Navigable href string matching the emitted HTML file path.
fn href_for_route_with_clean_urls(base: &str, route: &str, clean_urls: bool) -> String {
    let trimmed: &str = route.trim_matches('/');
    let suffix: &str = if clean_urls { "/" } else { HTML_EXT };
    if trimmed.is_empty() {
        if base.is_empty() {
            if clean_urls {
                ROOT_ROUTE_STR.to_string()
            } else {
                format!("/{INDEX_HTML_NAME}")
            }
        } else if clean_urls {
            format!("{base}/")
        } else {
            format!("{base}/{INDEX_HTML_NAME}")
        }
    } else if base.is_empty() {
        format!("/{trimmed}{suffix}")
    } else {
        format!("{base}/{trimmed}{suffix}")
    }
}

/// Computes the filesystem output `.html` path for a canonical documentation route.
///
/// # Arguments
///
/// - `&Path` - Output root directory.
/// - `&str` - Canonical route path.
///
/// # Returns
///
/// - `PathBuf` - Destination `.html` file path.
fn html_path_for_route(out_dir: &Path, route: &str) -> PathBuf {
    let trimmed: &str = route.trim_matches('/');
    if trimmed.is_empty() {
        out_dir.join(INDEX_HTML_NAME)
    } else {
        out_dir.join(format!("{trimmed}{HTML_EXT}"))
    }
}

/// Computes the clean directory-index `<route>/index.html` path for a canonical route.
///
/// # Arguments
///
/// - `&Path` - Output root directory.
/// - `&str` - Canonical route path.
///
/// # Returns
///
/// - `PathBuf` - Destination `<route>/index.html` path.
fn clean_html_path_for_route(out_dir: &Path, route: &str) -> PathBuf {
    let trimmed: &str = route.trim_matches('/');
    if trimmed.is_empty() {
        out_dir.join(INDEX_HTML_NAME)
    } else {
        out_dir.join(trimmed).join(INDEX_HTML_NAME)
    }
}

/// Renders a fenced code block with line numbers and exact VS Code Eva Light/Dark Bold syntax classes.
///
/// # Arguments
///
/// - `&str` - Language label from the fenced code info string.
/// - `&str` - Trimmed source code body.
/// - `&mut String` - HTML output buffer.
fn render_highlighted_code_html(language: &str, code: &str, out: &mut String) {
    render_highlighted_code_html_with_meta(language, None, &[], code, out);
}

/// Renders a fenced code block with optional title/filename header, highlighted line tint, line numbers, and Eva Bold syntax classes.
///
/// # Arguments
///
/// - `&str` - Language label from the fenced code info string.
/// - `Option<&str>` - Optional title or filename displayed in the code header bar.
/// - `&[usize]` - Sorted 1-based highlighted line numbers.
/// - `&str` - Trimmed source code body.
/// - `&mut String` - HTML output buffer.
fn render_highlighted_code_html_with_meta(
    language: &str,
    title: Option<&str>,
    highlight_lines: &[usize],
    code: &str,
    out: &mut String,
) {
    let resolved_lang: CodeLang = CodeLang::from_name(language);
    out.push_str(HTML_CODE_WRAP_OPEN);
    if let Some(fname) = title {
        push_escaped_html(out, fname);
        out.push_str(" · ");
    }
    push_escaped_html(out, language);
    out.push_str(HTML_CODE_HEAD_MID);
    push_escaped_html(out, language);
    out.push_str(HTML_LINK_MID);
    let mut tok_state: CodeTokenizerState = CodeTokenizerState::default();
    for (idx, line) in code.split('\n').enumerate() {
        let line_no: usize = idx + 1;
        let is_hl: bool =
            !highlight_lines.is_empty() && highlight_lines.binary_search(&line_no).is_ok();
        if is_hl {
            out.push_str(HTML_CODE_LINE_HL_OPEN);
        } else {
            out.push_str(HTML_CODE_LINE_OPEN);
        }
        let _: fmt::Result = write!(out, "{line_no}");
        out.push_str(HTML_CODE_LINE_MID);
        let spans: Vec<CodeSpan> =
            EuvMarkdown::tokenize_code_line_stateful(line, resolved_lang, &mut tok_state);
        for span in spans.iter() {
            let class_opt: Option<&str> = match span.get_kind() {
                CodeTokenKind::Keyword => Some(TOK_CLASS_KW),
                CodeTokenKind::Control => Some(TOK_CLASS_CTRL),
                CodeTokenKind::SelfKeyword => Some(TOK_CLASS_SELF),
                CodeTokenKind::Operator => Some(TOK_CLASS_OP),
                CodeTokenKind::AssignOperator => Some(TOK_CLASS_ASSIGN),
                CodeTokenKind::Function => Some(TOK_CLASS_FN),
                CodeTokenKind::Type => Some(TOK_CLASS_TY),
                CodeTokenKind::PrimitiveType => Some(TOK_CLASS_PRIM),
                CodeTokenKind::Parameter => Some(TOK_CLASS_PARAM),
                CodeTokenKind::String => Some(TOK_CLASS_STR),
                CodeTokenKind::Escape => Some(TOK_CLASS_ESC),
                CodeTokenKind::Number => Some(TOK_CLASS_NUM),
                CodeTokenKind::Comment => Some(TOK_CLASS_CMT),
                CodeTokenKind::Macro => Some(TOK_CLASS_MAC),
                CodeTokenKind::LifetimePunct => Some(TOK_CLASS_LT),
                CodeTokenKind::Property => Some(TOK_CLASS_PROP),
                CodeTokenKind::Constant => Some(TOK_CLASS_CONST),
                CodeTokenKind::Punctuation => Some(TOK_CLASS_PUNC),
                CodeTokenKind::Colon => Some(TOK_CLASS_COL),
                CodeTokenKind::Terminator => Some(TOK_CLASS_SEMI),
                CodeTokenKind::AccessorDot => Some(TOK_CLASS_DOT),
                CodeTokenKind::Bracket(slot) => Some(TOK_CLASS_BRACKETS[(slot as usize) % 6]),
                CodeTokenKind::DiffAdd => Some(TOK_CLASS_ADD),
                CodeTokenKind::DiffDel => Some(TOK_CLASS_DEL),
                CodeTokenKind::DiffHeader => Some(TOK_CLASS_DHDR),
                CodeTokenKind::Plain | CodeTokenKind::Custom(_) => None,
            };
            if let Some(cls) = class_opt {
                out.push_str(HTML_SPAN_CLASS_OPEN);
                out.push_str(cls);
                out.push_str(HTML_LINK_MID);
                push_escaped_html(out, span.get_text());
                out.push_str(HTML_SPAN_CLOSE);
            } else {
                push_escaped_html(out, span.get_text());
            }
        }
        out.push_str(HTML_CODE_LINE_CLOSE);
    }
    out.push_str(HTML_CODE_CLOSE);
}

/// Renders an embedded `` ```echart `` / `` ```echarts `` Markdown fence into a themed zero-JS inline SVG chart card.
///
/// # Arguments
///
/// - `&str` - Raw chart JSON or key-value specification text.
/// - `&mut String` - Destination HTML output buffer.
fn render_echart_svg_html(source: &str, out: &mut String) {
    let opt: EuvChartOption = EuvMarkdown::parse_echart_option(source);
    let title: &str = opt
        .title_opt()
        .map(|blend_factor: &EuvChartTitle| blend_factor.get_text().as_str())
        .filter(|source_val: &&str| !source_val.is_empty())
        .unwrap_or(DEFAULT_CHART_TITLE);
    out.push_str(ECHART_CARD_OPEN);
    push_escaped_html(out, title);
    out.push_str(MERMAID_CARD_MID);
    let labels: Vec<String> = opt
        .get_x_axes()
        .first()
        .map(|alpha_val: &EuvChartAxis| alpha_val.get_categories().clone())
        .unwrap_or_default();
    if let Some(first_ser) = opt.get_series().first()
        && let EuvChartSeriesData::Pie(pie) = first_ser.get_data()
    {
        let mut slices: Vec<MermaidPieSlice> = Vec::with_capacity(pie.get_slices().len());
        for scale_val in pie.get_slices().iter() {
            slices.push(MermaidPieSlice::new(
                scale_val.get_name().clone(),
                scale_val.get_value(),
            ));
        }
        let mut chart: MermaidPieChart = MermaidPieChart::default();
        chart.set_title(title.to_string()).set_slices(slices);
        render_mermaid_pie_svg(&chart, out);
        out.push_str(MERMAID_CARD_CLOSE);
        return;
    }
    let mut xy: MermaidXyChart = MermaidXyChart::default();
    xy.set_title(title.to_string()).set_x_labels(labels);
    let mut series_vec: Vec<MermaidXySeries> = Vec::new();
    let mut series_names: Vec<String> = Vec::new();
    for ser in opt.get_series().iter() {
        match ser.get_data() {
            EuvChartSeriesData::Bar(bar) => {
                let vals: Vec<f32> = bar
                    .get_values()
                    .iter()
                    .map(|item_val: &Option<f32>| item_val.unwrap_or(0.0))
                    .collect();
                series_vec.push(MermaidXySeries::new(true, vals));
                series_names.push(ser.get_name().clone());
            }
            EuvChartSeriesData::Line(line) => {
                let vals: Vec<f32> = line
                    .get_values()
                    .iter()
                    .map(|tex_v: &Option<f32>| tex_v.unwrap_or(0.0))
                    .collect();
                series_vec.push(MermaidXySeries::new(false, vals));
                series_names.push(ser.get_name().clone());
            }
            _ => {}
        }
    }
    xy.set_series(series_vec);
    render_mermaid_xychart_svg_with_names(&xy, &series_names, out);
    out.push_str(MERMAID_CARD_CLOSE);
}

/// Appends HTML-escaped text directly into `out` via bulk slice copies with zero intermediate allocations.
///
/// # Arguments
///
/// - `&mut String` - Destination HTML buffer.
/// - `&str` - Raw UTF-8 input slice.
fn push_escaped_html(out: &mut String, input: &str) {
    let bytes: &[u8] = input.as_bytes();
    let mut start: usize = 0;
    for (idx, &byte) in bytes.iter().enumerate() {
        let esc: &str = match byte {
            BYTE_AMP => HTML_ESC_AMP,
            BYTE_LT => HTML_ESC_LT,
            BYTE_GT => HTML_ESC_GT,
            BYTE_DQUOTE => HTML_ESC_QUOT,
            _ => continue,
        };
        if start < idx {
            out.push_str(input.get(start..idx).unwrap_or_default());
        }
        out.push_str(esc);
        start = idx + 1;
    }
    if start < bytes.len() {
        out.push_str(input.get(start..).unwrap_or_default());
    }
}

/// Escapes special HTML characters in text content.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 text.
///
/// # Returns
///
/// - `String` - Escaped HTML-safe string.
fn escape_html(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len());
    push_escaped_html(&mut out, input);
    out
}

/// Pushes a single HTML-escaped character into `out`.
///
/// # Arguments
///
/// - `char` - Source UTF-8 character.
/// - `&mut String` - Destination HTML buffer.
fn push_escaped_html_char(ch: char, out: &mut String) {
    match ch {
        '&' => out.push_str(HTML_ESC_AMP),
        '<' => out.push_str(HTML_ESC_LT),
        '>' => out.push_str(HTML_ESC_GT),
        '"' => out.push_str(HTML_ESC_QUOT),
        _ => out.push(ch),
    }
}

/// Returns `true` when `bytes` contains any extended inline Markdown delimiter (`=`, `^`, `~`, `:`).
///
/// # Arguments
///
/// - `&[u8]` - Raw UTF-8 input bytes.
///
/// # Returns
///
/// - `bool` - `true` when extended inline parsing is required.
fn has_extended_inline_trigger(bytes: &[u8]) -> bool {
    for &byte in bytes.iter() {
        if byte == BYTE_EQ || byte == BYTE_CARET || byte == BYTE_TILDE || byte == BYTE_COLON {
            return true;
        }
    }
    false
}

/// Renders extended inline Markdown syntax (`==mark==`, `^sup^`, `~sub~`, `:emoji:`) into XSS-safe HTML.
///
/// # Arguments
///
/// - `&str` - Raw inline Markdown text slice.
/// - `&mut String` - Destination HTML buffer.
fn render_extended_inline_text_html(raw: &str, out: &mut String) {
    let bytes: &[u8] = raw.as_bytes();
    if !has_extended_inline_trigger(bytes) {
        push_escaped_html(out, raw);
        return;
    }
    let len: usize = bytes.len();
    let mut item_index: usize = 0;
    while item_index < len {
        if item_index + 1 < len
            && bytes[item_index] == BYTE_EQ
            && bytes[item_index + 1] == BYTE_EQ
            && (item_index == 0 || bytes[item_index - 1] != BYTE_EQ)
            && bytes.get(item_index + 2) != Some(&BYTE_EQ)
        {
            let rest: &str = raw.get(item_index + 2..).unwrap_or_default();
            if !rest.chars().next().is_some_and(char::is_whitespace) {
                let mut search_from: usize = 0;
                let mut matched_close: Option<usize> = None;
                while let Some(rel) = rest.get(search_from..).unwrap_or_default().find("==") {
                    let cand: usize = search_from + rel;
                    let after_cand_eq: bool = rest.as_bytes().get(cand + 2) == Some(&BYTE_EQ);
                    let inner: &str = SafeSync::utf8_prefix(rest, cand);
                    let ends_ws: bool = inner.chars().next_back().is_some_and(char::is_whitespace);
                    if !inner.is_empty() && !ends_ws && !after_cand_eq {
                        matched_close = Some(cand);
                        break;
                    }
                    search_from = cand + 2;
                }
                if let Some(close_rel) = matched_close {
                    out.push_str(HTML_MARK_OPEN);
                    render_extended_inline_text_html(SafeSync::utf8_prefix(rest, close_rel), out);
                    out.push_str(HTML_MARK_CLOSE);
                    item_index += 2 + close_rel + 2;
                    continue;
                }
            }
        }
        if bytes[item_index] == BYTE_CARET {
            let rest: &str = raw.get(item_index + 1..).unwrap_or_default();
            if let Some(close_rel) = rest.find('^') {
                let inner: &str = SafeSync::utf8_prefix(rest, close_rel);
                if !inner.is_empty() && !inner.chars().any(char::is_whitespace) {
                    out.push_str(HTML_SUP_OPEN);
                    push_escaped_html(out, inner);
                    out.push_str(HTML_SUP_CLOSE);
                    item_index += 1 + close_rel + 1;
                    continue;
                }
            }
        }
        if bytes[item_index] == BYTE_TILDE
            && !(item_index + 1 < len && bytes[item_index + 1] == BYTE_TILDE)
        {
            let rest: &str = raw.get(item_index + 1..).unwrap_or_default();
            if let Some(close_rel) = rest.find('~') {
                let inner: &str = SafeSync::utf8_prefix(rest, close_rel);
                if !inner.is_empty() && !inner.chars().any(char::is_whitespace) {
                    out.push_str(HTML_SUB_OPEN);
                    push_escaped_html(out, inner);
                    out.push_str(HTML_SUB_CLOSE);
                    item_index += 1 + close_rel + 1;
                    continue;
                }
            }
        }
        if bytes[item_index] == BYTE_COLON {
            let rest: &str = raw.get(item_index + 1..).unwrap_or_default();
            if let Some(close_rel) = rest.find(':') {
                let code: &str = SafeSync::utf8_prefix(rest, close_rel);
                if !code.is_empty()
                    && code.len() <= 32
                    && code.bytes().all(|blue_val: u8| {
                        blue_val.is_ascii_alphanumeric()
                            || blue_val == BYTE_UNDERSCORE
                            || blue_val == BYTE_DASH
                    })
                    && let Some(emoji) = EuvMarkdown::resolve_emoji_shortcode(code)
                {
                    out.push_str(emoji);
                    item_index += 1 + close_rel + 1;
                    continue;
                }
            }
        }
        if let Some(ch) = raw.get(item_index..).unwrap_or_default().chars().next() {
            push_escaped_html_char(ch, out);
            item_index += ch.len_utf8();
        } else {
            break;
        }
    }
}

/// Emits per-diagram suffixed SVG `<defs>` markers so hidden `<details>` diagrams never collide with visible marker IDs.
///
/// # Arguments
///
/// - `usize` - 1-based diagram index unique within the rendered page.
/// - `&mut String` - Destination SVG buffer.
fn write_mermaid_svg_marker_defs(diagram_id: usize, out: &mut String) {
    let _: fmt::Result = write!(
        out,
        "<defs><marker id=\"{MERMAID_MARKER_ARROW}-{diagram_id}\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\"><path d=\"M0,1 L10,5 L0,9 z\" fill=\"var(--muted-fg)\"/></marker><marker id=\"{MERMAID_MARKER_CIRCLE}-{diagram_id}\" viewBox=\"0 0 10 10\" refX=\"5\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><circle cx=\"5\" cy=\"5\" r=\"3.5\" fill=\"var(--card)\" stroke=\"var(--muted-fg)\" stroke-width=\"1.6\"/></marker><marker id=\"{MERMAID_MARKER_CROSS}-{diagram_id}\" viewBox=\"0 0 10 10\" refX=\"5\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><path d=\"M2,2 L8,8 M8,2 L2,8\" stroke=\"var(--muted-fg)\" stroke-width=\"1.8\" fill=\"none\"/></marker><marker id=\"{MERMAID_MARKER_INHERIT}-{diagram_id}\" viewBox=\"0 0 12 10\" refX=\"11\" refY=\"5\" markerWidth=\"8\" markerHeight=\"8\" orient=\"auto-start-reverse\"><path d=\"M1,1 L11,5 L1,9 Z\" fill=\"var(--card)\" stroke=\"var(--muted-fg)\" stroke-width=\"1.4\"/></marker><marker id=\"{MERMAID_MARKER_COMP}-{diagram_id}\" viewBox=\"0 0 12 10\" refX=\"1\" refY=\"5\" markerWidth=\"8\" markerHeight=\"8\" orient=\"auto\"><path d=\"M1,5 L6,1 L11,5 L6,9 Z\" fill=\"var(--muted-fg)\"/></marker><marker id=\"{MERMAID_MARKER_AGGR}-{diagram_id}\" viewBox=\"0 0 12 10\" refX=\"1\" refY=\"5\" markerWidth=\"8\" markerHeight=\"8\" orient=\"auto\"><path d=\"M1,5 L6,1 L11,5 L6,9 Z\" fill=\"var(--card)\" stroke=\"var(--muted-fg)\" stroke-width=\"1.4\"/></marker></defs>"
    );
}

/// Formats a suffixed SVG marker attribute (` marker-end="url(#euv-m-arrow-1)"`).
///
/// # Arguments
///
/// - `&str` - SVG attribute name (`marker-start` or `marker-end`).
/// - `&str` - Base marker identifier prefix.
/// - `usize` - 1-based per-page diagram counter.
///
/// # Returns
///
/// - `String` - Formatted SVG attribute fragment with leading space.
fn mermaid_marker_attr(attr_name: &str, marker_prefix: &str, diagram_id: usize) -> String {
    format!(" {attr_name}=\"url(#{marker_prefix}-{diagram_id})\"")
}

/// Renders a fenced Mermaid diagram block into a zero-JS themed inline SVG card supporting all 11 Mermaid diagram families.
///
/// # Arguments
///
/// - `&str` - Raw Mermaid diagram source text.
/// - `usize` - 1-based diagram counter unique within the page for SVG marker IDs.
/// - `&mut String` - Destination HTML output buffer.
fn render_mermaid_svg_html(source: &str, diagram_id: usize, out: &mut String) {
    let diagram: MermaidDiagram = EuvMermaid::parse(source);
    let badge: &str = match &diagram {
        MermaidDiagram::Flowchart(_) => MERMAID_BADGE_FLOWCHART,
        MermaidDiagram::Sequence(_) => MERMAID_BADGE_SEQUENCE,
        MermaidDiagram::State(_) => MERMAID_BADGE_STATE,
        MermaidDiagram::Class(_) => MERMAID_BADGE_CLASS,
        MermaidDiagram::Er(_) => MERMAID_BADGE_ER,
        MermaidDiagram::Pie(_) => MERMAID_BADGE_PIE,
        MermaidDiagram::Gantt(_) => MERMAID_BADGE_GANTT,
        MermaidDiagram::Timeline(_) => MERMAID_BADGE_TIMELINE,
        MermaidDiagram::Mindmap(_) => MERMAID_BADGE_MINDMAP,
        MermaidDiagram::XyChart(_) => MERMAID_BADGE_XYCHART,
        MermaidDiagram::GitGraph(_) => MERMAID_BADGE_GITGRAPH,
    };
    out.push_str(MERMAID_CARD_OPEN);
    out.push_str(badge);
    out.push_str(MERMAID_CARD_MID);
    match &diagram {
        MermaidDiagram::Flowchart(fc) | MermaidDiagram::State(fc) => {
            render_mermaid_flow_svg(fc, diagram_id, out);
        }
        MermaidDiagram::Sequence(seq) => {
            render_mermaid_sequence_svg(seq, diagram_id, out);
        }
        MermaidDiagram::Class(cls) => {
            render_mermaid_class_svg(cls, diagram_id, out);
        }
        MermaidDiagram::Er(er) => {
            render_mermaid_er_svg(er, out);
        }
        MermaidDiagram::Pie(pie) => {
            render_mermaid_pie_svg(pie, out);
        }
        MermaidDiagram::Gantt(gantt) => {
            render_mermaid_gantt_svg(gantt, out);
        }
        MermaidDiagram::Timeline(tl) => {
            render_mermaid_timeline_svg(tl, out);
        }
        MermaidDiagram::Mindmap(mm) => {
            render_mermaid_mindmap_svg(mm, out);
        }
        MermaidDiagram::XyChart(xy) => {
            render_mermaid_xychart_svg(xy, out);
        }
        MermaidDiagram::GitGraph(git) => {
            render_mermaid_gitgraph_svg(git, out);
        }
    }
    out.push_str(MERMAID_CARD_CLOSE);
}

/// Runs 3-color DFS from `u` to collect acyclic forward edges for static Mermaid SVG layout.
///
/// # Arguments
///
/// - `usize` - Current node index.
/// - `&[Vec<usize>]` - Directed adjacency lists.
/// - `&mut [u8]` - Visitation state (`0` unvisited, `1` active stack, `2` done).
/// - `&mut Vec<(usize, usize)>` - Collected DAG edges.
fn dfs_svg_dag_edges(
    tex_u: usize,
    adj: &[Vec<usize>],
    state: &mut [u8],
    dag_edges: &mut Vec<(usize, usize)>,
) {
    state[tex_u] = 1;
    for &item_val in adj[tex_u].iter() {
        if tex_u == item_val || state[item_val] == 1 {
            continue;
        }
        dag_edges.push((tex_u, item_val));
        if state[item_val] == 0 {
            dfs_svg_dag_edges(item_val, adj, state, dag_edges);
        }
    }
    state[tex_u] = 2;
}

/// Validates and escapes a Mermaid CSS color literal (`#hex` or safe alphanumeric name) for inline SVG attributes.
///
/// # Arguments
///
/// - `Option<&String>` - Optional CSS color string from `style` or `classDef`.
/// - `&str` - Fallback CSS color value.
///
/// # Returns
///
/// - `String` - Safe SVG fill/stroke/text color attribute string.
fn safe_svg_color(opt: Option<&String>, fallback: &str) -> String {
    if let Some(raw) = opt {
        let trimmed: &str = raw.trim();
        let valid: bool = !trimmed.is_empty()
            && trimmed.len() <= 32
            && trimmed.bytes().all(|blue_val: u8| {
                blue_val.is_ascii_alphanumeric() || blue_val == BYTE_HASH || blue_val == BYTE_DASH
            });
        if valid {
            return trimmed.to_string();
        }
    }
    fallback.to_string()
}

/// Returns whether a Mermaid flowchart node belongs to subgraph `target_sg` directly or via ancestor subgraphs.
///
/// # Arguments
///
/// - `Option<usize>` - Node's direct enclosing subgraph index.
/// - `usize` - Candidate enclosing subgraph index.
/// - `&[MermaidSubgraph]` - All subgraphs in the flowchart.
///
/// # Returns
///
/// - `bool` - `true` when the node lies inside `target_sg`.
fn node_in_subgraph(
    mut cur: Option<usize>,
    target_sg: usize,
    subgraphs: &[MermaidSubgraph],
) -> bool {
    let mut hops: usize = 0;
    while let Some(idx) = cur {
        if idx == target_sg {
            return true;
        }
        hops += 1;
        if hops > subgraphs.len() {
            break;
        }
        cur = subgraphs
            .get(idx)
            .and_then(|sg: &MermaidSubgraph| sg.get_parent());
    }
    false
}

/// Computes the nesting depth of a subgraph for layered padding and outer-to-inner rendering order.
///
/// # Arguments
///
/// - `usize` - Subgraph index.
/// - `&[MermaidSubgraph]` - All subgraphs in the flowchart.
///
/// # Returns
///
/// - `usize` - Nesting depth (`0` = top-level subgraph).
fn subgraph_depth(sg_idx: usize, subgraphs: &[MermaidSubgraph]) -> usize {
    let mut depth: usize = 0;
    let mut cur: Option<usize> = subgraphs
        .get(sg_idx)
        .and_then(|sg: &MermaidSubgraph| sg.get_parent());
    while let Some(parent_idx) = cur {
        depth += 1;
        if depth > subgraphs.len() {
            break;
        }
        cur = subgraphs
            .get(parent_idx)
            .and_then(|sg: &MermaidSubgraph| sg.get_parent());
    }
    depth
}

/// Renders a Mermaid flowchart or state machine AST as a themed inline SVG supporting all 18 node shapes, nested subgraphs, custom styling, and all edge styles.
///
/// # Arguments
///
/// - `&MermaidFlowchart` - Parsed flowchart or state graph.
/// - `usize` - 1-based diagram counter unique within the page for SVG marker IDs.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_flow_svg(fc: &MermaidFlowchart, diagram_id: usize, out: &mut String) {
    let item_count: usize = fc.get_nodes().len();
    if item_count == 0 {
        return;
    }
    let mut id_map: HashMap<&str, usize> = HashMap::with_capacity(item_count);
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        let _: Option<usize> = id_map.insert(node.get_id().as_str(), idx);
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); item_count];
    let mut in_deg: Vec<usize> = vec![0; item_count];
    for edge in fc.get_edges().iter() {
        if let (Some(&tex_u), Some(&item_val)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) && tex_u != item_val
        {
            adj[tex_u].push(item_val);
            in_deg[item_val] += 1;
        }
    }
    let mut visit_state: Vec<u8> = vec![0; item_count];
    let mut dag_edges: Vec<(usize, usize)> = Vec::with_capacity(fc.get_edges().len());
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        if node.get_shape() == MermaidNodeShape::StateStart && visit_state[idx] == 0 {
            dfs_svg_dag_edges(idx, &adj, &mut visit_state, &mut dag_edges);
        }
    }
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        if in_deg[idx] == 0
            && node.get_shape() != MermaidNodeShape::StateEnd
            && visit_state[idx] == 0
        {
            dfs_svg_dag_edges(idx, &adj, &mut visit_state, &mut dag_edges);
        }
    }
    for idx in 0..item_count {
        if visit_state[idx] == 0 {
            dfs_svg_dag_edges(idx, &adj, &mut visit_state, &mut dag_edges);
        }
    }
    let mut layers: Vec<usize> = vec![0; item_count];
    for _ in 0..item_count {
        let mut changed: bool = false;
        for &(bary_u, tex_v) in dag_edges.iter() {
            if layers[tex_v] <= layers[bary_u] && layers[bary_u] + 1 < item_count {
                layers[tex_v] = layers[bary_u] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for edge in fc.get_edges().iter() {
        if let (Some(&unit_u), Some(&bary_v)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) && unit_u != bary_v
            && fc.get_nodes()[bary_v].get_shape() == MermaidNodeShape::StateEnd
            && layers[bary_v] <= layers[unit_u]
        {
            layers[bary_v] = layers[unit_u] + 1;
        }
    }
    let max_layer: usize = layers.iter().copied().max().unwrap_or(0);
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); max_layer + 1];
    for (idx, &lay) in layers.iter().enumerate() {
        buckets[lay].push(idx);
    }
    let horiz: bool = matches!(
        fc.get_direction(),
        MermaidFlowDirection::LeftRight | MermaidFlowDirection::RightLeft
    );
    let reversed: bool = matches!(
        fc.get_direction(),
        MermaidFlowDirection::RightLeft | MermaidFlowDirection::BottomTop
    );
    let node_sizes: Vec<(f32, f32)> = fc
        .get_nodes()
        .iter()
        .map(|node: &MermaidFlowNode| {
            let chars: f32 = node.get_label().chars().count() as f32;
            match node.get_shape() {
                MermaidNodeShape::StateStart | MermaidNodeShape::StateEnd => (24.0, 24.0),
                MermaidNodeShape::ForkJoin => {
                    if horiz {
                        (10.0, 64.0)
                    } else {
                        (88.0, 10.0)
                    }
                }
                MermaidNodeShape::Circle | MermaidNodeShape::DoubleCircle => {
                    let delta_val: f32 = SafeSync::clamp_f32(chars * 7.6 + 28.0, 54.0, 102.0);
                    (delta_val, delta_val)
                }
                MermaidNodeShape::Diamond => {
                    let width_val: f32 = SafeSync::clamp_f32(chars * 8.0 + 48.0, 112.0, 204.0);
                    (width_val, 60.0)
                }
                MermaidNodeShape::Hexagon
                | MermaidNodeShape::Parallelogram
                | MermaidNodeShape::ParallelogramAlt
                | MermaidNodeShape::Trapezoid
                | MermaidNodeShape::TrapezoidAlt
                | MermaidNodeShape::Asymmetric => {
                    let span_width: f32 = SafeSync::clamp_f32(chars * 7.8 + 46.0, 112.0, 224.0);
                    (span_width, 42.0)
                }
                MermaidNodeShape::Cylinder => {
                    let weight_val: f32 = SafeSync::clamp_f32(chars * 7.6 + 38.0, 104.0, 212.0);
                    (weight_val, 48.0)
                }
                _ => {
                    let width_val_primary: f32 =
                        SafeSync::clamp_f32(chars * 7.6 + 36.0, 96.0, 216.0);
                    (width_val_primary, 40.0)
                }
            }
        })
        .collect();
    let has_sg: bool = !fc.get_subgraphs().is_empty();
    let pad: f32 = if has_sg { 44.0 } else { 28.0 };
    let main_gap: f32 = if horiz { 58.0 } else { 48.0 };
    let cross_gap: f32 = 28.0;
    let layer_count: usize = buckets.len();
    let mut layer_main: Vec<f32> = vec![0.0; layer_count];
    let mut layer_cross: Vec<f32> = vec![0.0; layer_count];
    for (li, items) in buckets.iter().enumerate() {
        let mut max_m: f32 = 0.0;
        let mut sum_c: f32 = 0.0;
        for (pos, &ni) in items.iter().enumerate() {
            let (nw, nh): (f32, f32) = node_sizes[ni];
            if horiz {
                max_m = max_m.max(nw);
                sum_c += nh;
            } else {
                max_m = max_m.max(nh);
                sum_c += nw;
            }
            if pos + 1 < items.len() {
                sum_c += cross_gap;
            }
        }
        layer_main[li] = max_m;
        layer_cross[li] = sum_c;
    }
    let total_main: f32 =
        layer_main.iter().sum::<f32>() + (layer_count.saturating_sub(1) as f32) * main_gap;
    let total_cross: f32 = layer_cross.iter().copied().fold(0.0_f32, f32::max);
    let mut rects: Vec<(f32, f32, f32, f32)> = vec![(0.0, 0.0, 0.0, 0.0); item_count];
    let mut main_cur: f32 = pad;
    let order: Vec<usize> = if reversed {
        (0..layer_count).rev().collect()
    } else {
        (0..layer_count).collect()
    };
    for li in order.into_iter() {
        let items: &[usize] = &buckets[li];
        let band_m: f32 = layer_main[li];
        let band_c: f32 = layer_cross[li];
        let mut cross_cur: f32 = pad + (total_cross - band_c) * 0.5;
        for &ni in items.iter() {
            let (nw, nh): (f32, f32) = node_sizes[ni];
            if horiz {
                rects[ni] = (main_cur + (band_m - nw) * 0.5, cross_cur, nw, nh);
                cross_cur += nh + cross_gap;
            } else {
                rects[ni] = (cross_cur, main_cur + (band_m - nh) * 0.5, nw, nh);
                cross_cur += nw + cross_gap;
            }
        }
        main_cur += band_m + main_gap;
    }
    let (mut svg_w, svg_h): (f32, f32) = if horiz {
        (
            (total_main + pad * 2.0).max(380.0),
            (total_cross + pad * 2.0).max(160.0),
        )
    } else {
        (
            (total_cross + pad * 2.0).max(380.0),
            (total_main + pad * 2.0).max(160.0),
        )
    };
    for edge in fc.get_edges().iter() {
        if let (Some(&upper_val), Some(&sample_val)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) && upper_val == sample_val
        {
            let (ux, _, uw, _): (f32, f32, f32, f32) = rects[upper_val];
            let lbl_extra: f32 = if edge.get_label().trim().is_empty() {
                0.0
            } else {
                (edge.get_label().trim().chars().count() as f32) * 6.8 + 16.0
            };
            svg_w = svg_w.max(ux + uw + 54.0 + lbl_extra);
        }
    }
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid diagram\">"
    );
    write_mermaid_svg_marker_defs(diagram_id, out);
    if has_sg {
        let mut sg_order: Vec<(usize, usize)> = (0..fc.get_subgraphs().len())
            .map(|item_index: usize| (subgraph_depth(item_index, fc.get_subgraphs()), item_index))
            .collect();
        sg_order.sort_by_key(|&(distance_val, outer_index): &(usize, usize)| {
            (distance_val, outer_index)
        });
        let max_depth: usize = sg_order
            .iter()
            .map(|&(depth_val, _): &(usize, usize)| depth_val)
            .max()
            .unwrap_or(0);
        for (depth, sg_idx) in sg_order.into_iter() {
            let mut min_x: f32 = f32::MAX;
            let mut min_y: f32 = f32::MAX;
            let mut max_x: f32 = f32::MIN;
            let mut max_y: f32 = f32::MIN;
            let mut found: bool = false;
            for (ni, node) in fc.get_nodes().iter().enumerate() {
                if node_in_subgraph(node.get_subgraph(), sg_idx, fc.get_subgraphs()) {
                    let (rx, ry, rw, rh): (f32, f32, f32, f32) = rects[ni];
                    min_x = min_x.min(rx);
                    min_y = min_y.min(ry);
                    max_x = max_x.max(rx + rw);
                    max_y = max_y.max(ry + rh);
                    found = true;
                }
            }
            if !found {
                continue;
            }
            let extra: f32 = ((max_depth - depth) as f32) * 10.0;
            let sx: f32 = (min_x - 14.0 - extra).max(4.0);
            let sy: f32 = (min_y - 26.0 - extra).max(4.0);
            let stroke_width: f32 = (max_x - min_x + 28.0 + extra * 2.0).min(svg_w - sx - 4.0);
            let sh: f32 = (max_y - min_y + 40.0 + extra * 2.0).min(svg_h - sy - 4.0);
            let accent: &str = MERMAID_SVG_PALETTE[sg_idx % MERMAID_SVG_PALETTE.len()];
            let sg_title: &str = fc.get_subgraphs()[sg_idx].get_title().as_str();
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{sx:.1}\" y=\"{sy:.1}\" width=\"{stroke_width:.1}\" height=\"{sh:.1}\" rx=\"8\" fill=\"var(--muted)\" fill-opacity=\"0.42\" stroke=\"{accent}\" stroke-width=\"1.3\" stroke-dasharray=\"5 3\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"700\" fill=\"{accent}\">",
                sx + 10.0,
                sy + 15.0
            );
            push_escaped_html(out, sg_title);
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    for edge in fc.get_edges().iter() {
        if let (Some(&upper_val), Some(&sample_val)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) {
            let (ux, uy, uw, uh): (f32, f32, f32, f32) = rects[upper_val];
            let (vx, vy, vw, vh): (f32, f32, f32, f32) = rects[sample_val];
            let (x1, y1, x2, y2): (f32, f32, f32, f32) = if horiz {
                let sx: f32 = if vx >= ux { ux + uw } else { ux };
                let tx: f32 = if vx >= ux { vx } else { vx + vw };
                (sx, uy + uh * 0.5, tx, vy + vh * 0.5)
            } else {
                let sy: f32 = if vy >= uy { uy + uh } else { uy };
                let ty: f32 = if vy >= uy { vy } else { vy + vh };
                (ux + uw * 0.5, sy, vx + vw * 0.5, ty)
            };
            let style: MermaidEdgeStyle = edge.get_style();
            let dash: &str = match style {
                MermaidEdgeStyle::Dashed
                | MermaidEdgeStyle::DashedPlain
                | MermaidEdgeStyle::DashedBidir
                | MermaidEdgeStyle::DashedOpenArrow
                | MermaidEdgeStyle::DashedAsyncArrow
                | MermaidEdgeStyle::DashedCrossArrow => MERMAID_SVG_DASH_ATTR,
                _ => "",
            };
            let source_width: f32 = match style {
                MermaidEdgeStyle::Thick
                | MermaidEdgeStyle::ThickPlain
                | MermaidEdgeStyle::ThickBidir => 2.6,
                _ => 1.6,
            };
            let marker_start: String = match style {
                MermaidEdgeStyle::Bidir
                | MermaidEdgeStyle::DashedBidir
                | MermaidEdgeStyle::ThickBidir => {
                    mermaid_marker_attr(SVG_ATTR_MARKER_START, MERMAID_MARKER_ARROW, diagram_id)
                }
                MermaidEdgeStyle::CircleBoth => {
                    mermaid_marker_attr(SVG_ATTR_MARKER_START, MERMAID_MARKER_CIRCLE, diagram_id)
                }
                MermaidEdgeStyle::CrossBoth => {
                    mermaid_marker_attr(SVG_ATTR_MARKER_START, MERMAID_MARKER_CROSS, diagram_id)
                }
                _ => String::new(),
            };
            let marker_end: String = match style {
                MermaidEdgeStyle::Plain
                | MermaidEdgeStyle::DashedPlain
                | MermaidEdgeStyle::ThickPlain => String::new(),
                MermaidEdgeStyle::CircleEnd | MermaidEdgeStyle::CircleBoth => {
                    mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_CIRCLE, diagram_id)
                }
                MermaidEdgeStyle::CrossEnd
                | MermaidEdgeStyle::CrossBoth
                | MermaidEdgeStyle::CrossArrow
                | MermaidEdgeStyle::DashedCrossArrow => {
                    mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_CROSS, diagram_id)
                }
                _ => mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_ARROW, diagram_id),
            };
            let (mx, my): (f32, f32) = if upper_val == sample_val {
                let sx: f32 = ux + uw;
                let sy1: f32 = uy + uh * 0.25;
                let sy2: f32 = uy + uh * 0.75;
                let ctrl_x: f32 = sx + 40.0;
                let _: fmt::Result = write!(
                    out,
                    "<path d=\"M {sx:.1} {sy1:.1} C {ctrl_x:.1} {:.1} {ctrl_x:.1} {:.1} {sx:.1} {sy2:.1}\" fill=\"none\" stroke=\"var(--muted-fg)\" stroke-width=\"{source_width:.1}\"{dash}{marker_start}{marker_end}/>",
                    uy - 10.0,
                    uy + uh + 10.0
                );
                (sx + 34.0, uy + uh * 0.5)
            } else {
                let _: fmt::Result = write!(
                    out,
                    "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"{source_width:.1}\"{dash}{marker_start}{marker_end}/>"
                );
                ((x1 + x2) * 0.5, (y1 + y2) * 0.5)
            };
            let text_value: &str = edge.get_label().trim();
            if !text_value.is_empty() {
                let border_width: f32 =
                    ((text_value.chars().count() as f32) * 6.8 + 12.0).max(28.0);
                let bx: f32 = if upper_val == sample_val {
                    mx
                } else {
                    mx - border_width * 0.5
                };
                let label_cx: f32 = bx + border_width * 0.5;
                let by: f32 = my - 10.0;
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{border_width:.1}\" height=\"20\" rx=\"4\" fill=\"var(--muted)\" stroke=\"var(--border)\" stroke-width=\"1\"/><text x=\"{label_cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" font-weight=\"600\" fill=\"var(--muted-fg)\">",
                    my + 4.0
                );
                push_escaped_html(out, text_value);
                out.push_str(SVG_TEXT_CLOSE);
            }
        }
    }
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        let (rx, ry, rw, rh): (f32, f32, f32, f32) = rects[idx];
        let cx: f32 = rx + rw * 0.5;
        let cy: f32 = ry + rh * 0.5;
        let default_accent: &str = MERMAID_SVG_PALETTE[idx % MERMAID_SVG_PALETTE.len()];
        let fill: String = safe_svg_color(node.try_get_fill().as_ref(), MERMAID_SVG_VAR_MUTED);
        let stroke: String = safe_svg_color(node.try_get_stroke().as_ref(), default_accent);
        let text_col: String =
            safe_svg_color(node.try_get_text_color().as_ref(), MERMAID_SVG_VAR_FG);
        match node.get_shape() {
            MermaidNodeShape::StateStart => {
                let _: fmt::Result = write!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"9\" fill=\"var(--fg)\"/>"
                );
            }
            MermaidNodeShape::StateEnd => {
                let _: fmt::Result = write!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"10\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"2\"/><circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"5.5\" fill=\"var(--fg)\"/>"
                );
            }
            MermaidNodeShape::ForkJoin => {
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" rx=\"4\" fill=\"var(--fg)\"/>"
                );
            }
            MermaidNodeShape::Diamond => {
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{cx:.1},{ry:.1} {:.1},{cy:.1} {cx:.1},{:.1} {rx:.1},{cy:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + rw,
                    ry + rh
                );
            }
            MermaidNodeShape::Hexagon => {
                let ins: f32 = 14.0;
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{:.1},{ry:.1} {:.1},{ry:.1} {:.1},{cy:.1} {:.1},{:.1} {:.1},{:.1} {rx:.1},{cy:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + ins,
                    rx + rw - ins,
                    rx + rw,
                    rx + rw - ins,
                    ry + rh,
                    rx + ins,
                    ry + rh
                );
            }
            MermaidNodeShape::Parallelogram => {
                let skew: f32 = 14.0;
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{:.1},{ry:.1} {:.1},{ry:.1} {:.1},{:.1} {rx:.1},{:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + skew,
                    rx + rw,
                    rx + rw - skew,
                    ry + rh,
                    ry + rh
                );
            }
            MermaidNodeShape::ParallelogramAlt => {
                let skew: f32 = 14.0;
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{rx:.1},{ry:.1} {:.1},{ry:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + rw - skew,
                    rx + rw,
                    ry + rh,
                    rx + skew,
                    ry + rh
                );
            }
            MermaidNodeShape::Trapezoid => {
                let ins: f32 = 14.0;
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{:.1},{ry:.1} {:.1},{ry:.1} {:.1},{:.1} {rx:.1},{:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + ins,
                    rx + rw - ins,
                    rx + rw,
                    ry + rh,
                    ry + rh
                );
            }
            MermaidNodeShape::TrapezoidAlt => {
                let ins: f32 = 14.0;
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{rx:.1},{ry:.1} {:.1},{ry:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + rw,
                    rx + rw - ins,
                    ry + rh,
                    rx + ins,
                    ry + rh
                );
            }
            MermaidNodeShape::Asymmetric => {
                let notch: f32 = 12.0;
                let _: fmt::Result = write!(
                    out,
                    "<polygon points=\"{rx:.1},{ry:.1} {:.1},{ry:.1} {:.1},{:.1} {rx:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + rw,
                    rx + rw,
                    ry + rh,
                    ry + rh,
                    rx + notch
                );
            }
            MermaidNodeShape::Circle => {
                let red_val: f32 = rw.min(rh) * 0.5;
                let _: fmt::Result = write!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{red_val:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>"
                );
            }
            MermaidNodeShape::DoubleCircle => {
                let radius_val: f32 = rw.min(rh) * 0.5;
                let r_in: f32 = (radius_val - 4.5).max(4.0);
                let _: fmt::Result = write!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{radius_val:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/><circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r_in:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1.4\"/>"
                );
            }
            MermaidNodeShape::Subroutine => {
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" rx=\"4\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/><line x1=\"{:.1}\" y1=\"{ry:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.4\"/><line x1=\"{:.1}\" y1=\"{ry:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.4\"/>",
                    rx + 9.0,
                    rx + 9.0,
                    ry + rh,
                    rx + rw - 9.0,
                    rx + rw - 9.0,
                    ry + rh
                );
            }
            MermaidNodeShape::Cylinder => {
                let rx_e: f32 = rw * 0.5;
                let ry_e: f32 = 7.0;
                let body_y: f32 = ry + ry_e;
                let body_h: f32 = (rh - ry_e * 2.0).max(12.0);
                let bot_y: f32 = body_y + body_h;
                let _: fmt::Result = write!(
                    out,
                    "<path d=\"M {rx:.1} {body_y:.1} L {rx:.1} {bot_y:.1} A {rx_e:.1} {ry_e:.1} 0 0 0 {:.1} {bot_y:.1} L {:.1} {body_y:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/><ellipse cx=\"{cx:.1}\" cy=\"{body_y:.1}\" rx=\"{rx_e:.1}\" ry=\"{ry_e:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                    rx + rw,
                    rx + rw
                );
            }
            MermaidNodeShape::Stadium => {
                let rad: f32 = rh * 0.5;
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" rx=\"{rad:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>"
                );
            }
            MermaidNodeShape::Rounded => {
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" rx=\"10\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>"
                );
            }
            MermaidNodeShape::Note => {
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" rx=\"5\" fill=\"{fill}\" stroke=\"var(--warn)\" stroke-width=\"1.5\" stroke-dasharray=\"4 2\"/>"
                );
            }
            MermaidNodeShape::Box => {
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" rx=\"5\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>"
                );
            }
        }
        let label_str: &str = node.get_label().trim();
        if !label_str.is_empty() && !matches!(node.get_shape(), MermaidNodeShape::ForkJoin) {
            let _: fmt::Result = write!(
                out,
                "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"12\" font-weight=\"600\" fill=\"{text_col}\">",
                cy + 4.0
            );
            push_escaped_html(out, label_str);
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `sequenceDiagram` AST as a themed inline SVG supporting actors, autonumbering, activations, notes, and nested control blocks.
///
/// # Arguments
///
/// - `&MermaidSequence` - Parsed sequence diagram.
/// - `usize` - 1-based diagram counter unique within the page for SVG marker IDs.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_sequence_svg(seq: &MermaidSequence, diagram_id: usize, out: &mut String) {
    let p_count: usize = seq.get_participants().len();
    if p_count == 0 {
        return;
    }
    let col_w: f32 = 176.0;
    let pad: f32 = 28.0;
    let box_w: f32 = 132.0;
    let box_h: f32 = 38.0;
    let row_h: f32 = 44.0;
    let msg_count: usize = seq.get_messages().len();
    let mut svg_w: f32 = ((p_count as f32) * col_w + pad * 2.0).max(400.0);
    for msg in seq.get_messages().iter() {
        if !msg.get_is_note() && msg.get_from_idx() == msg.get_to_idx() {
            let cx: f32 = pad + (msg.get_from_idx() as f32) * col_w + col_w * 0.5;
            let num_extra: usize = if seq.get_autonumber() { 4 } else { 0 };
            let label_w: f32 = ((msg.get_text().chars().count() + num_extra) as f32) * 7.2;
            svg_w = svg_w.max(cx + 40.0 + label_w + pad);
        }
    }
    let top_y: f32 = pad;
    let life_top: f32 = top_y + box_h;
    let life_bot: f32 = life_top + 28.0 + (msg_count as f32) * row_h + 22.0;
    let svg_h: f32 = life_bot + box_h + pad;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid sequence diagram\">"
    );
    write_mermaid_svg_marker_defs(diagram_id, out);
    let mut centers: Vec<f32> = Vec::with_capacity(p_count);
    for (idx, (_, label)) in seq.get_participants().iter().enumerate() {
        let cx: f32 = pad + (idx as f32) * col_w + col_w * 0.5;
        centers.push(cx);
        let accent: &str = MERMAID_SVG_PALETTE[idx % MERMAID_SVG_PALETTE.len()];
        let is_actor: bool = seq.get_actor_flags().get(idx).copied().unwrap_or(false);
        let _: fmt::Result = write!(
            out,
            "<line x1=\"{cx:.1}\" y1=\"{life_top:.1}\" x2=\"{cx:.1}\" y2=\"{life_bot:.1}\" stroke=\"var(--border)\" stroke-width=\"1.4\" stroke-dasharray=\"5 4\"/>"
        );
        for by in [top_y, life_bot].into_iter() {
            if is_actor {
                let head_y: f32 = by + 8.0;
                let _: fmt::Result = write!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{head_y:.1}\" r=\"5\" fill=\"none\" stroke=\"{accent}\" stroke-width=\"1.6\"/><path d=\"M {cx:.1} {:.1} L {cx:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1} M {cx:.1} {:.1} L {:.1} {:.1} M {cx:.1} {:.1} L {:.1} {:.1}\" stroke=\"{accent}\" stroke-width=\"1.5\" fill=\"none\"/><text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11.5\" font-weight=\"600\" fill=\"var(--fg)\">",
                    head_y + 5.0,
                    head_y + 15.0,
                    cx - 8.0,
                    head_y + 9.0,
                    cx + 8.0,
                    head_y + 9.0,
                    head_y + 15.0,
                    cx - 6.0,
                    head_y + 22.0,
                    head_y + 15.0,
                    cx + 6.0,
                    head_y + 22.0,
                    by + 36.0
                );
                push_escaped_html(out, label);
                out.push_str(SVG_TEXT_CLOSE);
            } else {
                let bx: f32 = cx - box_w * 0.5;
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{box_w:.1}\" height=\"{box_h:.1}\" rx=\"7\" fill=\"var(--muted)\" stroke=\"{accent}\" stroke-width=\"1.6\"/><text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"12\" font-weight=\"600\" fill=\"var(--fg)\">",
                    by + 23.0
                );
                push_escaped_html(out, label);
                out.push_str(SVG_TEXT_CLOSE);
            }
        }
    }
    for blk in seq.get_blocks().iter() {
        let inset: f32 = 12.0 + (blk.get_depth() as f32) * 8.0;
        let bx: f32 = inset;
        let border_width: f32 = (svg_w - inset * 2.0).max(80.0);
        let by: f32 = life_top + 12.0 + (blk.get_start_row() as f32) * row_h;
        let bh: f32 =
            ((blk.get_end_row().saturating_sub(blk.get_start_row()) + 1) as f32) * row_h + 16.0;
        let kw: &str = match blk.get_kind() {
            MermaidSeqBlockKind::Loop => "loop",
            MermaidSeqBlockKind::Alt => "alt",
            MermaidSeqBlockKind::Opt => "opt",
            MermaidSeqBlockKind::Par => "par",
            MermaidSeqBlockKind::Critical => "critical",
            MermaidSeqBlockKind::Break => "break",
            MermaidSeqBlockKind::Rect => "rect",
        };
        let _: fmt::Result = write!(
            out,
            "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{border_width:.1}\" height=\"{bh:.1}\" rx=\"6\" fill=\"var(--muted)\" fill-opacity=\"0.28\" stroke=\"var(--important)\" stroke-width=\"1.2\" stroke-dasharray=\"4 3\"/><rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"58\" height=\"18\" rx=\"4\" fill=\"var(--important)\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10\" font-weight=\"700\" fill=\"#ffffff\">{kw}</text>",
            bx + 29.0,
            by + 12.5
        );
        if !blk.get_label().is_empty() {
            let _: fmt::Result = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10.5\" font-weight=\"600\" fill=\"var(--muted-fg)\">[",
                bx + 66.0,
                by + 13.0
            );
            push_escaped_html(out, blk.get_label());
            out.push_str(SVG_BRACKET_TEXT_CLOSE);
        }
        for div in blk.get_dividers().iter() {
            let dy: f32 = life_top + 14.0 + (div.get_row_idx() as f32) * row_h;
            let _: fmt::Result = write!(
                out,
                "<line x1=\"{bx:.1}\" y1=\"{dy:.1}\" x2=\"{:.1}\" y2=\"{dy:.1}\" stroke=\"var(--important)\" stroke-width=\"1\" stroke-dasharray=\"4 3\"/>",
                bx + border_width
            );
            if !div.get_label().is_empty() {
                let _: fmt::Result = write!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"var(--muted-fg)\">[",
                    bx + 10.0,
                    dy + 12.0
                );
                push_escaped_html(out, div.get_label());
                out.push_str(SVG_BRACKET_TEXT_CLOSE);
            }
        }
    }
    for act in seq.get_activations().iter() {
        if let Some(&cx) = centers.get(act.get_participant_idx()) {
            let ay: f32 = life_top + 24.0 + (act.get_start_row() as f32) * row_h;
            let ah: f32 =
                ((act.get_end_row().saturating_sub(act.get_start_row()) + 1) as f32) * row_h;
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{:.1}\" y=\"{ay:.1}\" width=\"10\" height=\"{ah:.1}\" rx=\"2\" fill=\"var(--link)\" fill-opacity=\"0.35\" stroke=\"var(--link)\" stroke-width=\"1.2\"/>",
                cx - 5.0
            );
        }
    }
    let mut seq_num: usize = 0;
    for (idx, msg) in seq.get_messages().iter().enumerate() {
        let pos_y: f32 = life_top + 32.0 + (idx as f32) * row_h;
        let x1: f32 = centers.get(msg.get_from_idx()).copied().unwrap_or(pad);
        let x2: f32 = centers.get(msg.get_to_idx()).copied().unwrap_or(pad);
        if msg.get_is_note() {
            let note_width_raw: f32 =
                ((msg.get_text().chars().count() as f32) * 7.2 + 28.0).max((x2 - x1).abs() + 72.0);
            let nw: f32 = SafeSync::clamp_f32(note_width_raw, 112.0, svg_w - 24.0);
            let nx: f32 = match msg.get_note_placement() {
                MermaidSeqNotePlacement::LeftOf => (x1 - nw - 12.0).max(8.0),
                MermaidSeqNotePlacement::RightOf => (x1 + 12.0).min(svg_w - nw - 8.0),
                MermaidSeqNotePlacement::Over => {
                    SafeSync::clamp_f32((x1 + x2) * 0.5 - nw * 0.5, 8.0, svg_w - nw - 8.0)
                }
            };
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{nx:.1}\" y=\"{:.1}\" width=\"{nw:.1}\" height=\"26\" rx=\"5\" fill=\"var(--muted)\" stroke=\"var(--warn)\" stroke-width=\"1.4\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11.5\" fill=\"var(--fg)\">",
                pos_y - 13.0,
                nx + nw * 0.5,
                pos_y + 4.0
            );
            push_escaped_html(out, msg.get_text());
            out.push_str(SVG_TEXT_CLOSE);
        } else {
            seq_num += 1;
            let style: MermaidEdgeStyle = msg.get_style();
            let dash: &str = match style {
                MermaidEdgeStyle::Dashed
                | MermaidEdgeStyle::DashedOpenArrow
                | MermaidEdgeStyle::DashedAsyncArrow
                | MermaidEdgeStyle::DashedCrossArrow => MERMAID_SVG_DASH_ATTR,
                _ => "",
            };
            let marker: String = match style {
                MermaidEdgeStyle::CrossArrow | MermaidEdgeStyle::DashedCrossArrow => {
                    mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_CROSS, diagram_id)
                }
                MermaidEdgeStyle::OpenArrow | MermaidEdgeStyle::DashedOpenArrow => String::new(),
                _ => mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_ARROW, diagram_id),
            };
            if msg.get_from_idx() == msg.get_to_idx() {
                let loop_w: f32 = 34.0;
                let _: fmt::Result = write!(
                    out,
                    "<path d=\"M {x1:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {x1:.1} {:.1}\" fill=\"none\" stroke=\"var(--muted-fg)\" stroke-width=\"1.6\"{dash}{marker}/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11.5\" font-weight=\"500\" fill=\"var(--fg)\">",
                    pos_y - 8.0,
                    x1 + loop_w,
                    pos_y - 8.0,
                    x1 + loop_w,
                    pos_y + 10.0,
                    pos_y + 10.0,
                    x1 + loop_w + 6.0,
                    pos_y + 3.0
                );
            } else {
                let _: fmt::Result = write!(
                    out,
                    "<line x1=\"{x1:.1}\" y1=\"{pos_y:.1}\" x2=\"{x2:.1}\" y2=\"{pos_y:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"1.6\"{dash}{marker}/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11.5\" font-weight=\"500\" fill=\"var(--fg)\">",
                    (x1 + x2) * 0.5,
                    pos_y - 7.0
                );
            }
            if seq.get_autonumber() {
                let _: fmt::Result = write!(out, "{seq_num}. ");
            }
            push_escaped_html(out, msg.get_text());
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `classDiagram` AST as a themed inline SVG with stereotypes and UML relationship markers.
///
/// # Arguments
///
/// - `&MermaidClassDiagram` - Parsed class diagram.
/// - `usize` - 1-based diagram counter unique within the page for SVG marker IDs.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_class_svg(cls: &MermaidClassDiagram, diagram_id: usize, out: &mut String) {
    let count: usize = cls.get_classes().len();
    if count == 0 {
        return;
    }
    let pad: f32 = 24.0;
    let gap: f32 = 44.0;
    let box_w: f32 = 188.0;
    let mut max_h: f32 = 68.0;
    for char_item in cls.get_classes().iter() {
        let extra: f32 = if char_item.get_stereotype().is_empty() {
            0.0
        } else {
            16.0
        };
        let height_val: f32 = 34.0 + extra + (char_item.get_members().len() as f32) * 18.0 + 12.0;
        max_h = max_h.max(height_val);
    }
    let svg_w: f32 = pad * 2.0 + (count as f32) * box_w + (count.saturating_sub(1) as f32) * gap;
    let svg_h: f32 = pad * 2.0 + max_h + 28.0;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid class diagram\">"
    );
    write_mermaid_svg_marker_defs(diagram_id, out);
    let mut pos_map: HashMap<&str, (f32, f32, f32)> = HashMap::with_capacity(count);
    for (idx, color_item) in cls.get_classes().iter().enumerate() {
        let pos_x: f32 = pad + (idx as f32) * (box_w + gap);
        let has_stereo: bool = !color_item.get_stereotype().is_empty();
        let header_h: f32 = if has_stereo { 46.0 } else { 30.0 };
        let span_height: f32 = header_h + (color_item.get_members().len() as f32) * 18.0 + 16.0;
        let _: Option<(f32, f32, f32)> =
            pos_map.insert(color_item.get_name().as_str(), (pos_x, pad, span_height));
        let accent: &str = MERMAID_SVG_PALETTE[idx % MERMAID_SVG_PALETTE.len()];
        let _: fmt::Result = write!(
            out,
            "<rect x=\"{pos_x:.1}\" y=\"{pad:.1}\" width=\"{box_w:.1}\" height=\"{span_height:.1}\" rx=\"7\" fill=\"var(--muted)\" stroke=\"{accent}\" stroke-width=\"1.6\"/><line x1=\"{pos_x:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--border)\" stroke-width=\"1\"/>",
            pad + header_h,
            pos_x + box_w,
            pad + header_h
        );
        if has_stereo {
            let _: fmt::Result = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10\" font-style=\"italic\" fill=\"{accent}\">&lt;&lt;",
                pos_x + box_w * 0.5,
                pad + 15.0
            );
            push_escaped_html(out, color_item.get_stereotype());
            out.push_str("&gt;&gt;</text>");
        }
        let name_y: f32 = if has_stereo { pad + 34.0 } else { pad + 20.0 };
        let _: fmt::Result = write!(
            out,
            "<text x=\"{:.1}\" y=\"{name_y:.1}\" text-anchor=\"middle\" font-size=\"12.5\" font-weight=\"700\" fill=\"var(--fg)\">",
            pos_x + box_w * 0.5
        );
        push_escaped_html(out, color_item.get_name());
        out.push_str(SVG_TEXT_CLOSE);
        for (mi, mem) in color_item.get_members().iter().enumerate() {
            let _: fmt::Result = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"var(--muted-fg)\">",
                pos_x + 10.0,
                pad + header_h + 18.0 + (mi as f32) * 18.0
            );
            push_escaped_html(out, mem);
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    for rel in cls.get_relations().iter() {
        if let (Some(&(x1, y1, h1)), Some(&(x2, y2, h2))) = (
            pos_map.get(rel.get_from().as_str()),
            pos_map.get(rel.get_to().as_str()),
        ) {
            let sx: f32 = if x2 >= x1 { x1 + box_w } else { x1 };
            let tx: f32 = if x2 >= x1 { x2 } else { x2 + box_w };
            let sy: f32 = y1 + h1 * 0.5;
            let ty: f32 = y2 + h2 * 0.5;
            let dash: &str = match rel.get_style() {
                MermaidEdgeStyle::Dashed | MermaidEdgeStyle::DashedPlain => MERMAID_SVG_DASH_ATTR,
                _ => "",
            };
            let (m_start, m_end): (String, String) = match rel.get_rel_kind() {
                MermaidClassRelKind::Inheritance | MermaidClassRelKind::Realization => (
                    String::new(),
                    mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_INHERIT, diagram_id),
                ),
                MermaidClassRelKind::Composition => (
                    mermaid_marker_attr(SVG_ATTR_MARKER_START, MERMAID_MARKER_COMP, diagram_id),
                    String::new(),
                ),
                MermaidClassRelKind::Aggregation => (
                    mermaid_marker_attr(SVG_ATTR_MARKER_START, MERMAID_MARKER_AGGR, diagram_id),
                    String::new(),
                ),
                MermaidClassRelKind::Link => (String::new(), String::new()),
                MermaidClassRelKind::Association | MermaidClassRelKind::Dependency => (
                    String::new(),
                    mermaid_marker_attr(SVG_ATTR_MARKER_END, MERMAID_MARKER_ARROW, diagram_id),
                ),
            };
            let _: fmt::Result = write!(
                out,
                "<line x1=\"{sx:.1}\" y1=\"{sy:.1}\" x2=\"{tx:.1}\" y2=\"{ty:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"1.5\"{dash}{m_start}{m_end}/>"
            );
            if !rel.get_label().is_empty() {
                let _: fmt::Result = write!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10.5\" fill=\"var(--muted-fg)\">",
                    (sx + tx) * 0.5,
                    (sy + ty) * 0.5 - 6.0
                );
                push_escaped_html(out, rel.get_label());
                out.push_str(SVG_TEXT_CLOSE);
            }
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders an ER crow's-foot cardinality glyph at endpoint `(ex, ey)` pointing inward along `dir_x`.
///
/// # Arguments
///
/// - `&str` - Cardinality token (e.g. `"||"`, `"o{"`, `"|{"`, `"o|"`).
/// - `f32` - Endpoint X coordinate adjacent to the entity edge.
/// - `f32` - Endpoint Y coordinate.
/// - `f32` - Unit horizontal direction toward the middle of the connector (`1.0` or `-1.0`).
/// - `&mut String` - Destination SVG buffer.
fn render_er_card_svg(card: &str, ex: f32, ey: f32, dir_x: f32, out: &mut String) {
    let inner_x: f32 = ex + dir_x * 11.0;
    if card.contains('{') || card.contains('}') {
        let _: fmt::Result = write!(
            out,
            "<path d=\"M {inner_x:.1} {ey:.1} L {ex:.1} {:.1} M {inner_x:.1} {ey:.1} L {ex:.1} {:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"1.4\" fill=\"none\"/>",
            ey - 6.0,
            ey + 6.0
        );
    }
    if card.contains('o') {
        let _: fmt::Result = write!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{ey:.1}\" r=\"3.5\" fill=\"var(--card)\" stroke=\"var(--muted-fg)\" stroke-width=\"1.4\"/>",
            ex + dir_x * 13.0
        );
    }
    if card.contains('|') {
        let bar_x: f32 = ex + dir_x * 6.0;
        let _: fmt::Result = write!(
            out,
            "<line x1=\"{bar_x:.1}\" y1=\"{:.1}\" x2=\"{bar_x:.1}\" y2=\"{:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"1.5\"/>",
            ey - 6.0,
            ey + 6.0
        );
    }
}

/// Renders a Mermaid `erDiagram` AST as a themed inline SVG with typed entity fields and crow's-foot cardinality connectors.
///
/// # Arguments
///
/// - `&MermaidErDiagram` - Parsed ER diagram.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_er_svg(er: &MermaidErDiagram, out: &mut String) {
    let count: usize = er.get_entities().len();
    if count == 0 {
        return;
    }
    let pad: f32 = 24.0;
    let gap: f32 = 72.0;
    let box_w: f32 = 176.0;
    let mut max_h: f32 = 56.0;
    for ent in er.get_entities().iter() {
        let height_val: f32 = 34.0 + (ent.get_attributes().len() as f32) * 18.0 + 12.0;
        max_h = max_h.max(height_val);
    }
    let svg_w: f32 = pad * 2.0 + (count as f32) * box_w + (count.saturating_sub(1) as f32) * gap;
    let svg_h: f32 = pad * 2.0 + max_h + 20.0;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid ER diagram\">"
    );
    let mut pos_map: HashMap<&str, (f32, f32, f32)> = HashMap::with_capacity(count);
    for (idx, ent) in er.get_entities().iter().enumerate() {
        let pos_x: f32 = pad + (idx as f32) * (box_w + gap);
        let span_height: f32 = 34.0 + (ent.get_attributes().len() as f32) * 18.0 + 12.0;
        let _: Option<(f32, f32, f32)> =
            pos_map.insert(ent.get_name().as_str(), (pos_x, pad, span_height));
        let accent: &str = MERMAID_SVG_PALETTE[idx % MERMAID_SVG_PALETTE.len()];
        let _: fmt::Result = write!(
            out,
            "<rect x=\"{pos_x:.1}\" y=\"{pad:.1}\" width=\"{box_w:.1}\" height=\"{span_height:.1}\" rx=\"6\" fill=\"var(--muted)\" stroke=\"{accent}\" stroke-width=\"1.6\"/><line x1=\"{pos_x:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--border)\" stroke-width=\"1\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"12.5\" font-weight=\"700\" fill=\"var(--fg)\">",
            pad + 28.0,
            pos_x + box_w,
            pad + 28.0,
            pos_x + box_w * 0.5,
            pad + 19.0
        );
        push_escaped_html(out, ent.get_name());
        out.push_str(SVG_TEXT_CLOSE);
        for (align_items_mode, attr) in ent.get_attributes().iter().enumerate() {
            let is_key: bool = attr.contains(" PK") || attr.contains(" FK") || attr.contains(" UK");
            let col: &str = if is_key {
                MERMAID_SVG_VAR_FG
            } else {
                MERMAID_SVG_VAR_MUTED_FG
            };
            let fw: &str = if is_key { "600" } else { "400" };
            let _: fmt::Result = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"{fw}\" fill=\"{col}\">",
                pos_x + 10.0,
                pad + 46.0 + (align_items_mode as f32) * 18.0
            );
            push_escaped_html(out, attr);
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    for rel in er.get_relations().iter() {
        if let (Some(&(x1, y1, h1)), Some(&(x2, y2, h2))) = (
            pos_map.get(rel.get_left().as_str()),
            pos_map.get(rel.get_right().as_str()),
        ) {
            let ltr: bool = x2 >= x1;
            let sx: f32 = if ltr { x1 + box_w } else { x1 };
            let tx: f32 = if ltr { x2 } else { x2 + box_w };
            let sy: f32 = y1 + h1 * 0.5;
            let ty: f32 = y2 + h2 * 0.5;
            let dash: &str = if rel.get_dashed() {
                MERMAID_SVG_DASH_ATTR
            } else {
                ""
            };
            let _: fmt::Result = write!(
                out,
                "<line x1=\"{sx:.1}\" y1=\"{sy:.1}\" x2=\"{tx:.1}\" y2=\"{ty:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"1.5\"{dash}/>"
            );
            let dir_s: f32 = if ltr { 1.0 } else { -1.0 };
            render_er_card_svg(rel.get_left_card(), sx, sy, dir_s, out);
            render_er_card_svg(rel.get_right_card(), tx, ty, -dir_s, out);
            if !rel.get_label().is_empty() {
                let _: fmt::Result = write!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10.5\" fill=\"var(--muted-fg)\">",
                    (sx + tx) * 0.5,
                    (sy + ty) * 0.5 - 7.0
                );
                push_escaped_html(out, rel.get_label());
                out.push_str(SVG_TEXT_CLOSE);
            }
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `pie` chart AST as a proportional inline SVG pie + legend.
///
/// # Arguments
///
/// - `&MermaidPieChart` - Parsed pie chart.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_pie_svg(pie: &MermaidPieChart, out: &mut String) {
    let clamped_values: Vec<f32> = pie
        .get_slices()
        .iter()
        .map(|slice: &MermaidPieSlice| {
            let val: f32 = slice.get_value();
            if val.is_finite() && val > 0.0 {
                val
            } else {
                0.0
            }
        })
        .collect();
    let total: f32 = clamped_values.iter().copied().sum();
    if total <= 0.0 {
        return;
    }
    let positive_count: usize = clamped_values
        .iter()
        .filter(|val: &&f32| **val > 0.0)
        .count();
    let has_title: bool = !pie.get_title().is_empty();
    let title_off: f32 = if has_title { 28.0 } else { 8.0 };
    let red_val: f32 = 76.0;
    let cx: f32 = 112.0;
    let cy: f32 = title_off + red_val + 14.0;
    let legend_x: f32 = cx + red_val + 36.0;
    let slice_count: usize = pie.get_slices().len();
    let legend_h: f32 = (slice_count as f32) * 24.0;
    let legend_min_y: f32 = (title_off + 16.0).max(12.0);
    let legend_y0: f32 = (cy - legend_h * 0.5 + 12.0).max(legend_min_y);
    let legend_bottom: f32 = legend_y0 + (slice_count.saturating_sub(1) as f32) * 24.0 + 18.0;
    let svg_h: f32 = (cy + red_val + 20.0).max(legend_bottom);
    let svg_w: f32 = 460.0;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid pie chart\">"
    );
    if has_title {
        let _: fmt::Result = write!(
            out,
            "<text x=\"{:.1}\" y=\"22\" text-anchor=\"middle\" font-size=\"13.5\" font-weight=\"700\" fill=\"var(--fg)\">",
            svg_w * 0.5
        );
        push_escaped_html(out, pie.get_title());
        out.push_str(SVG_TEXT_CLOSE);
    }
    let mut angle: f32 = -FRAC_PI_2;
    for (idx, slice) in pie.get_slices().iter().enumerate() {
        let color: &str = MERMAID_SVG_PALETTE[idx % MERMAID_SVG_PALETTE.len()];
        let val: f32 = clamped_values[idx];
        let frac: f32 = val / total;
        let sweep: f32 = frac * TAU;
        if val > 0.0 {
            if positive_count == 1 || frac >= 0.9999 {
                let _: fmt::Result = write!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{red_val:.1}\" fill=\"{color}\"/>"
                );
            } else {
                let x1: f32 = cx + red_val * angle.cos();
                let y1: f32 = cy + red_val * angle.sin();
                let end_a: f32 = angle + sweep;
                let x2: f32 = cx + red_val * end_a.cos();
                let y2: f32 = cy + red_val * end_a.sin();
                let large: u8 = if sweep > PI { 1 } else { 0 };
                let _: fmt::Result = write!(
                    out,
                    "<path d=\"M {cx:.1} {cy:.1} L {x1:.1} {y1:.1} A {red_val:.1} {red_val:.1} 0 {large} 1 {x2:.1} {y2:.1} Z\" fill=\"{color}\" stroke=\"var(--card)\" stroke-width=\"1.5\"/>"
                );
                angle = end_a;
            }
        }
        let ly: f32 = legend_y0 + (idx as f32) * 24.0;
        let pct: f32 = frac * 100.0;
        let _: fmt::Result = write!(
            out,
            "<rect x=\"{legend_x:.1}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"3\" fill=\"{color}\"/><text x=\"{:.1}\" y=\"{ly:.1}\" font-size=\"12\" fill=\"var(--fg)\">",
            ly - 10.0,
            legend_x + 18.0
        );
        push_escaped_html(out, slice.get_label());
        let _: fmt::Result = write!(out, " ({pct:.0}%)</text>");
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `gantt` chart AST as a themed inline SVG timeline including milestone diamonds.
///
/// # Arguments
///
/// - `&MermaidGanttChart` - Parsed Gantt timeline.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_gantt_svg(gantt: &MermaidGanttChart, out: &mut String) {
    let count: usize = gantt.get_tasks().len();
    if count == 0 {
        return;
    }
    let has_title: bool = !gantt.get_title().is_empty();
    let top: f32 = if has_title { 38.0 } else { 16.0 };
    let label_w: f32 = 148.0;
    let track_w: f32 = 340.0;
    let row_h: f32 = 30.0;
    let svg_w: f32 = label_w + track_w + 28.0;
    let svg_h: f32 = top + (count as f32) * row_h + 16.0;
    let max_end: f32 = gantt
        .get_tasks()
        .iter()
        .map(|blend_factor: &MermaidGanttTask| {
            blend_factor.get_start_unit() + blend_factor.get_duration_unit()
        })
        .fold(1.0_f32, f32::max);
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid Gantt chart\">"
    );
    if has_title {
        let _: fmt::Result = write!(
            out,
            "<text x=\"{:.1}\" y=\"22\" text-anchor=\"middle\" font-size=\"13.5\" font-weight=\"700\" fill=\"var(--fg)\">",
            svg_w * 0.5
        );
        push_escaped_html(out, gantt.get_title());
        out.push_str(SVG_TEXT_CLOSE);
    }
    for (idx, task) in gantt.get_tasks().iter().enumerate() {
        let pos_y: f32 = top + (idx as f32) * row_h;
        let bx: f32 = label_w + (task.get_start_unit() / max_end) * track_w;
        let border_width: f32 = ((task.get_duration_unit() / max_end) * track_w).max(16.0);
        let fill: &str = match task.get_status() {
            MermaidGanttStatus::Done => MERMAID_SVG_VAR_TIP,
            MermaidGanttStatus::Active => MERMAID_SVG_VAR_LINK,
            MermaidGanttStatus::Critical => MERMAID_SVG_VAR_DANGER,
            MermaidGanttStatus::Milestone => MERMAID_SVG_VAR_WARN,
            MermaidGanttStatus::Normal => MERMAID_SVG_VAR_IMPORTANT,
        };
        let _: fmt::Result = write!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"11.5\" fill=\"var(--fg)\">",
            label_w - 10.0,
            pos_y + 15.0
        );
        push_escaped_html(out, task.get_label());
        out.push_str(SVG_TEXT_CLOSE);
        if task.get_status() == MermaidGanttStatus::Milestone {
            let cy: f32 = pos_y + 11.0;
            let _: fmt::Result = write!(
                out,
                "<polygon points=\"{bx:.1},{:.1} {:.1},{cy:.1} {bx:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fill}\"/>",
                cy - 8.0,
                bx + 8.0,
                cy + 8.0,
                bx - 8.0
            );
        } else {
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{border_width:.1}\" height=\"18\" rx=\"5\" fill=\"{fill}\"/>",
                pos_y + 2.0
            );
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `timeline` diagram AST as a horizontal milestone inline SVG.
///
/// # Arguments
///
/// - `&MermaidTimeline` - Parsed timeline diagram.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_timeline_svg(tl: &MermaidTimeline, out: &mut String) {
    let count: usize = tl.get_events().len();
    if count == 0 {
        return;
    }
    let has_title: bool = !tl.get_title().is_empty();
    let top: f32 = if has_title { 44.0 } else { 24.0 };
    let col_w: f32 = 154.0;
    let pad: f32 = 24.0;
    let max_items: usize = tl
        .get_events()
        .iter()
        .map(|ui_event: &MermaidTimelineEvent| ui_event.get_items().len())
        .max()
        .unwrap_or(1)
        .max(1);
    let svg_w: f32 = (pad * 2.0 + (count as f32) * col_w).max(380.0);
    let axis_y: f32 = top + 30.0;
    let svg_h: f32 = axis_y + 24.0 + (max_items as f32) * 32.0 + 20.0;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid timeline\">"
    );
    if has_title {
        let _: fmt::Result = write!(
            out,
            "<text x=\"{:.1}\" y=\"22\" text-anchor=\"middle\" font-size=\"13.5\" font-weight=\"700\" fill=\"var(--fg)\">",
            svg_w * 0.5
        );
        push_escaped_html(out, tl.get_title());
        out.push_str(SVG_TEXT_CLOSE);
    }
    let _: fmt::Result = write!(
        out,
        "<line x1=\"{pad:.1}\" y1=\"{axis_y:.1}\" x2=\"{:.1}\" y2=\"{axis_y:.1}\" stroke=\"var(--border)\" stroke-width=\"2.5\"/>",
        svg_w - pad
    );
    for (idx, dispatched_event) in tl.get_events().iter().enumerate() {
        let cx: f32 = pad + (idx as f32) * col_w + col_w * 0.5;
        let accent: &str = MERMAID_SVG_PALETTE[idx % MERMAID_SVG_PALETTE.len()];
        let _: fmt::Result = write!(
            out,
            "<circle cx=\"{cx:.1}\" cy=\"{axis_y:.1}\" r=\"6.5\" fill=\"{accent}\"/><text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"12\" font-weight=\"700\" fill=\"var(--fg)\">",
            axis_y - 12.0
        );
        push_escaped_html(out, dispatched_event.get_period());
        out.push_str(SVG_TEXT_CLOSE);
        for (ii, item) in dispatched_event.get_items().iter().enumerate() {
            let iy: f32 = axis_y + 18.0 + (ii as f32) * 32.0;
            let border_width: f32 = col_w - 18.0;
            let bx: f32 = cx - border_width * 0.5;
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{bx:.1}\" y=\"{iy:.1}\" width=\"{border_width:.1}\" height=\"24\" rx=\"5\" fill=\"var(--muted)\" stroke=\"{accent}\" stroke-width=\"1.2\"/><text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"var(--fg)\">",
                iy + 16.0
            );
            push_escaped_html(out, item);
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `mindmap` AST as an indented horizontal tree inline SVG.
///
/// # Arguments
///
/// - `&MermaidMindmap` - Parsed mindmap hierarchy.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_mindmap_svg(mm: &MermaidMindmap, out: &mut String) {
    let count: usize = mm.get_nodes().len();
    if count == 0 {
        return;
    }
    let pad: f32 = 22.0;
    let row_h: f32 = 34.0;
    let indent_w: f32 = 44.0;
    let max_depth: usize = mm
        .get_nodes()
        .iter()
        .map(|node: &MermaidMindmapNode| node.get_depth())
        .max()
        .unwrap_or(0);
    let svg_w: f32 = (pad * 2.0 + (max_depth as f32) * indent_w + 220.0).max(380.0);
    let svg_h: f32 = pad * 2.0 + (count as f32) * row_h;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid mindmap\">"
    );
    let mut last_at_depth: Vec<Option<(f32, f32)>> = vec![None; max_depth + 2];
    for (idx, node) in mm.get_nodes().iter().enumerate() {
        let delta_val: usize = node.get_depth();
        let nx: f32 = pad + (delta_val as f32) * indent_w;
        let ny: f32 = pad + (idx as f32) * row_h;
        let nw: f32 = SafeSync::clamp_f32(
            (node.get_label().chars().count() as f32) * 7.4 + 28.0,
            84.0,
            210.0,
        );
        let nh: f32 = 26.0;
        let accent: &str = MERMAID_SVG_PALETTE[delta_val % MERMAID_SVG_PALETTE.len()];
        if delta_val > 0
            && let Some((px, py)) = last_at_depth[delta_val - 1]
        {
            let _: fmt::Result = write!(
                out,
                "<path d=\"M {px:.1} {py:.1} L {px:.1} {:.1} L {nx:.1} {:.1}\" fill=\"none\" stroke=\"{accent}\" stroke-width=\"1.4\"/>",
                ny + nh * 0.5,
                ny + nh * 0.5
            );
        }
        let rad: f32 = match node.get_shape() {
            MermaidNodeShape::Circle
            | MermaidNodeShape::DoubleCircle
            | MermaidNodeShape::Stadium => nh * 0.5,
            MermaidNodeShape::Rounded => 8.0,
            _ => 4.0,
        };
        let _: fmt::Result = write!(
            out,
            "<rect x=\"{nx:.1}\" y=\"{ny:.1}\" width=\"{nw:.1}\" height=\"{nh:.1}\" rx=\"{rad:.1}\" fill=\"var(--muted)\" stroke=\"{accent}\" stroke-width=\"1.6\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11.5\" font-weight=\"600\" fill=\"var(--fg)\">",
            nx + nw * 0.5,
            ny + 17.0
        );
        push_escaped_html(out, node.get_label());
        out.push_str(SVG_TEXT_CLOSE);
        last_at_depth[delta_val] = Some((nx + 14.0, ny + nh));
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Formats a Y-axis tick label cleanly with fractional precision when the chart span is small.
///
/// # Arguments
///
/// - `f32` - Axis tick value.
/// - `f32` - Total vertical axis span (`y_max - y_min`).
///
/// # Returns
///
/// - `String` - Formatted axis tick label.
fn format_axis_tick(value: f32, span: f32) -> String {
    let clean: f32 = if value.abs() < 1e-6 { 0.0 } else { value };
    if span < 1.5 {
        format!("{clean:.2}")
    } else if span < 5.0 {
        format!("{clean:.1}")
    } else {
        format!("{clean:.0}")
    }
}

/// Renders a Mermaid `xychart-beta` AST as a Cartesian bar/line inline SVG chart.
///
/// # Arguments
///
/// - `&MermaidXyChart` - Parsed XY chart.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_xychart_svg(xy: &MermaidXyChart, out: &mut String) {
    render_mermaid_xychart_svg_with_names(xy, &[], out);
}

/// Renders a Cartesian bar/line inline SVG chart with grouped bar offsets, negative range support, fractional ticks, and optional series legend.
///
/// # Arguments
///
/// - `&MermaidXyChart` - Parsed XY chart dataset.
/// - `&[String]` - Optional per-series display names for the legend.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_xychart_svg_with_names(
    xy: &MermaidXyChart,
    series_names: &[String],
    out: &mut String,
) {
    let x_count: usize = xy.get_x_labels().len().max(
        xy.get_series()
            .iter()
            .map(|source_val: &MermaidXySeries| source_val.get_values().len())
            .max()
            .unwrap_or(0),
    );
    if x_count == 0 {
        return;
    }
    let has_title: bool = !xy.get_title().is_empty();
    let show_legend: bool = xy.get_series().len() > 1;
    let legend_h: f32 = if show_legend { 24.0 } else { 0.0 };
    let top: f32 = if has_title { 38.0 } else { 18.0 };
    let left: f32 = 58.0;
    let right: f32 = 22.0;
    let bottom: f32 = 34.0 + legend_h;
    let plot_w: f32 = SafeSync::clamp_f32((x_count as f32) * 56.0, 320.0, 620.0);
    let plot_h: f32 = 176.0;
    let svg_w: f32 = left + plot_w + right;
    let svg_h: f32 = top + plot_h + bottom;
    let mut y_min: f32 = xy.get_y_min();
    let mut y_max: f32 = xy.get_y_max();
    if (y_max - y_min).abs() < 1e-3 {
        let mut data_min: f32 = 0.0;
        let mut data_max: f32 = 0.0;
        for ser in xy.get_series().iter() {
            for &val in ser.get_values().iter() {
                if val.is_finite() {
                    data_min = data_min.min(val);
                    data_max = data_max.max(val);
                }
            }
        }
        y_min = data_min.min(0.0);
        y_max = data_max.max(0.0);
        if (y_max - y_min).abs() < 1e-6 {
            y_max = y_min + 1.0;
        }
    }
    let span: f32 = (y_max - y_min).max(1e-6);
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid XY chart\">"
    );
    if has_title {
        let _: fmt::Result = write!(
            out,
            "<text x=\"{:.1}\" y=\"22\" text-anchor=\"middle\" font-size=\"13.5\" font-weight=\"700\" fill=\"var(--fg)\">",
            svg_w * 0.5
        );
        push_escaped_html(out, xy.get_title());
        out.push_str(SVG_TEXT_CLOSE);
    }
    for step in 0..=4 {
        let frac: f32 = (step as f32) / 4.0;
        let gy: f32 = top + plot_h * (1.0 - frac);
        let tick_val: f32 = y_min + span * frac;
        let tick_str: String = format_axis_tick(tick_val, span);
        let _: fmt::Result = write!(
            out,
            "<line x1=\"{left:.1}\" y1=\"{gy:.1}\" x2=\"{:.1}\" y2=\"{gy:.1}\" stroke=\"var(--border)\" stroke-width=\"1\" stroke-dasharray=\"3 3\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10\" fill=\"var(--muted-fg)\">{tick_str}</text>",
            left + plot_w,
            left - 8.0,
            gy + 3.5
        );
    }
    let zero_norm: f32 = SafeSync::clamp_f32((0.0 - y_min) / span, 0.0, 1.0);
    let zero_y: f32 = top + plot_h - zero_norm * plot_h;
    if y_min < 0.0 && y_max > 0.0 {
        let _: fmt::Result = write!(
            out,
            "<line x1=\"{left:.1}\" y1=\"{zero_y:.1}\" x2=\"{:.1}\" y2=\"{zero_y:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"1.2\"/>",
            left + plot_w
        );
    }
    let slot_w: f32 = plot_w / (x_count as f32);
    let bar_series_count: usize = xy
        .get_series()
        .iter()
        .filter(|ser: &&MermaidXySeries| ser.get_is_bar())
        .count();
    let mut bar_series_idx: usize = 0;
    for (si, ser) in xy.get_series().iter().enumerate() {
        let accent: &str = MERMAID_SVG_PALETTE[si % MERMAID_SVG_PALETTE.len()];
        if ser.get_is_bar() {
            let (bar_w, bar_offset): (f32, f32) = if bar_series_count > 1 {
                let bar_gap: f32 = 2.0;
                let group_w: f32 =
                    SafeSync::clamp_f32(slot_w * 0.74, 16.0, (slot_w - 6.0).max(16.0));
                let gaps_w: f32 = bar_gap * ((bar_series_count - 1) as f32);
                let single_w: f32 = ((group_w - gaps_w) / (bar_series_count as f32)).max(4.0);
                let total_w: f32 = single_w * (bar_series_count as f32) + gaps_w;
                let start_off: f32 = (slot_w - total_w) * 0.5;
                (
                    single_w,
                    start_off + (bar_series_idx as f32) * (single_w + bar_gap),
                )
            } else {
                let single_w: f32 = SafeSync::clamp_f32(slot_w * 0.54, 12.0, 38.0);
                (single_w, (slot_w - single_w) * 0.5)
            };
            bar_series_idx += 1;
            for (vi, &item_val) in ser.get_values().iter().enumerate() {
                let norm: f32 = SafeSync::clamp_f32((item_val - y_min) / span, 0.0, 1.0);
                let val_y: f32 = top + plot_h - norm * plot_h;
                let (by, bh): (f32, f32) = if item_val >= 0.0 {
                    let height_v: f32 = (zero_y - val_y).max(2.0);
                    (zero_y - height_v, height_v)
                } else {
                    let height_v: f32 = (val_y - zero_y).max(2.0);
                    (zero_y, height_v)
                };
                let bx: f32 = left + (vi as f32) * slot_w + bar_offset;
                let _: fmt::Result = write!(
                    out,
                    "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bar_w:.1}\" height=\"{bh:.1}\" rx=\"4\" fill=\"{accent}\" fill-opacity=\"0.85\"/>"
                );
            }
        } else {
            let mut pts: String = String::new();
            for (vi, &tex_v) in ser.get_values().iter().enumerate() {
                let norm: f32 = SafeSync::clamp_f32((tex_v - y_min) / span, 0.0, 1.0);
                let px: f32 = left + (vi as f32) * slot_w + slot_w * 0.5;
                let py: f32 = top + plot_h - norm * plot_h;
                if !pts.is_empty() {
                    pts.push(' ');
                }
                let _: fmt::Result = write!(pts, "{px:.1},{py:.1}");
            }
            if !pts.is_empty() {
                let _: fmt::Result = write!(
                    out,
                    "<polyline points=\"{pts}\" fill=\"none\" stroke=\"{accent}\" stroke-width=\"2.2\"/>"
                );
                for (vi, &bary_v) in ser.get_values().iter().enumerate() {
                    let norm: f32 = SafeSync::clamp_f32((bary_v - y_min) / span, 0.0, 1.0);
                    let px: f32 = left + (vi as f32) * slot_w + slot_w * 0.5;
                    let py: f32 = top + plot_h - norm * plot_h;
                    let _: fmt::Result = write!(
                        out,
                        "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"3.5\" fill=\"{accent}\"/>"
                    );
                }
            }
        }
    }
    for idx in 0..x_count {
        let cx: f32 = left + (idx as f32) * slot_w + slot_w * 0.5;
        let text_value: &str = xy.get_x_labels().get(idx).map(String::as_str).unwrap_or("");
        let _: fmt::Result = write!(
            out,
            "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10.5\" fill=\"var(--muted-fg)\">",
            top + plot_h + 18.0
        );
        push_escaped_html(out, text_value);
        out.push_str(SVG_TEXT_CLOSE);
    }
    if show_legend {
        let ly: f32 = top + plot_h + 40.0;
        let mut lx: f32 = left;
        for si in 0..xy.get_series().len() {
            let accent: &str = MERMAID_SVG_PALETTE[si % MERMAID_SVG_PALETTE.len()];
            let fallback_name: String = format!("{SVG_SERIES_PREFIX} {}", si + 1);
            let label: &str = series_names
                .get(si)
                .map(String::as_str)
                .filter(|name: &&str| !name.trim().is_empty())
                .unwrap_or(fallback_name.as_str());
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"10\" height=\"10\" rx=\"2\" fill=\"{accent}\"/><text x=\"{:.1}\" y=\"{ly:.1}\" font-size=\"10.5\" fill=\"var(--fg)\">",
                ly - 8.5,
                lx + 14.0
            );
            push_escaped_html(out, label);
            out.push_str(SVG_TEXT_CLOSE);
            lx += 26.0 + (label.chars().count() as f32) * 6.8;
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}

/// Renders a Mermaid `gitGraph` AST as a multi-lane commit & merge inline SVG.
///
/// # Arguments
///
/// - `&MermaidGitGraph` - Parsed Git commit graph.
/// - `&mut String` - Destination HTML/SVG buffer.
fn render_mermaid_gitgraph_svg(git: &MermaidGitGraph, out: &mut String) {
    let c_count: usize = git.get_commits().len();
    let b_count: usize = git.get_branches().len().max(1);
    if c_count == 0 {
        return;
    }
    let label_w: f32 = 104.0;
    let step_x: f32 = 64.0;
    let lane_h: f32 = 44.0;
    let top: f32 = 24.0;
    let mut svg_w: f32 = (label_w + (c_count as f32) * step_x + 40.0).max(380.0);
    for (ci, commit) in git.get_commits().iter().enumerate() {
        if !commit.get_tag().is_empty() {
            let cx: f32 = label_w + 24.0 + (ci as f32) * step_x;
            let tag_w: f32 = ((commit.get_tag().chars().count() as f32) * 6.4 + 14.0).max(46.0);
            svg_w = svg_w.max(cx + tag_w * 0.5 + 12.0);
        }
    }
    let svg_h: f32 = top + (b_count as f32) * lane_h + 26.0;
    let _: fmt::Result = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.1} {svg_h:.1}\" width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" role=\"img\" aria-label=\"Mermaid gitGraph\">"
    );
    for (bi, bname) in git.get_branches().iter().enumerate() {
        let ly: f32 = top + (bi as f32) * lane_h + lane_h * 0.5;
        let accent: &str = MERMAID_SVG_PALETTE[bi % MERMAID_SVG_PALETTE.len()];
        let _: fmt::Result = write!(
            out,
            "<line x1=\"{label_w:.1}\" y1=\"{ly:.1}\" x2=\"{:.1}\" y2=\"{ly:.1}\" stroke=\"{accent}\" stroke-opacity=\"0.35\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"11.5\" font-weight=\"700\" fill=\"{accent}\">",
            svg_w - 20.0,
            label_w - 12.0,
            ly + 4.0
        );
        push_escaped_html(out, bname);
        out.push_str(SVG_TEXT_CLOSE);
    }
    let mut coords: Vec<(f32, f32)> = Vec::with_capacity(c_count);
    for (ci, commit) in git.get_commits().iter().enumerate() {
        let cx: f32 = label_w + 24.0 + (ci as f32) * step_x;
        let cy: f32 = top + (commit.get_lane() as f32) * lane_h + lane_h * 0.5;
        coords.push((cx, cy));
        let accent: &str = MERMAID_SVG_PALETTE[commit.get_lane() % MERMAID_SVG_PALETTE.len()];
        if let Some(p_idx) = commit.get_parent_idx()
            && let Some(&(px, py)) = coords.get(p_idx)
        {
            let _: fmt::Result = write!(
                out,
                "<line x1=\"{px:.1}\" y1=\"{py:.1}\" x2=\"{cx:.1}\" y2=\"{cy:.1}\" stroke=\"var(--muted-fg)\" stroke-width=\"2\"/>"
            );
        }
        if let Some(m_lane) = commit.get_merge_from_lane() {
            let my: f32 = top + (m_lane as f32) * lane_h + lane_h * 0.5;
            let mx: f32 = (cx - step_x).max(label_w + 16.0);
            let m_acc: &str = MERMAID_SVG_PALETTE[m_lane % MERMAID_SVG_PALETTE.len()];
            let _: fmt::Result = write!(
                out,
                "<line x1=\"{mx:.1}\" y1=\"{my:.1}\" x2=\"{cx:.1}\" y2=\"{cy:.1}\" stroke=\"{m_acc}\" stroke-width=\"1.8\" stroke-dasharray=\"4 3\"/>"
            );
        }
        let _: fmt::Result = write!(
            out,
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"7\" fill=\"{accent}\" stroke=\"var(--card)\" stroke-width=\"2\"/><text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10\" fill=\"var(--muted-fg)\">",
            cy + 20.0
        );
        push_escaped_html(out, commit.get_id());
        out.push_str(SVG_TEXT_CLOSE);
        if !commit.get_tag().is_empty() {
            let tag_w: f32 = ((commit.get_tag().chars().count() as f32) * 6.4 + 14.0).max(46.0);
            let tag_x: f32 = cx - tag_w * 0.5;
            let _: fmt::Result = write!(
                out,
                "<rect x=\"{tag_x:.1}\" y=\"{:.1}\" width=\"{tag_w:.1}\" height=\"15\" rx=\"4\" fill=\"var(--warn)\"/><text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"9.5\" font-weight=\"700\" fill=\"#ffffff\">",
                cy - 24.0,
                cy - 13.0
            );
            push_escaped_html(out, commit.get_tag());
            out.push_str(SVG_TEXT_CLOSE);
        }
    }
    out.push_str(MERMAID_SVG_CLOSE);
}
