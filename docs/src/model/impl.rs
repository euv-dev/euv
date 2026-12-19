use super::*;

/// Search, metadata, and lookup utilities for `DocSite`.
impl DocSite {
    /// Applies site-level and locale-level presentation metadata onto this site.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation site reference.
    /// - `&DocSiteConfig` - Shared site frontmatter configuration.
    /// - `Option<&DocLocaleConfig>` - Optional active locale configuration.
    pub(crate) fn apply_locale_metadata(
        &mut self,
        config_spec: &DocSiteConfig,
        locale: Option<&DocLocaleConfig>,
    ) {
        self.set_release_marker(EUV_DOCS_RELEASE_MARKER.to_string());
        if let Some(logo) = config_spec.get_site().try_get_logo().as_deref()
            && !logo.trim().is_empty()
        {
            self.set_logo(logo.trim().to_string());
        }
        if let Some(site_url) = config_spec.get_site().try_get_url().as_deref()
            && !site_url.trim().is_empty()
        {
            self.set_url(site_url.trim().to_string());
        }
        if let Some(link) = config_spec.get_site().try_get_footer_link().as_deref()
            && !link.trim().is_empty()
        {
            self.set_footer_link(link.trim().to_string());
        }
        self.set_footer_items(config_spec.get_site().get_footer_items().clone());
        self.set_locales(unique_locales(config_spec.get_locales()));
        if let Some(loc) = locale {
            self.set_lang(if loc.get_lang().trim().is_empty() {
                DOCS_DEFAULT_LANG.to_string()
            } else {
                loc.get_lang().trim().to_string()
            });
            self.set_locale_prefix(loc.get_prefix().clone());
            if let Some(factor_val) = loc.try_get_footer().as_deref() {
                self.set_footer(factor_val.to_string());
            } else if let Some(callback_ref) = config_spec.get_site().try_get_footer().as_deref() {
                self.set_footer(callback_ref.to_string());
            }
            self.set_toc_label(
                loc.try_get_toc_label()
                    .clone()
                    .unwrap_or_else(|| DOCS_DEFAULT_TOC_LABEL.to_string()),
            );
            self.set_prev_label(
                loc.try_get_prev_label()
                    .clone()
                    .unwrap_or_else(|| DOCS_DEFAULT_PREV_LABEL.to_string()),
            );
            self.set_next_label(
                loc.try_get_next_label()
                    .clone()
                    .unwrap_or_else(|| DOCS_DEFAULT_NEXT_LABEL.to_string()),
            );
            self.set_navbar(loc.get_navbar().clone());
        } else {
            self.set_lang(DOCS_DEFAULT_LANG.to_string());
            self.set_locale_prefix("/".to_string());
            if let Some(formatter_ref) = config_spec.get_site().try_get_footer().as_deref() {
                self.set_footer(formatter_ref.to_string());
            }
            self.set_toc_label(DOCS_DEFAULT_TOC_LABEL.to_string());
            self.set_prev_label(DOCS_DEFAULT_PREV_LABEL.to_string());
            self.set_next_label(DOCS_DEFAULT_NEXT_LABEL.to_string());
        }
    }

    /// Returns the resolved BCP 47 language tag, defaulting to `"en-US"`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active HTML language tag.
    #[must_use]
    pub fn resolved_lang(&self) -> &str {
        let lang: &str = self.get_lang().trim();
        if lang.is_empty() {
            DOCS_DEFAULT_LANG
        } else {
            lang
        }
    }

    /// Returns the resolved localized TOC title label.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Localized TOC title label.
    #[must_use]
    pub fn resolved_toc_label(&self) -> &str {
        let text_value: &str = self.get_toc_label().trim();
        if text_value.is_empty() {
            DOCS_DEFAULT_TOC_LABEL
        } else {
            text_value
        }
    }

    /// Returns the resolved localized previous-page pager label.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Localized previous-page label.
    #[must_use]
    pub fn resolved_prev_label(&self) -> &str {
        let text_value: &str = self.get_prev_label().trim();
        if text_value.is_empty() {
            DOCS_DEFAULT_PREV_LABEL
        } else {
            text_value
        }
    }

    /// Returns the resolved localized next-page pager label.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Localized next-page label.
    #[must_use]
    pub fn resolved_next_label(&self) -> &str {
        let text_value: &str = self.get_next_label().trim();
        if text_value.is_empty() {
            DOCS_DEFAULT_NEXT_LABEL
        } else {
            text_value
        }
    }

