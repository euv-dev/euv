use super::*;

/// Parses a single Markdown document with optional YAML frontmatter into a `DocPage`.
///
/// # Arguments
///
/// - `&str` - Canonical route path for this page.
/// - `&str` - Section label derived from directory hierarchy.
/// - `&str` - Raw Markdown source text.
///
/// # Returns
///
/// - `DocPage` - Parsed structured documentation page.
#[must_use]
pub(crate) fn parse_markdown_page(route: &str, default_section: &str, raw: &str) -> DocPage {
    let (frontmatter, body): (DocFrontmatter, &str) = split_frontmatter(raw);
    parse_markdown_page_with_frontmatter(route, default_section, frontmatter, body)
}

/// Returns `true` when `raw` is an HTML line-break tag (`<br>`, `<br/>`, `<br />`).
///
/// # Arguments
///
/// - `&str` - Inline HTML slice emitted by the Markdown parser.
///
/// # Returns
///
/// - `bool` - Whether the slice represents an HTML `<br>` element.
fn is_html_br(raw: &str) -> bool {
    let trimmed: &str = raw.trim();
    if trimmed.len() < 4 || !trimmed.starts_with('<') || !trimmed.ends_with('>') {
        return false;
    }
    let inner: &str = trimmed[1..trimmed.len() - 1].trim();
    let tag: &str = inner.trim_end_matches('/').trim();
    tag.eq_ignore_ascii_case("br")
}

/// Sanitizes an explicit Markdown custom heading anchor (`{#...}`) while preserving `_`, `.`, `-`, and alphanumeric characters.
///
/// # Arguments
///
/// - `&str` - Raw custom heading ID string.
///
/// # Returns
///
/// - `String` - Safe anchor ID retaining valid ASCII anchor punctuation.
fn sanitize_custom_id(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    let mut out: String = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-' {
            out.push(ch);
        } else if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') && !trimmed.ends_with('-') {
        let _: Option<char> = out.pop();
    }
    out
}

/// Flushes buffered paragraph, definition-list, or list-item prose before emitting a nested block element.
///
/// # Arguments
///
/// - `&mut Vec<DocBlock>` - Destination block list.
/// - `&mut [(String, usize)]` - Active nested list-item text slice paired with blockquote entry depth.
/// - `&mut String` - Active non-list prose buffer.
/// - `bool` - Whether a paragraph or definition-list block is currently open.
/// - `usize` - Current blockquote nesting depth.
fn flush_pending_prose(
    blocks: &mut Vec<DocBlock>,
    list_stack: &mut [(String, usize)],
    buffer: &mut String,
    in_prose_block: bool,
    blockquote_depth: usize,
) {
    if let Some((top_text, item_bq_depth)) = list_stack.last_mut()
        && blockquote_depth == *item_bq_depth
    {
        let trimmed: String = top_text.trim().to_string();
        if !trimmed.is_empty() {
            blocks.push(DocBlock::ListItem(trimmed));
            top_text.clear();
        }
        return;
    }
    if in_prose_block {
        let trimmed: String = buffer.trim().to_string();
        if !trimmed.is_empty() {
            if blockquote_depth > 0 {
                blocks.push(DocBlock::BlockQuote(trimmed));
            } else {
                blocks.push(DocBlock::Paragraph(trimmed));
            }
            buffer.clear();
        }
    }
}

