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
        cfg: &DocSiteConfig,
        locale: Option<&DocLocaleConfig>,
    ) {
        self.set_release_marker(EUV_DOCS_RELEASE_MARKER.to_string());
        if let Some(logo) = cfg.get_site().try_get_logo().as_deref()
            && !logo.trim().is_empty()
        {
            self.set_logo(logo.trim().to_string());
        }
        if let Some(link) = cfg.get_site().try_get_footer_link().as_deref()
            && !link.trim().is_empty()
        {
            self.set_footer_link(link.trim().to_string());
        }
        self.set_footer_items(cfg.get_site().get_footer_items().clone());
        self.set_locales(unique_locales(cfg.get_locales()));
        if let Some(loc) = locale {
            self.set_lang(if loc.get_lang().trim().is_empty() {
                DOCS_DEFAULT_LANG.to_string()
            } else {
                loc.get_lang().trim().to_string()
            });
            self.set_locale_prefix(loc.get_prefix().clone());
            if let Some(f) = loc.try_get_footer().as_deref() {
                self.set_footer(f.to_string());
            } else if let Some(f) = cfg.get_site().try_get_footer().as_deref() {
                self.set_footer(f.to_string());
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
            if let Some(f) = cfg.get_site().try_get_footer().as_deref() {
                self.set_footer(f.to_string());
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
        let lbl: &str = self.get_toc_label().trim();
        if lbl.is_empty() {
            DOCS_DEFAULT_TOC_LABEL
        } else {
            lbl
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
        let lbl: &str = self.get_prev_label().trim();
        if lbl.is_empty() {
            DOCS_DEFAULT_PREV_LABEL
        } else {
            lbl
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
        let lbl: &str = self.get_next_label().trim();
        if lbl.is_empty() {
            DOCS_DEFAULT_NEXT_LABEL
        } else {
            lbl
        }
    }

    /// Searches pages matching `query` (case-insensitive) across title, route, and content blocks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation site reference.
    /// - `&str` - Search query text.
    ///
    /// # Returns
    ///
    /// - `Vec<&DocPage>` - Matching pages in display order.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&DocPage> {
        let needle: String = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return self.get_pages().iter().collect();
        }
        self.get_pages()
            .iter()
            .filter(|page: &&DocPage| page.matches_query(&needle))
            .collect()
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
            .trim_end_matches(".html");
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
                            for h in headers.iter() {
                                if !excerpt.is_empty() {
                                    excerpt.push(' ');
                                }
                                excerpt.push_str(h);
                            }
                            for r in rows.iter().take(3) {
                                for cell in r.iter() {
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
                .filter(|c: &char| {
                    let cp: u32 = *c as u32;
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
                    for h in headers.iter() {
                        words += h.split_whitespace().count();
                    }
                    for r in rows.iter() {
                        for cell in r.iter() {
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
        if self.get_title().to_ascii_lowercase().contains(needle)
            || self.get_route().to_ascii_lowercase().contains(needle)
            || self.get_summary().to_ascii_lowercase().contains(needle)
        {
            return true;
        }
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
                    let in_headers: bool = headers
                        .iter()
                        .any(|h: &String| h.to_ascii_lowercase().contains(needle));
                    let in_rows: bool = rows.iter().any(|row: &Vec<String>| {
                        row.iter()
                            .any(|cell: &String| cell.to_ascii_lowercase().contains(needle))
                    });
                    in_headers || in_rows
                }
                DocBlock::HorizontalRule => false,
            })
    }
}