    /// Searches pages matching `query` (case-insensitive) across title, route, summary, and content blocks, ordered by relevance rank with display order preserved on ties.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Search query text.
    ///
    /// # Returns
    ///
    /// - `Vec<&DocPage>` - Matching pages ordered by match specificity (title exact, title prefix, title substring, route, summary, body).
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&DocPage> {
        let needle: String = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return self.get_pages().iter().collect();
        }
        let mut ranked: Vec<(u8, &DocPage)> = self
            .get_pages()
            .iter()
            .filter_map(|page: &DocPage| page.search_rank(&needle).map(|rank: u8| (rank, page)))
            .collect();
        ranked.sort_by_key(|&(rank, _): &(u8, &DocPage)| rank);
        ranked
            .into_iter()
            .map(|(_, page): (u8, &DocPage)| page)
            .collect()
    }

    /// Searches pages matching `query` (case-insensitive) and returns ranked pages paired with their relevance tier and contextual match snippet.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Search query text.
    /// - `usize` - Maximum character length for each extracted snippet window.
    ///
    /// # Returns
    ///
    /// - `Vec<(&DocPage, u8, Option<String>)>` - Ranked `(page, rank, snippet)` tuples with display order preserved on ties.
    #[must_use]
    pub fn search_hits(
        &self,
        query: &str,
        max_snippet_chars: usize,
    ) -> Vec<(&DocPage, u8, Option<String>)> {
        let needle: String = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return self
                .get_pages()
                .iter()
                .map(|page: &DocPage| {
                    let fallback: Option<String> = if page.get_summary().trim().is_empty() {
                        None
                    } else {
                        Some(page.get_summary().trim().to_string())
                    };
                    (page, 0u8, fallback)
                })
                .collect();
        }
        let mut ranked: Vec<(&DocPage, u8, Option<String>)> = self
            .get_pages()
            .iter()
            .filter_map(|page: &DocPage| {
                let rank: u8 = page.search_rank(&needle)?;
                let snippet: Option<String> = page.search_snippet(&needle, max_snippet_chars);
                Some((page, rank, snippet))
            })
            .collect();
        ranked.sort_by_key(|&(_, rank, _): &(&DocPage, u8, Option<String>)| rank);
        ranked
    }

    /// Looks up a page by its canonical route path (normalizing trailing slashes and `.html`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Route path to locate.
    ///
    /// # Returns
    ///
    /// - `Option<&DocPage>` - Matching page if present.
    #[must_use]
    pub fn find_by_route(&self, route: &str) -> Option<&DocPage> {
        if let Some(exact) = self
            .get_pages()
            .iter()
            .find(|page: &&DocPage| page.get_route() == route)
        {
            return Some(exact);
        }
        let cleaned: &str = route
            .split('#')
            .next()
            .unwrap_or(route)
            .split('?')
            .next()
            .unwrap_or(route)
            .trim_end_matches('/')
            .trim_end_matches(DOCS_EXT_HTML);
        let normalized: String = if cleaned.is_empty() {
            "/".to_string()
        } else if cleaned.starts_with('/') {
            cleaned.to_string()
        } else {
            format!("/{cleaned}")
        };
        self.get_pages()
            .iter()
            .find(|page: &&DocPage| page.get_route() == &normalized)
    }

    /// Decodes percent-encoded UTF-8 escape sequences (`%XX`) in a Markdown link path or anchor fragment.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw URL path or anchor slice.
    ///
    /// # Returns
    ///
    /// - `String` - Decoded UTF-8 string preserving invalid escape sequences verbatim.
    #[must_use]
    pub fn decode_percent_utf8(raw: &str) -> String {
        if !raw.contains('%') {
            return raw.to_string();
        }
        let bytes: &[u8] = raw.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
        let mut idx: usize = 0;
        while idx < bytes.len() {
            if bytes[idx] == b'%'
                && idx + 2 < bytes.len()
                && let (Some(hi), Some(lo)) = (
                    Self::hex_nibble(bytes[idx + 1]),
                    Self::hex_nibble(bytes[idx + 2]),
                )
            {
                out.push((hi << 4) | lo);
                idx += 3;
                continue;
            }
            out.push(bytes[idx]);
            idx += 1;
        }
        String::from_utf8(out).unwrap_or_else(|_| raw.to_string())
    }

    /// Parses one ASCII hexadecimal nibble into `0..=15`.
    ///
    /// # Arguments
    ///
    /// - `u8` - ASCII byte candidate.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Numeric nibble value when valid hexadecimal.
    const fn hex_nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    /// Resolves a relative or root-absolute path against `base_segs`, normalizing `.` and `..`.
    ///
    /// # Arguments
    ///
    /// - `&[&str]` - Base directory segments of the source page.
    /// - `&str` - Relative or root-absolute link path (forward-slash normalized).
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Normalized path segments without leading/trailing slashes.
    fn join_path_segments(base_segs: &[&str], rel_path: &str) -> Vec<String> {
        let mut stack: Vec<String> = base_segs
            .iter()
            .filter(|seg: &&&str| !seg.is_empty())
            .map(|seg: &&str| (*seg).to_string())
            .collect();
        for seg in rel_path.split('/') {
            if seg.is_empty() || seg == "." {
                continue;
            }
            if seg == ".." {
                let _: Option<String> = stack.pop();
            } else {
                stack.push(seg.to_string());
            }
        }
        stack
    }

    /// Strips a case-insensitive `.md` or `.html` filename extension from `segment`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Final path segment.
    ///
    /// # Returns
    ///
    /// - `&str` - Segment stem without Markdown or HTML extension.
    fn strip_doc_ext(segment: &str) -> &str {
        if segment.len() > DOCS_EXT_MD.len()
            && segment[segment.len() - DOCS_EXT_MD.len()..].eq_ignore_ascii_case(DOCS_EXT_MD)
        {
            &segment[..segment.len() - DOCS_EXT_MD.len()]
        } else if segment.len() > DOCS_EXT_HTML.len()
            && segment[segment.len() - DOCS_EXT_HTML.len()..].eq_ignore_ascii_case(DOCS_EXT_HTML)
        {
            &segment[..segment.len() - DOCS_EXT_HTML.len()]
        } else {
            segment
        }
    }

    /// Converts normalized filesystem path segments into a canonical slugified documentation route.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Normalized path segments.
    ///
    /// # Returns
    ///
    /// - `String` - Canonical route beginning with `/`.
    fn canonical_route_from_segments(segments: &[String]) -> String {
        if segments.is_empty() {
            return "/".to_string();
        }
        let last_idx: usize = segments.len() - 1;
        let mut route_segs: Vec<String> = Vec::with_capacity(segments.len());
        for (idx, seg) in segments.iter().enumerate() {
            let clean_seg: &str = if idx == last_idx {
                Self::strip_doc_ext(seg.as_str())
            } else {
                seg.as_str()
            };
            if idx == last_idx
                && (clean_seg.eq_ignore_ascii_case("readme")
                    || clean_seg.eq_ignore_ascii_case("index"))
            {
                continue;
            }
            let slugged: String = slugify(clean_seg);
            if slugged.is_empty() {
                route_segs.push(clean_seg.to_ascii_lowercase());
            } else {
                route_segs.push(slugged);
            }
        }
        if route_segs.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", route_segs.join("/"))
        }
    }

    /// Looks up a page by its relative Markdown `source_rel_path` (exact, `.md`, `/README.md`, or `/index.md`, ASCII case-insensitive).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Normalized forward-slash relative path without leading slash.
    ///
    /// # Returns
    ///
    /// - `Option<&DocPage>` - Matching page when found.
    fn find_by_source_rel_path(&self, rel_path: &str) -> Option<&DocPage> {
        let trimmed: &str = rel_path.trim_matches('/');
        if trimmed.is_empty() {
            return self
                .get_pages()
                .iter()
                .find(|page: &&DocPage| {
                    let src: &str = page.get_source_rel_path().as_str();
                    src.eq_ignore_ascii_case("README.md") || src.eq_ignore_ascii_case("index.md")
                })
                .or_else(|| self.find_by_route("/"));
        }
        let cand_md: String = format!("{trimmed}.md");
        let cand_readme: String = format!("{trimmed}/README.md");
        let cand_index: String = format!("{trimmed}/index.md");
        self.get_pages().iter().find(|page: &&DocPage| {
            let src: &str = page.get_source_rel_path().as_str();
            !src.is_empty()
                && (src.eq_ignore_ascii_case(trimmed)
                    || src.eq_ignore_ascii_case(cand_md.as_str())
                    || src.eq_ignore_ascii_case(cand_readme.as_str())
                    || src.eq_ignore_ascii_case(cand_index.as_str()))
        })
    }

    /// Resolves an internal documentation link (`./core/README.md`, `../cli/update.md`, `./core/panic_forensics.md`, `../core/`, `/euv/ui/api`, etc.) relative to `current_route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Active page canonical route providing base directory context.
    /// - `&str` - Clicked Markdown link destination (may include `#fragment` or `?query`).
    ///
    /// # Returns
    ///
    /// - `Option<&DocPage>` - Target documentation page if `href` resolves within this site.
    #[must_use]
    pub fn resolve_doc_link(&self, current_route: &str, href: &str) -> Option<&DocPage> {
        let raw_no_frag: &str = href.trim().split('#').next().unwrap_or("").trim();
        let raw_path: &str = raw_no_frag.split('?').next().unwrap_or("").trim();
        if raw_path.is_empty() {
            return self.find_by_route(current_route);
        }
        let decoded: String = Self::decode_percent_utf8(raw_path).replace('\\', "/");
        if decoded.starts_with('/') {
            if let Some(exact) = self.find_by_route(decoded.as_str()) {
                return Some(exact);
            }
            let segs: Vec<String> = Self::join_path_segments(&[], decoded.as_str());
            let joined_rel: String = segs.join("/");
            if let Some(page) = self.find_by_source_rel_path(joined_rel.as_str()) {
                return Some(page);
            }
            let canonical: String = Self::canonical_route_from_segments(segs.as_slice());
            return self.find_by_route(canonical.as_str());
        }
        let base_dir: String = self
            .find_by_route(current_route)
            .map(DocPage::directory_path)
            .unwrap_or_else(|| current_route.trim_matches('/').to_string());
        let base_segs: Vec<&str> = base_dir
            .split('/')
            .filter(|seg: &&str| !seg.is_empty())
            .collect();
        let joined_segs: Vec<String> =
            Self::join_path_segments(base_segs.as_slice(), decoded.as_str());
        let joined_rel: String = joined_segs.join("/");
        if let Some(page) = self.find_by_source_rel_path(joined_rel.as_str()) {
            return Some(page);
        }
        let canonical_rel: String = Self::canonical_route_from_segments(joined_segs.as_slice());
        if let Some(page) = self.find_by_route(canonical_rel.as_str()) {
            return Some(page);
        }
        if let Some(exact) = self.find_by_route(decoded.as_str()) {
            return Some(exact);
        }
        let root_segs: Vec<String> = Self::join_path_segments(&[], decoded.as_str());
        let root_rel: String = root_segs.join("/");
        if let Some(page) = self.find_by_source_rel_path(root_rel.as_str()) {
            return Some(page);
        }
        let root_canonical: String = Self::canonical_route_from_segments(root_segs.as_slice());
        self.find_by_route(root_canonical.as_str())
    }

    /// Builds compact full-text search index entries for every page in this site.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `Vec<SearchIndexEntry>` - Ordered search records ready for JSON serialization.
    #[must_use]
    pub fn search_entries(&self) -> Vec<SearchIndexEntry> {
        self.get_pages()
            .iter()
            .map(|page: &DocPage| {
                let headings: Vec<String> = page
                    .get_toc()
                    .iter()
                    .map(|item: &DocTocItem| item.get_title().clone())
                    .collect();
                let mut excerpt: String = String::new();
                for block in page.get_blocks().iter() {
                    if excerpt.len() >= 360 {
                        break;
                    }
                    match block {
                        DocBlock::Paragraph(text)
                        | DocBlock::ListItem(text)
                        | DocBlock::BlockQuote(text) => {
                            if !excerpt.is_empty() {
                                excerpt.push(' ');
                            }
                            excerpt.push_str(text);
                        }
                        DocBlock::Table { headers, rows } => {
                            for height_val in headers.iter() {
                                if !excerpt.is_empty() {
                                    excerpt.push(' ');
                                }
                                excerpt.push_str(height_val);
                            }
                            for red_val in rows.iter().take(3) {
                                for cell in red_val.iter() {
                                    if !excerpt.is_empty() {
                                        excerpt.push(' ');
                                    }
                                    excerpt.push_str(cell);
                                }
                            }
                        }
                        DocBlock::Image { alt, .. } => {
                            if !alt.is_empty() {
                                if !excerpt.is_empty() {
                                    excerpt.push(' ');
                                }
                                excerpt.push_str(alt);
                            }
                        }
                        DocBlock::Heading { .. }
                        | DocBlock::Code { .. }
                        | DocBlock::HorizontalRule => {}
                    }
                }
                if excerpt.is_empty() && !page.get_markdown_body().trim().is_empty() {
                    excerpt.push_str(page.get_markdown_body().trim());
                }
                let trimmed: String = excerpt.chars().take(360).collect();
                SearchIndexEntry::new(
                    page.get_route().clone(),
                    page.get_title().clone(),
                    page.get_section().clone(),
                    page.get_summary().clone(),
                    headings,
                    trimmed,
                )
            })
            .collect()
    }
}