/// Parses a Markdown body whose YAML frontmatter has already been extracted into a `DocPage`.
///
/// # Arguments
///
/// - `&str` - Canonical route path for this page.
/// - `&str` - Section label derived from directory hierarchy.
/// - `DocFrontmatter` - Pre-parsed YAML frontmatter metadata.
/// - `&str` - Markdown body slice following frontmatter.
///
/// # Returns
///
/// - `DocPage` - Parsed structured documentation page.
fn parse_markdown_page_with_frontmatter(
    route: &str,
    default_section: &str,
    frontmatter: DocFrontmatter,
    body: &str,
) -> DocPage {
    let mut blocks: Vec<DocBlock> = Vec::with_capacity((body.len() / 160).clamp(8, 256));
    let mut toc: Vec<DocTocItem> = Vec::with_capacity((body.len() / 512).clamp(4, 32));
    let mut seen_slugs: BTreeMap<String, usize> = BTreeMap::new();
    let mut active_heading: Option<(u8, Option<CowStr<'_>>)> = None;
    let mut first_h1_title: Option<String> = None;
    let mut in_paragraph: bool = false;
    let mut in_def_title: bool = false;
    let mut in_def_body: bool = false;
    let mut list_stack: Vec<(String, usize)> = Vec::new();
    let mut blockquote_depth: usize = 0;
    let mut in_table: bool = false;
    let mut in_table_head: bool = false;
    let mut in_table_cell: bool = false;
    let mut table_headers: Vec<String> = Vec::new();
    let mut table_rows: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut active_code_lang: Option<String> = None;
    let mut active_image_src: Option<String> = None;
    let mut image_alt_buf: String = String::new();
    let mut buffer: String = String::with_capacity(256);
    let parser_options: Options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_MATH
        | Options::ENABLE_GFM
        | Options::ENABLE_DEFINITION_LIST
        | Options::ENABLE_SUPERSCRIPT
        | Options::ENABLE_SUBSCRIPT;
    let parser: Parser<'_> = Parser::new_ext(body, parser_options);
    for event in parser {
        let in_def_block: bool = in_def_title || in_def_body;
        let in_prose_block: bool = in_paragraph || in_def_block;
        let active_list_item: bool = list_stack
            .last()
            .is_some_and(|&(_, bq_depth): &(String, usize)| bq_depth == blockquote_depth);
        match event {
            pulldown_cmark::Event::Start(Tag::Heading { level, id, .. }) => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                active_heading = Some((heading_level_num(level), id));
                buffer.clear();
            }
            pulldown_cmark::Event::End(TagEnd::Heading(_)) => {
                if let Some((level, custom_id)) = active_heading.take() {
                    let text: String = buffer.trim().to_string();
                    if !text.is_empty() {
                        if blockquote_depth > 0 {
                            blocks.push(DocBlock::BlockQuote(text));
                        } else {
                            if level == 1 && first_h1_title.is_none() {
                                first_h1_title = Some(text.clone());
                            }
                            let raw_slug: String = custom_id
                                .as_deref()
                                .map(sanitize_custom_id)
                                .filter(|text_value: &String| !text_value.is_empty())
                                .unwrap_or_else(|| slugify(&text));
                            let slug: String = deduplicate_slug(raw_slug, &mut seen_slugs);
                            if (2..=4).contains(&level) {
                                toc.push(DocTocItem::new(level, slug.clone(), text.clone()));
                            }
                            blocks.push(DocBlock::Heading { level, slug, text });
                        }
                    }
                }
                buffer.clear();
            }
            pulldown_cmark::Event::Start(Tag::BlockQuote(_)) => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                blockquote_depth += 1;
            }
            pulldown_cmark::Event::End(TagEnd::BlockQuote(_)) => {
                blockquote_depth = blockquote_depth.saturating_sub(1);
            }
            pulldown_cmark::Event::Start(Tag::Table(_)) => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                in_table = true;
                table_headers.clear();
                table_rows.clear();
            }
            pulldown_cmark::Event::End(TagEnd::Table) => {
                if in_table {
                    in_table = false;
                    let headers: Vec<String> = take(&mut table_headers);
                    let rows: Vec<Vec<String>> = take(&mut table_rows);
                    if !headers.is_empty() || !rows.is_empty() {
                        blocks.push(DocBlock::Table { headers, rows });
                    }
                }
            }
            pulldown_cmark::Event::Start(Tag::TableHead) => {
                in_table_head = true;
                current_row.clear();
            }
            pulldown_cmark::Event::End(TagEnd::TableHead) => {
                in_table_head = false;
                table_headers = take(&mut current_row);
            }
            pulldown_cmark::Event::Start(Tag::TableRow) => {
                current_row.clear();
            }
            pulldown_cmark::Event::End(TagEnd::TableRow) => {
                if !in_table_head {
                    table_rows.push(take(&mut current_row));
                }
            }
            pulldown_cmark::Event::Start(Tag::TableCell) => {
                in_table_cell = true;
                buffer.clear();
            }
            pulldown_cmark::Event::End(TagEnd::TableCell) => {
                if in_table_cell {
                    in_table_cell = false;
                    current_row.push(buffer.trim().to_string());
                }
                buffer.clear();
            }
            pulldown_cmark::Event::Start(Tag::DefinitionListTitle) => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                in_def_title = true;
                buffer.clear();
            }
            pulldown_cmark::Event::End(TagEnd::DefinitionListTitle) => {
                if in_def_title {
                    in_def_title = false;
                    let text: String = buffer.trim().to_string();
                    if !text.is_empty() {
                        if blockquote_depth > 0 {
                            blocks.push(DocBlock::BlockQuote(text));
                        } else {
                            blocks.push(DocBlock::Paragraph(text));
                        }
                    }
                    buffer.clear();
                }
            }
            pulldown_cmark::Event::Start(Tag::DefinitionListDefinition) => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                in_def_body = true;
                buffer.clear();
            }
            pulldown_cmark::Event::End(TagEnd::DefinitionListDefinition) => {
                if in_def_body {
                    in_def_body = false;
                    let text: String = buffer.trim().to_string();
                    if !text.is_empty() {
                        if blockquote_depth > 0 {
                            blocks.push(DocBlock::BlockQuote(text));
                        } else {
                            blocks.push(DocBlock::Paragraph(text));
                        }
                    }
                    buffer.clear();
                }
            }
            pulldown_cmark::Event::Start(Tag::Paragraph) => {
                if !active_list_item {
                    in_paragraph = true;
                    buffer.clear();
                }
            }
            pulldown_cmark::Event::End(TagEnd::Paragraph) => {
                if in_paragraph {
                    in_paragraph = false;
                    let text: String = buffer.trim().to_string();
                    if !text.is_empty() {
                        if blockquote_depth > 0 {
                            blocks.push(DocBlock::BlockQuote(text));
                        } else {
                            blocks.push(DocBlock::Paragraph(text));
                        }
                    }
                    buffer.clear();
                } else if active_list_item
                    && let Some((top, _)) = list_stack.last_mut()
                    && !top.is_empty()
                {
                    top.push(' ');
                }
            }
            pulldown_cmark::Event::Start(Tag::Item) => {
                if let Some((parent_text, _)) = list_stack.last_mut() {
                    let trimmed: String = parent_text.trim().to_string();
                    if !trimmed.is_empty() {
                        blocks.push(DocBlock::ListItem(trimmed));
                        parent_text.clear();
                    }
                }
                list_stack.push((String::new(), blockquote_depth));
            }
            pulldown_cmark::Event::End(TagEnd::Item) => {
                if let Some((item_buf, _)) = list_stack.pop() {
                    let text: String = item_buf.trim().to_string();
                    if !text.is_empty() {
                        blocks.push(DocBlock::ListItem(text));
                    }
                }
            }
            pulldown_cmark::Event::Start(Tag::CodeBlock(kind)) => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                let lang: String = match kind {
                    CodeBlockKind::Fenced(tag) => {
                        let trimmed: &str = tag
                            .trim()
                            .split([' ', '\t', ',', '{'])
                            .next()
                            .unwrap_or("")
                            .trim();
                        if trimmed.is_empty() {
                            DEFAULT_CODE_LANG.to_string()
                        } else {
                            trimmed.to_string()
                        }
                    }
                    CodeBlockKind::Indented => DEFAULT_CODE_LANG.to_string(),
                };
                active_code_lang = Some(lang);
                buffer.clear();
            }
            pulldown_cmark::Event::End(TagEnd::CodeBlock) => {
                if let Some(language) = active_code_lang.take() {
                    let code: String = buffer.trim_end().to_string();
                    blocks.push(DocBlock::Code { language, code });
                }
                buffer.clear();
            }
            pulldown_cmark::Event::Start(Tag::Image { dest_url, .. }) => {
                if active_heading.is_none() && !in_table_cell {
                    flush_pending_prose(
                        &mut blocks,
                        &mut list_stack,
                        &mut buffer,
                        in_prose_block,
                        blockquote_depth,
                    );
                }
                active_image_src = Some(dest_url.into_string());
                image_alt_buf.clear();
            }
            pulldown_cmark::Event::End(TagEnd::Image) => {
                if let Some(src) = active_image_src.take() {
                    let alt: String = image_alt_buf.trim().to_string();
                    image_alt_buf.clear();
                    if active_heading.is_some() || in_table_cell {
                        buffer.push_str(&alt);
                    } else if !src.is_empty() {
                        blocks.push(DocBlock::Image { alt, src });
                    }
                }
            }
            pulldown_cmark::Event::TaskListMarker(checked) => {
                let marker: &str = if checked {
                    TASK_CHECKED_PREFIX
                } else {
                    TASK_UNCHECKED_PREFIX
                };
                if active_list_item && let Some((top, _)) = list_stack.last_mut() {
                    top.push_str(marker);
                } else {
                    buffer.push_str(marker);
                }
            }
            pulldown_cmark::Event::Rule => {
                flush_pending_prose(
                    &mut blocks,
                    &mut list_stack,
                    &mut buffer,
                    in_prose_block,
                    blockquote_depth,
                );
                blocks.push(DocBlock::HorizontalRule);
            }
            pulldown_cmark::Event::DisplayMath(math) => {
                if active_image_src.is_some() {
                    image_alt_buf.push_str(&math);
                } else if active_heading.is_some() || in_table_cell {
                    buffer.push_str(&math);
                } else {
                    flush_pending_prose(
                        &mut blocks,
                        &mut list_stack,
                        &mut buffer,
                        in_prose_block,
                        blockquote_depth,
                    );
                    let trimmed: String = math.trim().to_string();
                    if !trimmed.is_empty() {
                        if blockquote_depth > 0 {
                            blocks.push(DocBlock::BlockQuote(trimmed));
                        } else {
                            blocks.push(DocBlock::Paragraph(trimmed));
                        }
                    }
                }
            }
            pulldown_cmark::Event::Text(text)
            | pulldown_cmark::Event::Code(text)
            | pulldown_cmark::Event::InlineMath(text) => {
                if active_image_src.is_some() {
                    image_alt_buf.push_str(&text);
                } else if active_list_item
                    && active_code_lang.is_none()
                    && active_heading.is_none()
                    && !in_table_cell
                {
                    if let Some((top, _)) = list_stack.last_mut() {
                        top.push_str(&text);
                    }
                } else {
                    buffer.push_str(&text);
                }
            }
            pulldown_cmark::Event::InlineHtml(html) if is_html_br(&html) => {
                let sep: char =
                    if active_image_src.is_some() || active_heading.is_some() || in_table_cell {
                        ' '
                    } else {
                        '\n'
                    };
                if active_image_src.is_some() {
                    image_alt_buf.push(sep);
                } else if active_list_item
                    && active_code_lang.is_none()
                    && active_heading.is_none()
                    && !in_table_cell
                {
                    if let Some((top, _)) = list_stack.last_mut() {
                        top.push(sep);
                    }
                } else {
                    buffer.push(sep);
                }
            }
            pulldown_cmark::Event::SoftBreak => {
                let sep: char = if active_code_lang.is_some() {
                    '\n'
                } else {
                    ' '
                };
                if active_image_src.is_some() {
                    image_alt_buf.push(sep);
                } else if active_list_item
                    && active_code_lang.is_none()
                    && active_heading.is_none()
                    && !in_table_cell
                {
                    if let Some((top, _)) = list_stack.last_mut() {
                        top.push(sep);
                    }
                } else {
                    buffer.push(sep);
                }
            }
            pulldown_cmark::Event::HardBreak => {
                let sep: char =
                    if active_image_src.is_some() || active_heading.is_some() || in_table_cell {
                        ' '
                    } else {
                        '\n'
                    };
                if active_image_src.is_some() {
                    image_alt_buf.push(sep);
                } else if active_list_item
                    && active_code_lang.is_none()
                    && active_heading.is_none()
                    && !in_table_cell
                {
                    if let Some((top, _)) = list_stack.last_mut() {
                        top.push(sep);
                    }
                } else {
                    buffer.push(sep);
                }
            }
            _ => {}
        }
    }
    let DocFrontmatter {
        title: fm_title,
        order: fm_order,
        tagline: fm_tagline,
        description: fm_description,
        section: fm_section,
        updated: fm_updated,
        date: fm_date,
        category: fm_categories,
        index: fm_index,
        expanded: fm_expanded,
        dir: fm_dir,
        password: fm_password,
        home: fm_home,
        hero_text: fm_hero_text,
        actions: fm_actions,
        stats: fm_stats,
        features: fm_features,
        sidebar: fm_sidebar,
        ..
    } = frontmatter;
    if toc.is_empty() {
        for blue_val in blocks.iter() {
            if let DocBlock::Heading { level, slug, text } = blue_val
                && *level == 1
            {
                toc.push(DocTocItem::new(*level, slug.clone(), text.clone()));
            }
        }
    }
    let clean_fm_title: Option<String> = fm_title.filter(|t: &String| !t.trim().is_empty());
    let promoted_first_toc: bool =
        clean_fm_title.is_none() && first_h1_title.is_none() && !toc.is_empty();
    let fallback_title: String = first_h1_title
        .or_else(|| {
            toc.first()
                .map(|item: &DocTocItem| item.get_title().clone())
        })
        .unwrap_or_else(|| title_from_route(route));
    let title: String = clean_fm_title.unwrap_or(fallback_title);
    if toc.first().is_some_and(|item: &DocTocItem| {
        (item.get_level() == 1 || promoted_first_toc)
            && item.get_title().trim().eq_ignore_ascii_case(title.trim())
    }) {
        let _: DocTocItem = toc.remove(0);
    }
    let dir_order: Option<i32> = fm_dir.as_ref().and_then(DocDirFrontmatter::get_order);
    let dir_text: Option<String> = fm_dir
        .as_ref()
        .and_then(|delta_val: &DocDirFrontmatter| delta_val.try_get_text().clone())
        .filter(|label_str: &String| !label_str.trim().is_empty());
    let dir_link: Option<bool> = fm_dir.as_ref().and_then(DocDirFrontmatter::get_link);
    let dir_collapsible: Option<bool> =
        fm_dir.as_ref().and_then(DocDirFrontmatter::get_collapsible);
    let default_order: i32 = if route == ROUTE_ROOT || fm_home {
        -1000
    } else {
        100
    };
    let order: i32 = fm_order.or(dir_order).unwrap_or(default_order);
    let section: String = fm_section
        .filter(|val: &String| !val.trim().is_empty())
        .unwrap_or_else(|| default_section.to_string());
    let clean_tagline: Option<String> = fm_tagline
        .map(|val: String| val.trim().to_string())
        .filter(|val: &String| !val.is_empty());
    let clean_description: Option<String> = fm_description
        .map(|val: String| val.trim().to_string())
        .filter(|val: &String| !val.is_empty());
    let summary: String = clean_tagline.or(clean_description).unwrap_or_else(|| {
        blocks
            .iter()
            .find_map(|byte_val: &DocBlock| match byte_val {
                DocBlock::Paragraph(point_val) | DocBlock::BlockQuote(point_val) => {
                    Some(point_val.clone())
                }
                _ => None,
            })
            .unwrap_or_default()
    });
    let clean_date: Option<String> = fm_date.filter(|val: &String| !val.trim().is_empty());
    let resolved_updated: Option<String> = fm_updated
        .filter(|val: &String| !val.trim().is_empty())
        .or_else(|| clean_date.clone());
    let mut page: DocPage = DocPage::new(
        route.to_string(),
        title,
        order,
        section,
        summary,
        blocks,
        toc,
    );
    page.set_markdown_body(body.to_string());
    page.set_updated(resolved_updated);
    page.set_home_meta(
        fm_home,
        fm_hero_text.filter(|val: &String| !val.trim().is_empty()),
        fm_actions,
        fm_stats,
        fm_features,
    );
    page.set_hide_sidebar(fm_sidebar == Some(false));
    page.set_dir_meta(
        fm_index == Some(false) || dir_link == Some(false),
        fm_expanded,
        dir_order,
        dir_text,
        dir_collapsible,
    );
    page.set_page_meta(
        fm_password.filter(|pw: &String| !pw.trim().is_empty()),
        clean_date,
        fm_categories,
    );
    page
}