/// Query matching, reading-time estimation, and frontmatter metadata helpers for `DocPage`.
impl DocPage {
    /// Stores the raw Markdown body slice for full-fidelity HTML and native rendering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `String` - Raw Markdown body text without frontmatter.
    pub(crate) fn set_markdown_body(&mut self, body: String) {
        self.markdown_body = body;
    }

    /// Returns a mutable reference to the raw Markdown body string for bundle packing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    ///
    /// # Returns
    ///
    /// - `&mut String` - Mutable Markdown body reference.
    pub(crate) fn get_mut_markdown_body(&mut self) -> &mut String {
        &mut self.markdown_body
    }

    /// Replaces the structured fallback content blocks for this page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `Vec<DocBlock>` - Structured content blocks.
    pub(crate) fn set_blocks(&mut self, blocks: Vec<DocBlock>) {
        self.blocks = blocks;
    }

    /// Returns a mutable reference to the structured content blocks vector for bundle packing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<DocBlock>` - Mutable blocks vector reference.
    pub(crate) fn get_mut_blocks(&mut self) -> &mut Vec<DocBlock> {
        &mut self.blocks
    }

    /// Stores optional last-updated frontmatter stamp.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `Option<String>` - Optional date or version string.
    pub(crate) fn set_updated(&mut self, updated: Option<String>) {
        self.updated = updated;
    }

    /// Stores landing-page frontmatter metadata (`home`, `heroText`, `actions`, `stats`, `features`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `bool` - Whether this page uses the home landing layout.
    /// - `Option<String>` - Optional hero display heading.
    /// - `Vec<DocHomeAction>` - Landing-page call-to-action buttons.
    /// - `Vec<DocHomeStat>` - Landing-page metric tiles.
    /// - `Vec<DocHomeFeature>` - Landing-page feature cards.
    pub(crate) fn set_home_meta(
        &mut self,
        is_home: bool,
        hero_text: Option<String>,
        actions: Vec<DocHomeAction>,
        stats: Vec<DocHomeStat>,
        features: Vec<DocHomeFeature>,
    ) {
        self.is_home = is_home;
        self.hero_text = hero_text;
        self.actions = actions;
        self.stats = stats;
        self.features = features;
    }

    /// Marks whether this page should be omitted from sidebar navigation trees.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `bool` - `true` when `sidebar: false` is set in frontmatter.
    pub(crate) fn set_hide_sidebar(&mut self, hide: bool) {
        self.hide_sidebar = hide;
    }

    /// Stores filesystem source path and directory-index metadata on this page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `String` - Normalized forward-slash relative path inside the locale root.
    /// - `bool` - `true` when originated from `README.md` or `index.md`.
    pub(crate) fn set_source_meta(&mut self, rel_path: String, is_dir_index: bool) {
        self.source_rel_path = rel_path;
        self.is_dir_index = is_dir_index;
    }

    /// Stores directory frontmatter properties (`index`, `expanded`, `dir.*`) on this page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `bool` - Whether `index: false` was specified.
    /// - `Option<bool>` - Optional `expanded:` preference.
    /// - `Option<i32>` - Optional `dir.order` sort priority.
    /// - `Option<String>` - Optional `dir.text` display label.
    /// - `Option<bool>` - Optional `dir.collapsible` preference.
    pub(crate) fn set_dir_meta(
        &mut self,
        index_disabled: bool,
        dir_expanded: Option<bool>,
        dir_order: Option<i32>,
        dir_text: Option<String>,
        dir_collapsible: Option<bool>,
    ) {
        self.index_disabled = index_disabled;
        self.dir_expanded = dir_expanded;
        self.dir_order = dir_order;
        self.dir_text = dir_text;
        self.dir_collapsible = dir_collapsible;
    }

    /// Stores page-level password, publication date, and category metadata.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `Option<String>` - Optional page or directory password.
    /// - `Option<String>` - Optional `date:` value.
    /// - `Vec<String>` - Optional `category:` list.
    pub(crate) fn set_page_meta(
        &mut self,
        password: Option<String>,
        date: Option<String>,
        categories: Vec<String>,
    ) {
        self.password = password;
        self.date = date;
        self.categories = categories;
    }

    /// Assigns a directory-inherited password onto this page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable documentation page reference.
    /// - `String` - Inherited password string.
    pub(crate) fn set_inherited_password(&mut self, pw: String) {
        self.password = Some(pw);
    }

    /// Returns `true` when this page contains readable body content (Markdown body, blocks, or home hero/catalog).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether rendering this page produces visible document content.
    #[must_use]
    pub fn has_readable_content(&self) -> bool {
        self.get_is_home()
            || !self.get_markdown_body().trim().is_empty()
            || !self.get_blocks().is_empty()
    }

    /// Returns the normalized directory path owning this page (`""` for root-level files, `"euv/core"` for `euv/core/README.md` or `euv/core/app.md`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    ///
    /// # Returns
    ///
    /// - `String` - Forward-slash relative directory path without leading or trailing slashes.
    #[must_use]
    pub fn directory_path(&self) -> String {
        let rel: &str = self.get_source_rel_path().trim();
        if !rel.is_empty() {
            return match rel.rsplit_once('/') {
                Some((dir, _)) => dir.to_string(),
                None => String::new(),
            };
        }
        let trimmed: &str = self.get_route().trim_matches('/');
        if trimmed.is_empty() {
            return String::new();
        }
        if self.get_is_dir_index() {
            return trimmed.to_string();
        }
        match trimmed.rsplit_once('/') {
            Some((dir, _)) => dir.to_string(),
            None => String::new(),
        }
    }

    /// Returns the raw Markdown body slice without frontmatter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Raw Markdown body text.
    #[must_use]
    pub fn markdown_source(&self) -> &str {
        self.get_markdown_body().as_str()
    }

    /// Estimates the word count of this document across prose and Markdown source.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Estimated readable word count.
    #[must_use]
    pub fn word_count(&self) -> usize {
        let body: &str = self.get_markdown_body().as_str();
        if !body.trim().is_empty() {
            let ws_words: usize = body.split_whitespace().count();
            let cjk_chars: usize = body
                .chars()
                .filter(|char_value: &char| {
                    let cp: u32 = *char_value as u32;
                    (0x4E00..=0x9FFF).contains(&cp)
                        || (0x3040..=0x30FF).contains(&cp)
                        || (0xAC00..=0xD7AF).contains(&cp)
                })
                .count();
            return ws_words.saturating_add(cjk_chars / 2).max(1);
        }
        let mut words: usize = 0;
        for block in self.get_blocks().iter() {
            match block {
                DocBlock::Heading { text, .. }
                | DocBlock::Paragraph(text)
                | DocBlock::ListItem(text)
                | DocBlock::BlockQuote(text) => {
                    words += text.split_whitespace().count();
                }
                DocBlock::Code { code, .. } => {
                    words += code.split_whitespace().count() / 2;
                }
                DocBlock::Table { headers, rows } => {
                    for height_val in headers.iter() {
                        words += height_val.split_whitespace().count();
                    }
                    for red_val in rows.iter() {
                        for cell in red_val.iter() {
                            words += cell.split_whitespace().count();
                        }
                    }
                }
                DocBlock::Image { alt, .. } => {
                    words += alt.split_whitespace().count();
                }
                DocBlock::HorizontalRule => {}
            }
        }
        words.max(1)
    }

    /// Estimates the reading time in whole minutes (`>= 1`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Estimated reading time in minutes.
    #[must_use]
    pub fn reading_minutes(&self) -> usize {
        let words: usize = self.word_count();
        words.div_ceil(DOCS_WORDS_PER_MINUTE).max(1)
    }

    /// Computes a relevance rank for `needle` (already lowercased), where lower values represent stronger matches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    /// - `&str` - Lowercased search query.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - `0` title exact, `1` title prefix, `2` title contains, `3` route contains, `4` summary contains, `5` body/block match, or `None` when unmatched.
    #[must_use]
    pub fn search_rank(&self, needle: &str) -> Option<u8> {
        let title_lower: String = self.get_title().to_ascii_lowercase();
        if title_lower == needle {
            return Some(0);
        }
        if title_lower.starts_with(needle) {
            return Some(1);
        }
        if title_lower.contains(needle) {
            return Some(2);
        }
        if self.get_route().to_ascii_lowercase().contains(needle) {
            return Some(3);
        }
        if self.get_summary().to_ascii_lowercase().contains(needle) {
            return Some(4);
        }
        if self.matches_body_query(needle) {
            return Some(5);
        }
        None
    }