/// Validates a declared locale directory path, rejecting empty, absolute, or parent-traversing values.
///
/// # Arguments
///
/// - `&str` - Raw `locale.dir` value from frontmatter.
///
/// # Returns
///
/// - `io::Result<(PathBuf, bool)>` - Normalized relative path and whether it refers to the root directory (`.`).
fn validate_locale_rel_dir(raw_dir: &str) -> io::Result<(PathBuf, bool)> {
    let trimmed: &str = raw_dir.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return Err(Error::new(ErrorKind::InvalidInput, ERR_INVALID_LOCALE_DIR));
    }
    if trimmed.split(['/', '\\']).any(|seg: &str| seg == "..") {
        return Err(Error::new(ErrorKind::InvalidInput, ERR_INVALID_LOCALE_DIR));
    }
    let rel: &Path = Path::new(trimmed);
    if rel.is_absolute() {
        return Err(Error::new(ErrorKind::InvalidInput, ERR_INVALID_LOCALE_DIR));
    }
    let mut normalized: PathBuf = PathBuf::new();
    for comp in rel.components() {
        match comp {
            path::Component::Prefix(_) | path::Component::RootDir | path::Component::ParentDir => {
                return Err(Error::new(ErrorKind::InvalidInput, ERR_INVALID_LOCALE_DIR));
            }
            path::Component::CurDir => {}
            path::Component::Normal(seg) => {
                normalized.push(seg);
            }
        }
    }
    let is_root_dir: bool = normalized.as_os_str().is_empty();
    Ok((normalized, is_root_dir))
}

/// Returns `true` when `raw_dir` names a valid non-root subdirectory that exists beneath `src_dir`.
///
/// # Arguments
///
/// - `&Path` - Candidate source documentation directory.
/// - `&str` - Declared `locale.dir` value.
///
/// # Returns
///
/// - `bool` - Whether a matching locale subdirectory exists directly under `src_dir`.
fn locale_dir_exists_as_subdir(src_dir: &Path, raw_dir: &str) -> bool {
    let Ok((rel, is_root_dir)) = validate_locale_rel_dir(raw_dir) else {
        return false;
    };
    !is_root_dir && src_dir.join(rel).is_dir()
}