    /// Returns whether this page's markdown body or parsed content blocks contain `needle` (already lowercased).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    /// - `&str` - Lowercased search query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether any body or block text matches.
    #[must_use]
    fn matches_body_query(&self, needle: &str) -> bool {
        if !self.get_markdown_body().is_empty()
            && self
                .get_markdown_body()
                .to_ascii_lowercase()
                .contains(needle)
        {
            return true;
        }
        self.get_blocks()
            .iter()
            .any(|block: &DocBlock| match block {
                DocBlock::Heading { text, .. } => text.to_ascii_lowercase().contains(needle),
                DocBlock::Paragraph(text)
                | DocBlock::ListItem(text)
                | DocBlock::BlockQuote(text) => text.to_ascii_lowercase().contains(needle),
                DocBlock::Code { code, .. } => code.to_ascii_lowercase().contains(needle),
                DocBlock::Image { alt, .. } => alt.to_ascii_lowercase().contains(needle),
                DocBlock::Table { headers, rows } => {
                    let in_headers: bool = headers.iter().any(|height_val: &String| {
                        height_val.to_ascii_lowercase().contains(needle)
                    });
                    let in_rows: bool = rows.iter().any(|row: &Vec<String>| {
                        row.iter()
                            .any(|cell: &String| cell.to_ascii_lowercase().contains(needle))
                    });
                    in_headers || in_rows
                }
                DocBlock::HorizontalRule => false,
            })
    }

    /// Returns `true` if `needle` (already lowercased) matches the title, route, summary, or any block.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    /// - `&str` - Lowercased search query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the page matches.
    #[must_use]
    pub fn matches_query(&self, needle: &str) -> bool {
        self.search_rank(needle).is_some()
    }

    /// Extracts a single-line, Unicode-safe contextual excerpt centered around the first match of `query` in summary or content blocks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation page reference.
    /// - `&str` - Search query text (matched case-insensitively).
    /// - `usize` - Maximum character length for the returned snippet window (clamped to at least 16).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Trimmed contextual match excerpt with leading/trailing ellipses when windowed, or `None` if no snippet source matches.
    #[must_use]
    pub fn search_snippet(&self, query: &str, max_chars: usize) -> Option<String> {
        let needle: String = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return None;
        }
        let limit: usize = max_chars.max(16);
        if let Some(hit) = Self::window_snippet(self.get_summary(), &needle, limit) {
            return Some(hit);
        }
        for block in self.get_blocks().iter() {
            match block {
                DocBlock::Heading { text, .. }
                | DocBlock::Paragraph(text)
                | DocBlock::ListItem(text)
                | DocBlock::BlockQuote(text) => {
                    if let Some(hit) = Self::window_snippet(text, &needle, limit) {
                        return Some(hit);
                    }
                }
                DocBlock::Code { code, .. } => {
                    if let Some(hit) = Self::window_snippet(code, &needle, limit) {
                        return Some(hit);
                    }
                }
                DocBlock::Image { alt, .. } => {
                    if let Some(hit) = Self::window_snippet(alt, &needle, limit) {
                        return Some(hit);
                    }
                }
                DocBlock::Table { headers, rows } => {
                    for header in headers.iter() {
                        if let Some(hit) = Self::window_snippet(header, &needle, limit) {
                            return Some(hit);
                        }
                    }
                    for row in rows.iter() {
                        for cell in row.iter() {
                            if let Some(hit) = Self::window_snippet(cell, &needle, limit) {
                                return Some(hit);
                            }
                        }
                    }
                }
                DocBlock::HorizontalRule => {}
            }
        }
        Self::window_snippet(self.get_markdown_body(), &needle, limit)
    }

    /// Normalizes whitespace in `source` and extracts a char-boundary-safe excerpt around the first case-insensitive match of `needle`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source text candidate.
    /// - `&str` - Pre-lowercased non-empty search needle.
    /// - `usize` - Maximum character count for the excerpt window.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Centered single-line excerpt when `needle` occurs in `source`.
    #[must_use]
    fn window_snippet(source: &str, needle: &str, max_chars: usize) -> Option<String> {
        let collapsed: String = source.split_whitespace().collect::<Vec<&str>>().join(" ");
        if collapsed.is_empty() {
            return None;
        }
        let lower: String = collapsed.to_ascii_lowercase();
        let match_byte: usize = lower.find(needle)?;
        let chars: Vec<char> = collapsed.chars().collect();
        let match_char: usize = lower[..match_byte].chars().count();
        let needle_chars: usize = needle.chars().count();
        if chars.len() <= max_chars {
            return Some(collapsed);
        }
        let half_pad: usize = max_chars.saturating_sub(needle_chars) / 2;
        let start_char: usize = match_char
            .saturating_sub(half_pad)
            .min(chars.len().saturating_sub(max_chars));
        let end_char: usize = (start_char + max_chars).min(chars.len());
        let core: String = chars[start_char..end_char].iter().collect();
        let trimmed: &str = core.trim();
        let mut out: String = String::with_capacity(trimmed.len() + 6);
        if start_char > 0 {
            out.push('…');
        }
        out.push_str(trimmed);
        if end_char < chars.len() {
            out.push('…');
        }
        Some(out)
    }
}

/// Tree traversal and lookup utilities for `DocCatalogNode`.
impl DocCatalogNode {
    /// Returns `true` when this node or any descendant owns `target_route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Catalog node reference.
    /// - `&str` - Canonical route path to test.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `target_route` matches this node or lies inside its subtree.
    #[must_use]
    pub fn contains_route(&self, target_route: &str) -> bool {
        if self.try_get_route().as_deref() == Some(target_route) {
            return true;
        }
        self.get_children()
            .iter()
            .any(|child: &DocCatalogNode| child.contains_route(target_route))
    }

    /// Resolves the canonical click navigation target for this catalog node (`route` when readable, else `first_child_route`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Catalog node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Destination route to navigate to when activated.
    #[must_use]
    pub fn click_target_route(&self) -> Option<&str> {
        if self.get_has_own_content()
            && let Some(red_val) = self.try_get_route().as_deref()
        {
            return Some(red_val);
        }
        if !self.get_is_dir() {
            return self.try_get_route().as_deref();
        }
        if !self.get_index_disabled() {
            return self.try_get_first_child_route().as_deref();
        }
        None
    }