/// Merges local `<src_dir>/README.md` `site:` metadata over parent `README.md` `site:` defaults.
///
/// # Arguments
///
/// - `DocSiteFrontmatter` - Site metadata declared in `<src_dir>/README.md`.
/// - `DocSiteFrontmatter` - Fallback site metadata declared in `<src_dir>/../README.md`.
///
/// # Returns
///
/// - `DocSiteFrontmatter` - Combined site metadata preserving local overrides.
fn merge_site_frontmatter(
    local: DocSiteFrontmatter,
    parent: DocSiteFrontmatter,
) -> DocSiteFrontmatter {
    DocSiteFrontmatter {
        title: local.title.or(parent.title),
        description: local.description.or(parent.description),
        logo: local.logo.or(parent.logo),
        url: local.url.or(parent.url),
        footer: local.footer.or(parent.footer),
        footer_link: local.footer_link.or(parent.footer_link),
        footer_items: if !local.footer_items.is_empty() {
            local.footer_items
        } else {
            parent.footer_items
        },
    }
}

/// Deduplicates locale entries by normalized content directory while preserving declaration order.
///
/// # Arguments
///
/// - `&[DocLocaleConfig]` - Declared locale entries from frontmatter.
///
/// # Returns
///
/// - `Vec<DocLocaleConfig>` - Unique locale entries ordered by first occurrence of `dir`.
#[must_use]
pub(crate) fn unique_locales(locales: &[DocLocaleConfig]) -> Vec<DocLocaleConfig> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out: Vec<DocLocaleConfig> = Vec::with_capacity(locales.len());
    for loc in locales.iter() {
        let trimmed: &str = loc.get_dir().trim().trim_end_matches('/');
        let key: String = if trimmed.is_empty() {
            String::new()
        } else {
            trimmed.to_ascii_lowercase()
        };
        if key.is_empty() {
            continue;
        }
        if seen.insert(key) {
            out.push(loc.clone());
        }
    }
    out
}

/// Inspects `<src_dir>/README.md` and `<src_dir>/../README.md` for a multi-locale `DocSiteConfig` frontmatter block.
///
/// # Arguments
///
/// - `&Path` - Source documentation directory (for example `docs/`).
///
/// # Returns
///
/// - `Option<DocSiteConfig>` - Parsed site and locale configuration when `site:` or `locales:` is declared.
#[must_use]
pub(crate) fn load_site_config(src_dir: &Path) -> Option<DocSiteConfig> {
    let src_readme: PathBuf = src_dir.join(README_FILENAME);
    let mut local_site: Option<DocSiteFrontmatter> = None;
    if src_readme.is_file()
        && let Ok(raw) = fs::read_to_string(&src_readme)
    {
        let (fm, _): (DocFrontmatter, &str) = split_frontmatter(&raw);
        if !fm.locales.is_empty() {
            return Some(DocSiteConfig {
                site: fm.site.unwrap_or_default(),
                locales: fm.locales,
            });
        }
        local_site = fm.site;
    }
    if let Some(parent) = src_dir.parent() {
        let parent_readme: PathBuf = parent.join(README_FILENAME);
        if parent_readme.is_file()
            && let Ok(raw) = fs::read_to_string(&parent_readme)
        {
            let (parent_fm, _): (DocFrontmatter, &str) = split_frontmatter(&raw);
            if !parent_fm.locales.is_empty() {
                let matches_subdir: bool = parent_fm.locales.iter().any(|loc: &DocLocaleConfig| {
                    locale_dir_exists_as_subdir(src_dir, loc.get_dir())
                });
                if matches_subdir {
                    let merged_site: DocSiteFrontmatter = match (local_site, parent_fm.site) {
                        (Some(local), Some(parent_site)) => {
                            merge_site_frontmatter(local, parent_site)
                        }
                        (Some(local), None) => local,
                        (None, Some(parent_site)) => parent_site,
                        (None, None) => DocSiteFrontmatter::default(),
                    };
                    return Some(DocSiteConfig {
                        site: merged_site,
                        locales: parent_fm.locales,
                    });
                }
            } else if local_site.is_none()
                && let Some(parent_site) = parent_fm.site
            {
                return Some(DocSiteConfig {
                    site: parent_site,
                    locales: Vec::new(),
                });
            }
        }
    }
    local_site.map(|site: DocSiteFrontmatter| DocSiteConfig {
        site,
        locales: Vec::new(),
    })
}

/// Loads a single locale content directory using shared `DocSiteConfig` and active `DocLocaleConfig` metadata.
///
/// # Arguments
///
/// - `&Path` - Root Markdown source directory containing per-locale folders (e.g. `docs/`).
/// - `&DocSiteConfig` - Shared site configuration parsed from root `README.md`.
/// - `&DocLocaleConfig` - Active locale entry specifying `dir`, `prefix`, `lang`, and labels.
/// - `Option<&Path>` - Optional output directory excluded from scanning.
///
/// # Returns
///
/// - `io::Result<DocSite>` - Loaded, ordered, and metadata-annotated documentation site for this locale.
pub(crate) fn load_locale_site(
    src_dir: &Path,
    config_spec: &DocSiteConfig,
    locale: &DocLocaleConfig,
    exclude_dir: Option<&Path>,
) -> io::Result<DocSite> {
    let (rel_dir, is_root_dir): (PathBuf, bool) = validate_locale_rel_dir(locale.get_dir())?;
    let content_dir: PathBuf = if is_root_dir {
        src_dir.to_path_buf()
    } else {
        src_dir.join(&rel_dir)
    };
    if !content_dir.is_dir() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("{ERR_MISSING_LOCALE_DIR}: {}", content_dir.display()),
        ));
    }
    let canon_content: PathBuf =
        fs::canonicalize(&content_dir).unwrap_or_else(|_| content_dir.clone());
    let mut excluded_dirs: Vec<PathBuf> = Vec::new();
    if let Some(ex) = exclude_dir {
        excluded_dirs.push(fs::canonicalize(ex).unwrap_or_else(|_| ex.to_path_buf()));
    }
    for other in config_spec.get_locales().iter() {
        let Ok((other_rel, other_is_root)) = validate_locale_rel_dir(other.get_dir()) else {
            continue;
        };
        if other_is_root {
            continue;
        }
        let other_path: PathBuf = src_dir.join(other_rel);
        if other_path.is_dir() {
            let canon_other: PathBuf =
                fs::canonicalize(&other_path).unwrap_or_else(|_| other_path.clone());
            if canon_other != canon_content && canon_other.starts_with(&canon_content) {
                excluded_dirs.push(canon_other);
            }
        }
    }
    let title_override: Option<&str> = locale
        .try_get_title()
        .as_deref()
        .or_else(|| config_spec.get_site().try_get_title().as_deref());
    let mut site: DocSite =
        load_doc_site_excluding_dirs(&content_dir, title_override, excluded_dirs.as_slice())?;
    if let Some(desc) = locale
        .try_get_description()
        .as_deref()
        .or_else(|| config_spec.get_site().try_get_description().as_deref())
        && !desc.trim().is_empty()
    {
        site.tagline = desc.trim().to_string();
    }
    site.apply_locale_metadata(config_spec, Some(locale));
    Ok(site)
}

/// Recursively loads all `.md` files under `root_dir` into a sorted `DocSite`.
///
/// # Arguments
///
/// - `&Path` - Root Markdown or project directory.
///
/// # Returns
///
/// - `io::Result<DocSite>` - Loaded documentation site or I/O error.
pub(crate) fn load_doc_site(root_dir: &Path) -> io::Result<DocSite> {
    DocSite::load_with_options(root_dir, None)
}

/// Recursively loads all `.md` files under `root_dir` with optional site title override and smart directory filtering.
///
/// # Arguments
///
/// - `&Path` - Root Markdown or project directory.
/// - `Option<&str>` - Optional explicit site title overriding frontmatter and folder heuristics.
///
/// # Returns
///
/// - `io::Result<DocSite>` - Loaded documentation site or I/O error.
pub(crate) fn load_doc_site_with_options(
    root_dir: &Path,
    title_override: Option<&str>,
) -> io::Result<DocSite> {
    load_doc_site_excluding(root_dir, title_override, None)
}

/// Strips a case-insensitive `.md` suffix from a sidebar order entry without slicing inside UTF-8 code points.
///
/// # Arguments
///
/// - `&str` - Raw `sidebar_order` entry name.
///
/// # Returns
///
/// - `&str` - Entry name without trailing `.md` extension.
fn strip_md_suffix(entry: &str) -> &str {
    let trimmed: &str = entry.trim();
    let bytes: &[u8] = trimmed.as_bytes();
    let md_bytes: &[u8] = DOCS_EXT_MD.as_bytes();
    if bytes.len() > md_bytes.len()
        && bytes[bytes.len() - md_bytes.len()..].eq_ignore_ascii_case(md_bytes)
    {
        &trimmed[..bytes.len() - md_bytes.len()]
    } else {
        trimmed
    }
}

/// Recursively loads all `.md` files under `root_dir`, skipping `exclude_dir` when it sits inside `root_dir`.
///
/// # Arguments
///
/// - `&Path` - Root Markdown or project directory.
/// - `Option<&str>` - Optional explicit site title override.
/// - `Option<&Path>` - Optional output directory excluded from traversal.
///
/// # Returns
///
/// - `io::Result<DocSite>` - Loaded and section-ordered documentation site or I/O error.
pub(crate) fn load_doc_site_excluding(
    root_dir: &Path,
    title_override: Option<&str>,
    exclude_dir: Option<&Path>,
) -> io::Result<DocSite> {
    let excluded: Vec<PathBuf> = exclude_dir
        .map(|point_val: &Path| {
            vec![fs::canonicalize(point_val).unwrap_or_else(|_| point_val.to_path_buf())]
        })
        .unwrap_or_default();
    load_doc_site_excluding_dirs(root_dir, title_override, excluded.as_slice())
}

/// Recursively loads all `.md` files under `root_dir`, skipping every canonical directory in `exclude_dirs`.
///
/// # Arguments
///
/// - `&Path` - Root Markdown or project directory.
/// - `Option<&str>` - Optional explicit site title override.
/// - `&[PathBuf]` - Canonical directories excluded from traversal (output dir and sibling locales).
///
/// # Returns
///
/// - `io::Result<DocSite>` - Loaded and section-ordered documentation site or I/O error.
fn load_doc_site_excluding_dirs(
    root_dir: &Path,
    title_override: Option<&str>,
    exclude_dirs: &[PathBuf],
) -> io::Result<DocSite> {
    if !root_dir.exists() {
        return Err(Error::new(
            ErrorKind::NotFound,
            root_dir.display().to_string(),
        ));
    }
    let canonical_root: PathBuf =
        fs::canonicalize(root_dir).unwrap_or_else(|_| root_dir.to_path_buf());
    let mut visited: HashSet<PathBuf> = HashSet::new();
    let _: bool = visited.insert(canonical_root);
    let mut files: Vec<PathBuf> = Vec::new();
    collect_markdown_files(root_dir, exclude_dirs, 0, &mut visited, &mut files)?;
    files.sort();
    let mut pages: Vec<DocPage> = Vec::with_capacity(files.len());
    let mut explicit_orders: Vec<bool> = Vec::with_capacity(files.len());
    let mut seen_routes: BTreeSet<String> = BTreeSet::new();
    let mut detected_site_cfg: Option<DocSiteConfig> = None;
    let mut root_sidebar_ranks: HashMap<String, i32> = HashMap::new();
    let mut dir_sidebar_ranks: HashMap<(String, String), i32> = HashMap::new();
    let mut detected_title: Option<String> = None;
    let mut detected_tagline: Option<String> = None;
    for file_path in files.into_iter() {
        let raw: String = fs::read_to_string(&file_path)?;
        let rel: &Path = file_path.strip_prefix(root_dir).unwrap_or(&file_path);
        let stem_is_index: bool =
            rel.file_stem()
                .and_then(OsStr::to_str)
                .is_some_and(|label_str: &str| {
                    label_str.eq_ignore_ascii_case(README_STEM)
                        || label_str.eq_ignore_ascii_case(INDEX_STEM)
                });
        let (mut route, section): (String, String) = route_and_section_from_rel_path(rel);
        let (mut frontmatter, body): (DocFrontmatter, &str) = split_frontmatter(&raw);
        let has_explicit_order: bool = frontmatter.order.is_some()
            || frontmatter
                .dir
                .as_ref()
                .and_then(DocDirFrontmatter::get_order)
                .is_some();
        if stem_is_index && !frontmatter.sidebar_order.is_empty() {
            let parent_rel: String = rel
                .parent()
                .map(|palette_val: &Path| {
                    palette_val
                        .iter()
                        .map(|seg: &OsStr| slugify(&seg.to_string_lossy()))
                        .collect::<Vec<String>>()
                        .join("/")
                })
                .unwrap_or_default();
            for (rank_idx, entry_name) in frontmatter.sidebar_order.iter().enumerate() {
                let key: String = slugify(strip_md_suffix(entry_name));
                if key.is_empty() {
                    continue;
                }
                let rank_val: i32 = (rank_idx as i32) * 10 - 500;
                if parent_rel.is_empty() {
                    let _: Option<i32> = root_sidebar_ranks.insert(key, rank_val);
                } else {
                    let _: Option<i32> =
                        dir_sidebar_ranks.insert((parent_rel.clone(), key), rank_val);
                }
            }
        }
        if seen_routes.contains(&route) {
            let stem: String = file_path
                .file_stem()
                .map(|source_val: &OsStr| slugify(&source_val.to_string_lossy()))
                .filter(|text_value: &String| !text_value.is_empty())
                .unwrap_or_else(|| FALLBACK_SLUG_PREFIX.to_string());
            let last_seg: &str = route.rsplit('/').next().unwrap_or("");
            let base_route: String = if route == ROUTE_ROOT {
                format!("/{stem}")
            } else if last_seg == stem {
                route.clone()
            } else {
                format!("{route}-{stem}")
            };
            route = base_route.clone();
            let mut suffix: usize = 2;
            while seen_routes.contains(&route) {
                route = format!("{base_route}-{suffix}");
                suffix += 1;
            }
        }
        let _: bool = seen_routes.insert(route.clone());
        if route == ROUTE_ROOT {
            let fm_locales: Vec<DocLocaleConfig> = take(&mut frontmatter.locales);
            if let Some(site_cfg) = frontmatter.site.take() {
                if detected_title.is_none() {
                    detected_title = site_cfg.try_get_title().clone();
                }
                if detected_tagline.is_none() {
                    detected_tagline = site_cfg.try_get_description().clone();
                }
                detected_site_cfg = Some(DocSiteConfig {
                    site: site_cfg,
                    locales: fm_locales,
                });
            } else if !fm_locales.is_empty() {
                detected_site_cfg = Some(DocSiteConfig {
                    site: DocSiteFrontmatter::default(),
                    locales: fm_locales,
                });
            }
        }
        let rel_normalized: String = rel
            .components()
            .map(|char_item: path::Component<'_>| {
                char_item.as_os_str().to_string_lossy().into_owned()
            })
            .collect::<Vec<String>>()
            .join("/");
        let mut parsed_page: DocPage =
            parse_markdown_page_with_frontmatter(&route, &section, frontmatter, body);
        parsed_page.set_source_meta(rel_normalized, stem_is_index);
        pages.push(parsed_page);
        explicit_orders.push(has_explicit_order);
    }
    let mut dir_passwords: HashMap<String, String> = HashMap::new();
    for page in pages.iter() {
        if page.get_is_dir_index()
            && let Some(pw) = page.try_get_password().as_deref()
            && !pw.trim().is_empty()
        {
            let dir_key: String = page.directory_path();
            let _: Option<String> = dir_passwords.insert(dir_key, pw.trim().to_string());
        }
    }
    if !dir_passwords.is_empty() {
        for page in pages.iter_mut() {
            if page.try_get_password().is_some() {
                continue;
            }
            let dir_key: String = page.directory_path();
            let mut cur: &str = dir_key.as_str();
            loop {
                if let Some(pw) = dir_passwords.get(cur) {
                    page.set_inherited_password(pw.clone());
                    break;
                }
                if cur.is_empty() {
                    break;
                }
                match cur.rsplit_once('/') {
                    Some((parent, _)) => cur = parent,
                    None => cur = "",
                }
            }
        }
    }
    if !root_sidebar_ranks.is_empty() || !dir_sidebar_ranks.is_empty() {
        for (idx, page) in pages.iter_mut().enumerate() {
            if page.get_route() == ROUTE_ROOT || page.get_is_home() || explicit_orders[idx] {
                continue;
            }
            let computed_order: Option<i32> = {
                let trimmed: &str = page.get_route().trim_matches('/');
                let mut segs: Vec<&str> = trimmed.split('/').collect();
                let mut found: Option<i32> = None;
                if let Some(last) = segs.pop() {
                    let parent_key: String = segs.join("/");
                    if !parent_key.is_empty()
                        && let Some(&rank) = dir_sidebar_ranks.get(&(parent_key, last.to_string()))
                    {
                        found = Some(rank);
                    }
                }
                if found.is_none()
                    && let Some(first_seg) = trimmed.split('/').next()
                    && let Some(&rank) = root_sidebar_ranks.get(first_seg)
                {
                    let is_group_index: bool = !trimmed.contains('/');
                    found = Some(if is_group_index { rank } else { rank + 1 });
                }
                found
            };
            if let Some(new_order) = computed_order {
                page.order = new_order;
            }
        }
    }
    pages.sort_by(|alpha_val: &DocPage, blue_val: &DocPage| {
        let a_root_rank: i32 = alpha_val
            .get_route()
            .trim_matches('/')
            .split('/')
            .next()
            .and_then(|seg: &str| root_sidebar_ranks.get(seg).copied())
            .unwrap_or(i32::MAX);
        let b_root_rank: i32 = blue_val
            .get_route()
            .trim_matches('/')
            .split('/')
            .next()
            .and_then(|seg: &str| root_sidebar_ranks.get(seg).copied())
            .unwrap_or(i32::MAX);
        if alpha_val.get_route() == ROUTE_ROOT && blue_val.get_route() != ROUTE_ROOT {
            return Ordering::Less;
        }
        if blue_val.get_route() == ROUTE_ROOT && alpha_val.get_route() != ROUTE_ROOT {
            return Ordering::Greater;
        }
        a_root_rank
            .cmp(&b_root_rank)
            .then_with(|| {
                section_sort_rank(alpha_val.get_section())
                    .cmp(&section_sort_rank(blue_val.get_section()))
            })
            .then_with(|| alpha_val.get_section().cmp(blue_val.get_section()))
            .then_with(|| alpha_val.get_order().cmp(&blue_val.get_order()))
            .then_with(|| alpha_val.get_route().cmp(blue_val.get_route()))
    });
    let fallback_site_title: String = root_dir
        .file_name()
        .map(|scale_val: &OsStr| scale_val.to_string_lossy().into_owned())
        .filter(|raw: &String| {
            raw.chars().count() > 2
                && !raw.eq_ignore_ascii_case(GENERIC_DOCS_DIR)
                && !raw.eq_ignore_ascii_case(GENERIC_SRC_DIR)
                && raw != "."
                && raw != ".."
        })
        .map(|raw: String| format_section_label(&raw))
        .unwrap_or_else(|| DOCS_SITE_TITLE.to_string());
    let site_title: String = title_override
        .map(str::to_string)
        .or(detected_title)
        .unwrap_or(fallback_site_title);
    let site_tagline: String = detected_tagline.unwrap_or_else(|| DOCS_SITE_TAGLINE.to_string());
    let mut site: DocSite = DocSite::new(site_title, site_tagline, pages);
    if let Some(config_spec) = detected_site_cfg.as_ref() {
        site.apply_locale_metadata(config_spec, None);
    } else {
        site.release_marker = EUV_DOCS_RELEASE_MARKER.to_string();
    }
    Ok(site)
}