    /// Recursively sorts child nodes by numeric `order`, directory/file priority, title, and key, and populates `first_child_route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable catalog node reference.
    pub(crate) fn finalize_recursive(&mut self) {
        for child in self.get_mut_children().iter_mut() {
            child.finalize_recursive();
        }
        if self.get_is_dir()
            && self.get_order() == 100
            && !self.get_has_own_content()
            && let Some(min_child_order) = self
                .get_children()
                .iter()
                .map(DocCatalogNode::get_order)
                .min()
        {
            let _: &mut Self = self.set_order(min_child_order);
        }
        self.get_mut_children()
            .sort_by(|alpha_val: &DocCatalogNode, blue_val: &DocCatalogNode| {
                let a_root: bool = alpha_val.try_get_route().as_deref() == Some("/");
                let b_root: bool = blue_val.try_get_route().as_deref() == Some("/");
                if a_root && !b_root {
                    return Ordering::Less;
                }
                if b_root && !a_root {
                    return Ordering::Greater;
                }
                alpha_val
                    .get_order()
                    .cmp(&blue_val.get_order())
                    .then_with(|| {
                        alpha_val
                            .get_title()
                            .to_ascii_lowercase()
                            .cmp(&blue_val.get_title().to_ascii_lowercase())
                    })
                    .then_with(|| alpha_val.get_key().cmp(blue_val.get_key()))
            });
        let first_descendant: Option<String> =
            self.get_children()
                .iter()
                .find_map(|char_item: &DocCatalogNode| {
                    if char_item.get_has_own_content()
                        && !char_item.get_index_disabled()
                        && let Some(red_val) = char_item.try_get_route().as_deref()
                    {
                        return Some(red_val.to_string());
                    }
                    char_item.try_get_first_child_route().clone().or_else(|| {
                        if char_item.get_has_own_content() {
                            char_item.try_get_route().clone()
                        } else {
                            None
                        }
                    })
                });
        let _: &mut Self = self.set_first_child_route(first_descendant);
    }

    /// Finds a catalog node matching canonical route or relative directory key inside this subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Catalog node reference.
    /// - `&str` - Canonical route (for example `"/essay"` or `"/euv/core/app"`).
    ///
    /// # Returns
    ///
    /// - `Option<&Self>` - Matching catalog node if found.
    #[must_use]
    pub fn find_by_route_or_key(&self, route: &str) -> Option<&Self> {
        let trimmed: &str = route.trim_matches('/');
        if self.try_get_route().as_deref() == Some(route)
            || (!trimmed.is_empty() && self.get_key().trim_matches('/') == trimmed)
        {
            return Some(self);
        }
        for child in self.get_children().iter() {
            if let Some(found) = child.find_by_route_or_key(route) {
                return Some(found);
            }
        }
        None
    }

    /// Appends every readable page route inside this subtree in canonical depth-first catalog order using O(1) deduplication.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Catalog node reference.
    /// - `&mut HashSet<String>` - Already-emitted route set for O(1) deduplication.
    /// - `&mut Vec<String>` - Output ordered route list.
    pub(crate) fn collect_readable_routes_unique(
        &self,
        seen: &mut HashSet<String>,
        out: &mut Vec<String>,
    ) {
        if self.get_has_own_content()
            && let Some(red_val) = self.try_get_route().as_deref()
            && seen.insert(red_val.to_string())
        {
            out.push(red_val.to_string());
        }
        for child in self.get_children().iter() {
            child.collect_readable_routes_unique(seen, out);
        }
    }
}

/// Hierarchical tree construction for `DocTocTreeNode`.
impl DocTocTreeNode {
    /// Converts a flat heading list into a nested tree matching heading levels (`h1..=h4`).
    ///
    /// # Arguments
    ///
    /// - `&[DocTocItem]` - Flat document heading entries in document order.
    ///
    /// # Returns
    ///
    /// - `Vec<Self>` - Top-level tree roots with deeper headings nested under their parent heading.
    #[must_use]
    pub fn from_flat(items: &[DocTocItem]) -> Vec<Self> {
        /// Recursively attaches `incoming` under the deepest trailing node with a shallower heading level.
        ///
        /// # Arguments
        ///
        /// - `&mut Vec<DocTocTreeNode>` - Mutable sibling node list at the current depth.
        /// - `DocTocTreeNode` - Incoming heading tree node to insert.
        fn insert_node(roots: &mut Vec<DocTocTreeNode>, incoming: DocTocTreeNode) {
            if let Some(last) = roots.last_mut()
                && incoming.get_item().get_level() > last.get_item().get_level()
            {
                insert_node(last.get_mut_children(), incoming);
                return;
            }
            roots.push(incoming);
        }
        let mut roots: Vec<Self> = Vec::new();
        for it in items.iter() {
            insert_node(
                &mut roots,
                Self {
                    item: it.clone(),
                    children: Vec::new(),
                },
            );
        }
        roots
    }

    /// Returns `true` when this heading node or any nested child matches `slug`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tree node reference.
    /// - `&str` - Active heading anchor slug.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `slug` appears in this subtree.
    #[must_use]
    pub fn contains_slug(&self, slug: &str) -> bool {
        if !slug.is_empty() && self.get_item().get_slug().as_str() == slug {
            return true;
        }
        self.get_children()
            .iter()
            .any(|child: &DocTocTreeNode| child.contains_slug(slug))
    }
}

/// Filesystem-mirrored directory catalog tree builder on `DocSite`.
impl DocSite {
    /// Formats a raw directory segment name into a readable fallback folder label.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw directory segment name.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable fallback directory label.
    fn fallback_dir_label(seg: &str) -> String {
        let trimmed: &str = seg.trim();
        if trimmed.is_empty() {
            return DOCS_DEFAULT_TOC_LABEL.to_string();
        }
        trimmed.to_string()
    }