/// Returns the canonical sidebar and pagination ordering rank for a section label.
///
/// # Arguments
///
/// - `&str` - Section display label.
///
/// # Returns
///
/// - `u8` - Priority rank (`0` General, `1` Guide, `2` all other sections alphabetically).
pub(crate) fn section_sort_rank(section: &str) -> u8 {
    if section.eq_ignore_ascii_case(DEFAULT_SECTION) {
        0
    } else if section.eq_ignore_ascii_case(GUIDE_SECTION) {
        1
    } else {
        2
    }
}

/// Extracts optional YAML frontmatter delimited by column-0 `---` / `...` lines.
///
/// # Arguments
///
/// - `&str` - Full raw Markdown document.
///
/// # Returns
///
/// - `(DocFrontmatter, &str)` - Parsed frontmatter and remaining Markdown body slice.
fn split_frontmatter(raw: &str) -> (DocFrontmatter, &str) {
    let trimmed: &str = raw.trim_start_matches('\u{feff}');
    let Some(after_delim) = trimmed.strip_prefix(FRONTMATTER_DELIMITER) else {
        return (DocFrontmatter::default(), trimmed);
    };
    let after_spaces: &str = after_delim.trim_start_matches([' ', '\t']);
    let Some(rest) = after_spaces
        .strip_prefix("\r\n")
        .or_else(|| after_spaces.strip_prefix('\n'))
    else {
        return (DocFrontmatter::default(), trimmed);
    };
    let mut offset: usize = 0;
    for line in rest.split_inclusive('\n') {
        let clean: &str = line.trim_end_matches(['\r', '\n']);
        let closing: &str = clean.trim_end_matches([' ', '\t']);
        if closing == FRONTMATTER_DELIMITER || closing == FRONTMATTER_ALT_DELIMITER {
            let yaml_slice: &str = SafeSync::utf8_prefix(rest, offset);
            let body_slice: &str = rest.get(offset + line.len()..).unwrap_or_default();
            if yaml_slice.trim().is_empty() {
                return (DocFrontmatter::default(), body_slice);
            }
            let Ok(yaml_val) = from_str::<serde_yaml::Value>(yaml_slice) else {
                return (DocFrontmatter::default(), trimmed);
            };
            if !yaml_val.is_mapping() {
                return (DocFrontmatter::default(), trimmed);
            }
            let parsed: DocFrontmatter = from_str::<DocFrontmatter>(yaml_slice)
                .unwrap_or_else(|_| parse_frontmatter_fallback(&yaml_val));
            return (parsed, body_slice);
        }
        offset += line.len();
    }
    (DocFrontmatter::default(), trimmed)
}

/// Converts a scalar `serde_yaml::Value` (string, number, or bool) into `Option<String>`.
///
/// # Arguments
///
/// - `&serde_yaml::Value` - YAML value candidate.
///
/// # Returns
///
/// - `Option<String>` - String representation for scalar values, or `None` for null/collections.
fn yaml_scalar_to_string(val: &serde_yaml::Value) -> Option<String> {
    match val {
        serde_yaml::Value::String(text) => Some(text.clone()),
        serde_yaml::Value::Number(num) => Some(num.to_string()),
        serde_yaml::Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// Deserializes a YAML sequence of typed items per element, silently skipping malformed items.
///
/// # Arguments
///
/// - `&serde_yaml::Value` - YAML sequence value candidate.
///
/// # Returns
///
/// - `Vec<T>` - Successfully deserialized items in original order.
fn yaml_vec_lossy<T>(val: &serde_yaml::Value) -> Vec<T>
where
    T: for<'de> Deserialize<'de>,
{
    let serde_yaml::Value::Sequence(items) = val else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item: &serde_yaml::Value| serde_yaml::from_value::<T>(item.clone()).ok())
        .collect()
}

/// Looks up a string key inside a `serde_yaml::Value::Mapping`.
///
/// # Arguments
///
/// - `&'a serde_yaml::Value` - YAML mapping value.
/// - `&str` - Mapping key name.
///
/// # Returns
///
/// - `Option<&'a serde_yaml::Value>` - Associated value reference when present.
fn yaml_map_get<'a>(val: &'a serde_yaml::Value, key: &str) -> Option<&'a serde_yaml::Value> {
    let serde_yaml::Value::Mapping(map) = val else {
        return None;
    };
    map.get(serde_yaml::Value::String(key.to_string()))
}