    /// Builds the recursive filesystem-mirrored directory catalog tree strictly matching the docs hierarchy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `Vec<DocCatalogNode>` - Deterministically ordered top-level catalog entries.
    #[must_use]
    pub fn catalog_tree(&self) -> Vec<DocCatalogNode> {
        let mut virtual_root: DocCatalogNode = DocCatalogNode {
            key: String::new(),
            title: String::new(),
            route: None,
            first_child_route: None,
            is_dir: true,
            index_disabled: false,
            has_own_content: false,
            expanded_pref: Some(true),
            collapsible: false,
            order: 0,
            locked: false,
            children: Vec::new(),
        };
        let mut dir_index_pages: HashMap<String, &DocPage> = HashMap::new();
        for page in self.get_pages().iter() {
            if page.get_hide_sidebar() {
                continue;
            }
            if page.get_is_dir_index() {
                let dir_key: String = page.directory_path();
                if !dir_key.is_empty() {
                    let _: Option<&DocPage> = dir_index_pages.insert(dir_key, page);
                }
            }
        }
        /// Ensures every directory prefix in `dir_path` exists under `root`, seeding directory metadata from `dir_index_pages`.
        ///
        /// # Arguments
        ///
        /// - `&mut DocCatalogNode` - Mutable virtual root node.
        /// - `&str` - Relative slash-separated directory path.
        /// - `&HashMap<String, &DocPage>` - Pre-indexed directory `README.md` metadata map.
        fn ensure_dir_chain(
            root: &mut DocCatalogNode,
            dir_path: &str,
            dir_index_pages: &HashMap<String, &DocPage>,
        ) {
            if dir_path.is_empty() {
                return;
            }
            let mut cur_node: &mut DocCatalogNode = root;
            let mut acc_key: String = String::new();
            for seg in dir_path.split('/') {
                if seg.is_empty() {
                    continue;
                }
                if !acc_key.is_empty() {
                    acc_key.push('/');
                }
                acc_key.push_str(seg);
                let pos_opt: Option<usize> =
                    cur_node
                        .get_children()
                        .iter()
                        .position(|char_item: &DocCatalogNode| {
                            char_item.get_is_dir() && char_item.get_key() == &acc_key
                        });
                let idx: usize = match pos_opt {
                    Some(item_index) => item_index,
                    None => {
                        let meta_opt: Option<&&DocPage> = dir_index_pages.get(&acc_key);
                        let (title, route, has_content, idx_dis, exp_pref, coll, order, locked): (
                            String,
                            Option<String>,
                            bool,
                            bool,
                            Option<bool>,
                            bool,
                            i32,
                            bool,
                        ) = if let Some(&dir_page) = meta_opt {
                            let label_str: String = dir_page
                                .try_get_dir_text()
                                .as_deref()
                                .filter(|source_val: &&str| !source_val.trim().is_empty())
                                .map(|text_value: &str| text_value.trim().to_string())
                                .unwrap_or_else(|| dir_page.get_title().clone());
                            let readable: bool = dir_page.has_readable_content();
                            let eff_order: i32 =
                                dir_page.get_dir_order().unwrap_or(dir_page.get_order());
                            (
                                label_str,
                                Some(dir_page.get_route().clone()),
                                readable,
                                dir_page.get_index_disabled(),
                                dir_page.get_dir_expanded(),
                                dir_page.get_dir_collapsible().unwrap_or(true),
                                eff_order,
                                dir_page.try_get_password().is_some(),
                            )
                        } else {
                            (
                                DocSite::fallback_dir_label(seg),
                                None,
                                false,
                                false,
                                None,
                                true,
                                100,
                                false,
                            )
                        };
                        cur_node.get_mut_children().push(DocCatalogNode {
                            key: acc_key.clone(),
                            title,
                            route,
                            first_child_route: None,
                            is_dir: true,
                            index_disabled: idx_dis,
                            has_own_content: has_content,
                            expanded_pref: exp_pref,
                            collapsible: coll,
                            order,
                            locked,
                            children: Vec::new(),
                        });
                        cur_node.get_children().len() - 1
                    }
                };
                cur_node = &mut cur_node.get_mut_children()[idx];
            }
        }
        for page in self.get_pages().iter() {
            if page.get_hide_sidebar() {
                continue;
            }
            let dir_path: String = page.directory_path();
            if page.get_is_dir_index() && !dir_path.is_empty() {
                ensure_dir_chain(&mut virtual_root, &dir_path, &dir_index_pages);
                continue;
            }
            ensure_dir_chain(&mut virtual_root, &dir_path, &dir_index_pages);
            let mut parent: &mut DocCatalogNode = &mut virtual_root;
            if !dir_path.is_empty() {
                let mut acc_key: String = String::new();
                for seg in dir_path.split('/') {
                    if seg.is_empty() {
                        continue;
                    }
                    if !acc_key.is_empty() {
                        acc_key.push('/');
                    }
                    acc_key.push_str(seg);
                    if let Some(pos) =
                        parent
                            .children
                            .iter()
                            .position(|char_item: &DocCatalogNode| {
                                char_item.get_is_dir() && char_item.get_key() == &acc_key
                            })
                    {
                        parent = &mut parent.children[pos];
                    }
                }
            }
            let readable: bool = page.has_readable_content();
            let route_str: String = page.get_route().clone();
            let exists_dir_same_route: bool =
                parent.children.iter().any(|color_item: &DocCatalogNode| {
                    color_item.try_get_route().as_deref() == Some(route_str.as_str())
                });
            if !exists_dir_same_route {
                parent.children.push(DocCatalogNode {
                    key: route_str.clone(),
                    title: page.get_title().clone(),
                    route: Some(route_str),
                    first_child_route: None,
                    is_dir: false,
                    index_disabled: false,
                    has_own_content: readable,
                    expanded_pref: None,
                    collapsible: false,
                    order: page.get_order(),
                    locked: page.try_get_password().is_some(),
                    children: Vec::new(),
                });
            }
        }
        virtual_root.finalize_recursive();
        virtual_root.children
    }

    /// Resolves any candidate route or folder path (including empty-README, `index: false`, or README-less folders) to a readable document route.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Candidate canonical route (for example `"/essay"`, `"/euv/core"`, `"/euv/ui/component/button"`).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Resolved readable document route when found in the site or catalog tree.
    #[must_use]
    pub fn resolve_readable_route(&self, route: &str) -> Option<String> {
        let normalized: String = {
            let text_value: &str = route.trim().trim_end_matches('/');
            if text_value.is_empty() {
                "/".to_string()
            } else if text_value.starts_with('/') {
                text_value.to_string()
            } else {
                format!("/{text_value}")
            }
        };
        let tree: Vec<DocCatalogNode> = self.catalog_tree();
        for root in tree.iter() {
            if let Some(node) = root.find_by_route_or_key(&normalized) {
                if !node.get_is_dir() || (node.get_has_own_content() && !node.get_index_disabled())
                {
                    if let Some(red_val) = node.try_get_route().as_deref() {
                        return Some(red_val.to_string());
                    }
                } else if let Some(first) = node.try_get_first_child_route().as_deref() {
                    return Some(first.to_string());
                } else if let Some(radius_val) = node.try_get_route().as_deref() {
                    return Some(radius_val.to_string());
                }
            }
        }
        self.find_by_route(&normalized)
            .map(|point_val: &DocPage| point_val.get_route().clone())
    }

    /// Returns all visible readable routes in canonical depth-first directory catalog order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered readable canonical routes across the entire site.
    #[must_use]
    pub fn catalog_ordered_routes(&self) -> Vec<String> {
        let tree: Vec<DocCatalogNode> = self.catalog_tree();
        let mut out: Vec<String> = Vec::with_capacity(self.get_pages().len());
        let mut seen: HashSet<String> = HashSet::with_capacity(self.get_pages().len());
        for node in tree.iter() {
            node.collect_readable_routes_unique(&mut seen, &mut out);
        }
        if out.is_empty() {
            for page in self.get_pages().iter() {
                if !page.get_hide_sidebar() && seen.insert(page.get_route().clone()) {
                    out.push(page.get_route().clone());
                }
            }
        }
        out
    }