/// Extracts `DocSiteFrontmatter` from a YAML mapping with per-field fault tolerance.
///
/// # Arguments
///
/// - `&serde_yaml::Value` - YAML `site:` mapping value.
///
/// # Returns
///
/// - `Option<DocSiteFrontmatter>` - Extracted site frontmatter when the input is a YAML mapping.
fn parse_site_frontmatter_fallback(val: &serde_yaml::Value) -> Option<DocSiteFrontmatter> {
    if let Ok(parsed) = serde_yaml::from_value::<DocSiteFrontmatter>(val.clone()) {
        return Some(parsed);
    }
    if !val.is_mapping() {
        return None;
    }
    Some(DocSiteFrontmatter {
        title: yaml_map_get(val, FM_KEY_TITLE).and_then(yaml_scalar_to_string),
        description: yaml_map_get(val, FM_KEY_DESCRIPTION).and_then(yaml_scalar_to_string),
        logo: yaml_map_get(val, FM_KEY_LOGO).and_then(yaml_scalar_to_string),
        url: yaml_map_get(val, FM_KEY_URL).and_then(yaml_scalar_to_string),
        footer: yaml_map_get(val, FM_KEY_FOOTER).and_then(yaml_scalar_to_string),
        footer_link: yaml_map_get(val, FM_KEY_FOOTER_LINK).and_then(yaml_scalar_to_string),
        footer_items: yaml_map_get(val, FM_KEY_FOOTER_ITEMS)
            .map(yaml_vec_lossy::<DocFooterItem>)
            .unwrap_or_default(),
    })
}

/// Fallback frontmatter extractor used when one or more YAML fields fail strict deserialization, preserving all 22 `DocFrontmatter` fields independently from the parsed YAML mapping.
///
/// # Arguments
///
/// - `&serde_yaml::Value` - Parsed YAML mapping value.
///
/// # Returns
///
/// - `DocFrontmatter` - Best-effort parsed frontmatter retaining all valid fields.
fn parse_frontmatter_fallback(yaml_val: &serde_yaml::Value) -> DocFrontmatter {
    let mut fm: DocFrontmatter = DocFrontmatter::default();
    if !yaml_val.is_mapping() {
        return fm;
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_TITLE).and_then(yaml_scalar_to_string) {
        fm.title = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_ORDER)
        && let Ok(parsed) = serde_yaml::from_value::<i32>(val.clone())
    {
        fm.order = Some(parsed);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_TAGLINE).and_then(yaml_scalar_to_string) {
        fm.tagline = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_DESCRIPTION).and_then(yaml_scalar_to_string) {
        fm.description = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_SECTION).and_then(yaml_scalar_to_string) {
        fm.section = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_UPDATED).and_then(yaml_scalar_to_string) {
        fm.updated = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_DATE).and_then(yaml_scalar_to_string) {
        fm.date = Some(val);
    }
    if let Some(cat) = yaml_map_get(yaml_val, FM_KEY_CATEGORY) {
        match cat {
            serde_yaml::Value::Sequence(items) => {
                for item in items.iter() {
                    if let Some(text) = yaml_scalar_to_string(item) {
                        fm.category.push(text);
                    }
                }
            }
            other => {
                if let Some(text) = yaml_scalar_to_string(other) {
                    fm.category.push(text);
                }
            }
        }
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_INDEX).and_then(serde_yaml::Value::as_bool) {
        fm.index = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_EXPANDED).and_then(serde_yaml::Value::as_bool)
    {
        fm.expanded = Some(val);
    }
    if let Some(dir_val) = yaml_map_get(yaml_val, FM_KEY_DIR) {
        if let Ok(parsed) = serde_yaml::from_value::<DocDirFrontmatter>(dir_val.clone()) {
            fm.dir = Some(parsed);
        } else if dir_val.is_mapping() {
            let mut dir_fm: DocDirFrontmatter = DocDirFrontmatter::default();
            if let Some(ord) = yaml_map_get(dir_val, FM_KEY_ORDER)
                && let Ok(parsed) = serde_yaml::from_value::<i32>(ord.clone())
            {
                dir_fm.order = Some(parsed);
            }
            if let Some(text) = yaml_map_get(dir_val, FM_KEY_TEXT).and_then(yaml_scalar_to_string) {
                dir_fm.text = Some(text);
            }
            if let Some(link) =
                yaml_map_get(dir_val, FM_KEY_LINK).and_then(serde_yaml::Value::as_bool)
            {
                dir_fm.link = Some(link);
            }
            if let Some(coll) =
                yaml_map_get(dir_val, FM_KEY_COLLAPSIBLE).and_then(serde_yaml::Value::as_bool)
            {
                dir_fm.collapsible = Some(coll);
            }
            fm.dir = Some(dir_fm);
        }
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_PASSWORD).and_then(yaml_scalar_to_string) {
        fm.password = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_HEAD)
        && let Ok(parsed) = serde_yaml::from_value::<Value>(val.clone())
    {
        fm.head = parsed;
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_HOME).and_then(serde_yaml::Value::as_bool) {
        fm.home = val;
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_HERO_TEXT_CAMEL)
        .or_else(|| yaml_map_get(yaml_val, FM_KEY_HERO_TEXT_SNAKE))
        .and_then(yaml_scalar_to_string)
    {
        fm.hero_text = Some(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_ACTIONS) {
        fm.actions = yaml_vec_lossy::<DocHomeAction>(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_STATS) {
        fm.stats = yaml_vec_lossy::<DocHomeStat>(val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_FEATURES) {
        fm.features = yaml_vec_lossy::<DocHomeFeature>(val);
    }
    if let Some(serde_yaml::Value::Sequence(items)) = yaml_map_get(yaml_val, FM_KEY_SIDEBAR_ORDER) {
        for item in items.iter() {
            if let Some(text) = yaml_scalar_to_string(item) {
                fm.sidebar_order.push(text);
            }
        }
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_SIDEBAR).and_then(serde_yaml::Value::as_bool) {
        fm.sidebar = Some(val);
    }
    if let Some(site_val) = yaml_map_get(yaml_val, FM_KEY_SITE) {
        fm.site = parse_site_frontmatter_fallback(site_val);
    }
    if let Some(val) = yaml_map_get(yaml_val, FM_KEY_LOCALES) {
        fm.locales = yaml_vec_lossy::<DocLocaleConfig>(val);
    }
    fm
}

/// Converts a `pulldown_cmark::HeadingLevel` into its `u8` depth (`1..=6`).
///
/// # Arguments
///
/// - `HeadingLevel` - Heading level enum.
///
/// # Returns
///
/// - `u8` - Numeric heading depth.
pub(crate) fn heading_level_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Appends a lowercase Unicode-safe URL anchor slug for `input` directly into `out`.
///
/// # Arguments
///
/// - `&mut String` - Destination slug buffer.
/// - `&str` - Heading text or path segment.
fn push_slugified(out: &mut String, input: &str) {
    let start_len: usize = out.len();
    let mut prev_dash: bool = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            prev_dash = false;
        } else if !prev_dash && out.len() > start_len {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.len() > start_len && out.ends_with('-') {
        let _: Option<char> = out.pop();
    }
}

/// Produces a lowercase Unicode-safe URL anchor slug from heading text or path segments.
///
/// # Arguments
///
/// - `&str` - Heading text or path segment.
///
/// # Returns
///
/// - `String` - Hyphenated URL slug.
pub(crate) fn slugify(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len());
    push_slugified(&mut out, input);
    out
}

/// Ensures every heading anchor slug within a single page is unique (`slug`, `slug-2`, ...).
///
/// # Arguments
///
/// - `String` - Candidate slug string.
/// - `&mut BTreeMap<String, usize>` - Per-page occurrence map.
///
/// # Returns
///
/// - `String` - Unique anchor slug.
pub(crate) fn deduplicate_slug(raw_slug: String, seen: &mut BTreeMap<String, usize>) -> String {
    let base: String = if raw_slug.is_empty() {
        FALLBACK_SLUG_PREFIX.to_string()
    } else {
        raw_slug
    };
    if !seen.contains_key(&base) {
        let _: Option<usize> = seen.insert(base.clone(), 1);
        return base;
    }
    let mut count: usize = seen.get(&base).copied().unwrap_or(1);
    loop {
        count += 1;
        let candidate: String = format!("{base}-{count}");
        if !seen.contains_key(&candidate) {
            let _: Option<usize> = seen.insert(base, count);
            let _: Option<usize> = seen.insert(candidate.clone(), 1);
            return candidate;
        }
    }
}

/// Returns `true` when directory `name` should be skipped at scan depth `depth`.
///
/// # Arguments
///
/// - `&str` - Directory base name.
/// - `usize` - Depth beneath the scan root (`0` for direct children of root).
///
/// # Returns
///
/// - `bool` - Whether traversal should skip this directory.
fn should_skip_dir_at_depth(name: &str, depth: usize) -> bool {
    if name.starts_with('.')
        || ALWAYS_IGNORED_SCAN_DIRS
            .iter()
            .any(|ignored: &&str| name.eq_ignore_ascii_case(ignored))
    {
        return true;
    }
    depth == 0
        && ROOT_IGNORED_BUILD_DIRS
            .iter()
            .any(|ignored: &&str| name.eq_ignore_ascii_case(ignored))
}

/// Recursively collects `.md` file paths beneath `dir`, preventing symlink cycles and skipping hidden files, broken symlinks, root build artifacts, and `exclude_dirs`.
///
/// # Arguments
///
/// - `&Path` - Directory to walk.
/// - `&[PathBuf]` - Canonical directories excluded from traversal.
/// - `usize` - Current directory nesting depth relative to scan root.
/// - `&mut HashSet<PathBuf>` - Canonicalized directories already visited during this traversal.
/// - `&mut Vec<PathBuf>` - Output path accumulator.
///
/// # Returns
///
/// - `io::Result<()>` - Traversal result.
fn collect_markdown_files(
    dir: &Path,
    exclude_dirs: &[PathBuf],
    depth: usize,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry_val: DirEntry = entry?;
        let path: PathBuf = entry_val.path();
        let file_name: OsString = entry_val.file_name();
        let name: Cow<'_, str> = file_name.to_string_lossy();
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            if should_skip_dir_at_depth(&name, depth) {
                continue;
            }
            let Ok(candidate) = fs::canonicalize(&path) else {
                continue;
            };
            if exclude_dirs
                .iter()
                .any(|excluded: &PathBuf| candidate == *excluded || candidate.starts_with(excluded))
            {
                continue;
            }
            if !visited.insert(candidate) {
                continue;
            }
            collect_markdown_files(&path, exclude_dirs, depth + 1, visited, out)?;
        } else if meta.is_file()
            && !name.starts_with('.')
            && path
                .extension()
                .and_then(|source_val: &OsStr| source_val.to_str())
                .is_some_and(|ext: &str| ext.eq_ignore_ascii_case(MARKDOWN_EXT))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// Returns `true` when directory `name` is an ignored build, cache, or hidden metadata directory.
///
/// # Arguments
///
/// - `&str` - Directory base name.
///
/// # Returns
///
/// - `bool` - Whether traversal should skip this directory.
pub(crate) fn should_skip_dir(name: &str) -> bool {
    name.starts_with('.')
        || IGNORED_SCAN_DIRS
            .iter()
            .any(|ignored: &&str| name.eq_ignore_ascii_case(ignored))
}

/// Appends a single `/` plus slugified (or ASCII-lowercased fallback) route segment into `out`.
///
/// # Arguments
///
/// - `&mut String` - Destination route buffer.
/// - `&str` - Raw directory name or file stem segment.
fn push_route_segment(out: &mut String, seg: &str) {
    out.push('/');
    let start_len: usize = out.len();
    push_slugified(out, seg);
    if out.len() == start_len {
        for ch in seg.chars() {
            out.push(ch.to_ascii_lowercase());
        }
    }
}

/// Derives canonical route and formatted section label from a relative Markdown path.
///
/// # Arguments
///
/// - `&Path` - Relative path inside the docs root directory.
///
/// # Returns
///
/// - `(String, String)` - Canonical route path and section label.
fn route_and_section_from_rel_path(rel: &Path) -> (String, String) {
    let mut comps: Peekable<Components<'_>> = rel.components().peekable();
    let Some(first_comp) = comps.next() else {
        return (ROUTE_ROOT.to_string(), DEFAULT_SECTION.to_string());
    };
    let mut route: String = String::with_capacity(rel.as_os_str().len() + 1);
    let section: String = if comps.peek().is_some() {
        let first_cow: Cow<'_, str> = first_comp.as_os_str().to_string_lossy();
        let sec: String = format_section_label(&first_cow);
        push_route_segment(&mut route, &first_cow);
        while let Some(comp) = comps.next() {
            if comps.peek().is_some() {
                let seg_cow: Cow<'_, str> = comp.as_os_str().to_string_lossy();
                push_route_segment(&mut route, &seg_cow);
            }
        }
        sec
    } else {
        DEFAULT_SECTION.to_string()
    };
    let stem_cow: Cow<'_, str> = rel
        .file_stem()
        .map(OsStr::to_string_lossy)
        .unwrap_or(Cow::Borrowed(""));
    if !stem_cow.eq_ignore_ascii_case(README_STEM) && !stem_cow.eq_ignore_ascii_case(INDEX_STEM) {
        push_route_segment(&mut route, &stem_cow);
    }
    if route.is_empty() {
        route.push_str(ROUTE_ROOT);
    }
    (route, section)
}

/// Formats a directory or filename slug into a readable Title-Case label.
///
/// # Arguments
///
/// - `&str` - Raw path segment or filename stem.
///
/// # Returns
///
/// - `String` - Formatted display label.
fn format_section_label(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    for part in raw.split(['-', '_']) {
        let trimmed: &str = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut chars: Chars<'_> = trimmed.chars();
        if let Some(first) = chars.next() {
            if !out.is_empty() {
                out.push(' ');
            }
            for up in first.to_uppercase() {
                out.push(up);
            }
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        out.push_str(DEFAULT_SECTION);
    }
    out
}

/// Derives a human-readable fallback page title from a canonical route string.
///
/// # Arguments
///
/// - `&str` - Canonical route path.
///
/// # Returns
///
/// - `String` - Display title fallback.
fn title_from_route(route: &str) -> String {
    let trimmed: &str = route.trim_matches('/');
    if trimmed.is_empty() {
        return DEFAULT_DOC_TITLE.to_string();
    }
    trimmed
        .rsplit('/')
        .next()
        .map(format_section_label)
        .unwrap_or_else(|| DEFAULT_DOC_TITLE.to_string())
}