    /// Returns ordered readable routes strictly scoped to the top-level directory owning `route` using a precomputed `catalog` tree.
    ///
    /// Home (`/`), directory (`/directory`), and pages inside a single-page section return no cross-directory neighbors so pagination never crosses top-level project boundaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&[DocCatalogNode]` - Precomputed top-level directory catalog tree.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Strictly section-scoped canonical route list in reading order.
    #[must_use]
    pub fn section_ordered_routes_from_tree(
        &self,
        catalog: &[DocCatalogNode],
        route: &str,
    ) -> Vec<String> {
        if route == "/" || route == DOCS_DIRECTORY_ROUTE {
            return Vec::new();
        }
        if self
            .find_by_route(route)
            .is_some_and(|page: &DocPage| page.get_is_home())
        {
            return Vec::new();
        }
        let first_seg: Option<&str> = route
            .trim_start_matches('/')
            .split('/')
            .next()
            .filter(|seg: &&str| !seg.is_empty());
        for node in catalog.iter() {
            if !node.get_is_dir() {
                continue;
            }
            let seg_matched: bool =
                first_seg.is_some_and(|seg: &str| seg == node.get_key().as_str());
            if node.contains_route(route) || seg_matched {
                let mut out: Vec<String> = Vec::new();
                let mut seen: HashSet<String> = HashSet::new();
                node.collect_readable_routes_unique(&mut seen, &mut out);
                return out;
            }
        }
        let mut standalone: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for node in catalog.iter() {
            if node.get_is_dir() {
                continue;
            }
            if node.try_get_route().as_deref() == Some("/") {
                continue;
            }
            if let Some(r) = node.try_get_route().as_deref()
                && !self
                    .find_by_route(r)
                    .is_some_and(|page: &DocPage| page.get_is_home())
                && seen.insert(r.to_string())
            {
                standalone.push(r.to_string());
            }
        }
        if standalone.len() <= 1 {
            Vec::new()
        } else {
            standalone
        }
    }

    /// Returns ordered readable routes strictly scoped to the top-level directory owning `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Strictly section-scoped canonical route list in reading order.
    #[must_use]
    pub fn section_ordered_routes(&self, route: &str) -> Vec<String> {
        let catalog: Vec<DocCatalogNode> = self.catalog_tree();
        self.section_ordered_routes_from_tree(&catalog, route)
    }

    /// Partitions `count` cards into balanced row counts fitting within `max_cols` columns per row.
    ///
    /// Places all cards on one full row when `count <= max_cols`, splits evenly across equal-size rows
    /// via the largest exact divisor in `2..=max_cols` when divisible (covering every even `count > max_cols`),
    /// and distributes any remaining odd count across `ceil(count / max_cols)` rows differing by at most 1.
    ///
    /// # Arguments
    ///
    /// - `usize` - Total number of cards to arrange.
    /// - `usize` - Maximum columns permitted at the active viewport breakpoint.
    ///
    /// # Returns
    ///
    /// - `Vec<usize>` - Ordered per-row card counts summing to `count`.
    #[must_use]
    pub fn balanced_row_sizes(count: usize, max_cols: usize) -> Vec<usize> {
        if count == 0 {
            return Vec::new();
        }
        let cap: usize = max_cols.max(1);
        if cap == 1 {
            return vec![1; count];
        }
        if count <= cap {
            return vec![count];
        }
        if let Some(exact_cols) = (2..=cap)
            .rev()
            .find(|&cols: &usize| count.is_multiple_of(cols))
        {
            return vec![exact_cols; count / exact_cols];
        }
        let row_count: usize = count.div_ceil(cap);
        let base: usize = count / row_count;
        let rem: usize = count % row_count;
        let mut rows: Vec<usize> = Vec::with_capacity(row_count);
        for idx in 0..row_count {
            rows.push(base + usize::from(idx < rem));
        }
        rows
    }

    /// Recursively loads all `.md` files under `root_dir` into a sorted `DocSite`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Root Markdown or project directory.
    ///
    /// # Returns
    ///
    /// - `io::Result<Self>` - Loaded documentation site or I/O error.
    pub fn load(root_dir: &Path) -> io::Result<Self> {
        load_doc_site(root_dir)
    }

    /// Recursively loads all `.md` files under `root_dir` with optional site title override.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Root Markdown or project directory.
    /// - `Option<&str>` - Optional explicit site title override.
    ///
    /// # Returns
    ///
    /// - `io::Result<Self>` - Loaded documentation site or I/O error.
    pub fn load_with_options(root_dir: &Path, title_override: Option<&str>) -> io::Result<Self> {
        load_doc_site_with_options(root_dir, title_override)
    }

    /// Loads a single locale content directory using shared site and locale configuration.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Root Markdown source directory.
    /// - `&DocSiteConfig` - Shared site configuration.
    /// - `&DocLocaleConfig` - Active locale descriptor.
    /// - `Option<&Path>` - Optional excluded output directory.
    ///
    /// # Returns
    ///
    /// - `io::Result<Self>` - Loaded documentation site for the locale.
    pub fn load_locale(
        src_dir: &Path,
        config_spec: &DocSiteConfig,
        locale: &DocLocaleConfig,
        exclude_dir: Option<&Path>,
    ) -> io::Result<Self> {
        load_locale_site(src_dir, config_spec, locale, exclude_dir)
    }

    /// Packs this site into a split plaintext shell JSON and `EUVZ`-compressed body payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    ///
    /// # Returns
    ///
    /// - `Result<PackedSiteBundle, DocsCodecError>` - Packed plaintext shell and compressed bodies.
    pub fn pack_bundle(&self) -> Result<PackedSiteBundle, DocsCodecError> {
        pack_site_bundle(self)
    }

    /// Unpacks a split plaintext shell JSON and `EUVZ`-compressed body payload into a `DocSite`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Compact plaintext shell JSON.
    /// - `&[u8]` - `EUVZ`-compressed page body payload bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, DocsCodecError>` - Hydrated documentation site.
    pub fn unpack_bundle(
        shell_json: &str,
        compressed_bodies: &[u8],
    ) -> Result<Self, DocsCodecError> {
        unpack_site_bundle(shell_json, compressed_bodies)
    }
}

/// Markdown page parsing helpers for `DocPage`.
impl DocPage {
    /// Parses a raw Markdown document with optional YAML frontmatter into a `DocPage`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical page route.
    /// - `&str` - Default sidebar section title.
    /// - `&str` - Raw Markdown source text.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed documentation page.
    #[must_use]
    pub fn parse_markdown(route: &str, default_section: &str, raw: &str) -> Self {
        parse_markdown_page(route, default_section, raw)
    }
}

/// Site configuration loader helpers for `DocSiteConfig`.
impl DocSiteConfig {
    /// Loads optional `site:` and `locales:` configuration from root `README.md` frontmatter.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Root Markdown or project directory.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed site and locale configuration when declared.
    #[must_use]
    pub fn load(src_dir: &Path) -> Option<Self> {
        load_site_config(src_dir)
    }
}
