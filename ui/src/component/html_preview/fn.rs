use super::*;

/// Returns whether `tag` is an HTML5 void element that cannot have children or a closing tag.
///
/// # Arguments
///
/// - `&str` - Lowercase HTML tag name.
///
/// # Returns
///
/// - `bool` - `true` for HTML5 void elements (`br`, `hr`, `img`, `input`, `meta`, `link`, etc.).
fn is_html_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | HTML_TAG_INPUT
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Returns whether `tag` is a raw-text element whose inner content is not parsed as nested markup.
///
/// # Arguments
///
/// - `&str` - Lowercase HTML tag name.
///
/// # Returns
///
/// - `bool` - `true` for `script`, `style`, `noscript`, and `title`.
fn is_html_raw_text_tag(tag: &str) -> bool {
    matches!(tag, "script" | "style" | "noscript" | "title")
}

/// Returns whether `tag` is rendered as a block-level container rather than inline text flow.
///
/// # Arguments
///
/// - `&str` - Lowercase HTML tag name.
///
/// # Returns
///
/// - `bool` - `true` for block HTML5 tags.
fn is_html_block_tag(tag: &str) -> bool {
    matches!(
        tag,
        HTML_TAG_HTML
            | HTML_TAG_BODY
            | "div"
            | "section"
            | "article"
            | "header"
            | "footer"
            | "main"
            | "nav"
            | "aside"
            | HTML_TAG_FIGURE
            | HTML_TAG_FIGCAPTION
            | HTML_TAG_DETAILS
            | HTML_TAG_SUMMARY
            | "dl"
            | "dt"
            | "dd"
            | HTML_TAG_PROGRESS
            | HTML_TAG_METER
            | "form"
            | "p"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ul"
            | "ol"
            | "li"
            | HTML_TAG_BLOCKQUOTE
            | "pre"
            | "hr"
            | "table"
            | "thead"
            | HTML_TAG_TBODY
            | HTML_TAG_TFOOT
            | "tr"
            | "th"
            | "td"
    )
}

/// Decodes named, decimal (`&#39;`), and hexadecimal (`&#x1F680;`) HTML character entities safely.
///
/// # Arguments
///
/// - `&str` - Raw HTML text or attribute slice.
///
/// # Returns
///
/// - `String` - Decoded UTF-8 string with malformed entities preserved literally.
pub(crate) fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let bytes: &[u8] = input.as_bytes();
    let len: usize = bytes.len();
    let mut out: String = String::with_capacity(len);
    let mut idx: usize = 0;
    while idx < len {
        if bytes[idx] == HTML_BYTE_AMPERSAND {
            let mut semi: usize = idx + 1;
            let limit: usize = (idx + 14).min(len);
            while semi < limit
                && bytes[semi] != HTML_BYTE_SEMICOLON
                && bytes[semi] != HTML_BYTE_AMPERSAND
            {
                semi += 1;
            }
            if semi < limit && bytes[semi] == HTML_BYTE_SEMICOLON {
                let entity: &str = &input[(idx + 1)..semi];
                if let Some(decoded) = decode_single_html_entity(entity) {
                    out.push_str(decoded.as_str());
                    idx = semi + 1;
                    continue;
                }
            }
            out.push('&');
            idx += 1;
        } else {
            let start: usize = idx;
            while idx < len && bytes[idx] != HTML_BYTE_AMPERSAND {
                idx += 1;
            }
            out.push_str(&input[start..idx]);
        }
    }
    out
}

/// Decodes a single entity body located between `&` and `;`.
///
/// # Arguments
///
/// - `&str` - Entity body without leading `&` or trailing `;`.
///
/// # Returns
///
/// - `Option<String>` - Decoded character sequence, or `None` when unrecognized/invalid.
fn decode_single_html_entity(entity: &str) -> Option<String> {
    if let Some(rest) = entity.strip_prefix('#') {
        let code: u32 = if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X'))
        {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            rest.parse::<u32>().ok()?
        };
        if code == 0 {
            return None;
        }
        let ch: char = char::from_u32(code)?;
        return Some(ch.to_string());
    }
    let mapped: &str = match entity {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => " ",
        "copy" => "\u{00A9}",
        "reg" => "\u{00AE}",
        "trade" => "\u{2122}",
        "mdash" => "\u{2014}",
        "ndash" => "\u{2013}",
        "hellip" => "\u{2026}",
        "rarr" => "\u{2192}",
        "larr" => "\u{2190}",
        "bull" => HTML_BULLET_CHAR,
        "middot" => "\u{00B7}",
        "times" => "\u{00D7}",
        "deg" => "\u{00B0}",
        "plusmn" => "\u{00B1}",
        "laquo" => "\u{00AB}",
        "raquo" => "\u{00BB}",
        _ => return None,
    };
    Some(mapped.to_string())
}

/// Finds the byte index of the case-insensitive closing tag `</tag>` starting from `from`.
///
/// # Arguments
///
/// - `&str` - Full HTML source string.
/// - `usize` - Starting byte offset.
/// - `&str` - Lowercase tag name to match.
///
/// # Returns
///
/// - `Option<(usize, usize)>` - `(content_end, after_close_tag)` byte indices if found.
fn find_raw_close_tag(html: &str, from: usize, tag: &str) -> Option<(usize, usize)> {
    let bytes: &[u8] = html.as_bytes();
    let tag_bytes: &[u8] = tag.as_bytes();
    let len: usize = bytes.len();
    let mut idx: usize = from;
    while idx + 2 + tag_bytes.len() <= len {
        if bytes[idx] == HTML_BYTE_LT && bytes[idx + 1] == HTML_BYTE_SLASH {
            let name_start: usize = idx + 2;
            let name_end: usize = name_start + tag_bytes.len();
            if bytes[name_start..name_end].eq_ignore_ascii_case(tag_bytes) {
                let mut close_idx: usize = name_end;
                while close_idx < len && bytes[close_idx].is_ascii_whitespace() {
                    close_idx += 1;
                }
                if close_idx < len && bytes[close_idx] == HTML_BYTE_GT {
                    return Some((idx, close_idx + 1));
                }
            }
        }
        idx += 1;
    }
    None
}

/// Tokenizes an HTML5 snippet tolerantly into start tags, end tags, and decoded text runs.
///
/// # Arguments
///
/// - `&str` - Raw HTML5 source string.
/// - `&mut Vec<String>` - Output buffer receiving raw CSS blocks extracted from `<style>` tags.
///
/// # Returns
///
/// - `Vec<HtmlToken>` - Ordered token stream with comments, declarations, and raw script/style/head text stripped.
fn tokenize_html(html: &str, style_blocks: &mut Vec<String>) -> Vec<HtmlToken> {
    let bytes: &[u8] = html.as_bytes();
    let len: usize = bytes.len();
    let mut tokens: Vec<HtmlToken> = Vec::new();
    let mut idx: usize = 0;
    while idx < len {
        if bytes[idx] != HTML_BYTE_LT {
            let start: usize = idx;
            while idx < len && bytes[idx] != HTML_BYTE_LT {
                idx += 1;
            }
            let decoded: String = decode_html_entities(&html[start..idx]);
            if !decoded.is_empty() {
                tokens.push(HtmlToken::Text(decoded));
            }
            continue;
        }
        if idx + 3 < len && &bytes[idx..(idx + 4)] == HTML_COMMENT_PREFIX {
            let search_start: usize = idx + 4;
            if let Some(rel) = html[search_start..].find("-->") {
                idx = search_start + rel + 3;
            } else {
                idx = len;
            }
            continue;
        }
        if idx + 1 < len
            && (bytes[idx + 1] == HTML_BYTE_BANG || bytes[idx + 1] == HTML_BYTE_QUESTION)
        {
            if let Some(rel) = html[(idx + 1)..].find('>') {
                idx = idx + 1 + rel + 1;
            } else {
                idx = len;
            }
            continue;
        }
        if idx + 1 < len && bytes[idx + 1] == HTML_BYTE_SLASH {
            let mut pos: usize = idx + 2;
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            let name_start: usize = pos;
            while pos < len
                && (bytes[pos].is_ascii_alphanumeric()
                    || bytes[pos] == HTML_BYTE_DASH
                    || bytes[pos] == HTML_BYTE_UNDERSCORE)
            {
                pos += 1;
            }
            let name: String = html[name_start..pos].to_ascii_lowercase();
            while pos < len && bytes[pos] != HTML_BYTE_GT {
                pos += 1;
            }
            idx = if pos < len { pos + 1 } else { len };
            if !name.is_empty() {
                tokens.push(HtmlToken::EndTag(name));
            }
            continue;
        }
        if idx + 1 < len && bytes[idx + 1].is_ascii_alphabetic() {
            let name_start: usize = idx + 1;
            let mut pos: usize = name_start;
            while pos < len
                && (bytes[pos].is_ascii_alphanumeric()
                    || bytes[pos] == HTML_BYTE_DASH
                    || bytes[pos] == HTML_BYTE_UNDERSCORE
                    || bytes[pos] == HTML_BYTE_COLON)
            {
                pos += 1;
            }
            let name: String = html[name_start..pos].to_ascii_lowercase();
            let (attrs, self_closing, next_idx): (Vec<(String, String)>, bool, usize) =
                parse_html_tag_attrs(html, pos);
            idx = next_idx;
            if is_html_raw_text_tag(name.as_str()) {
                if !self_closing {
                    if let Some((raw_end, after_end)) = find_raw_close_tag(html, idx, name.as_str())
                    {
                        if name == HTML_TAG_STYLE && style_blocks.len() < 16 {
                            style_blocks.push(html[idx..raw_end].to_string());
                        }
                        idx = after_end;
                    } else {
                        if name == HTML_TAG_STYLE && style_blocks.len() < 16 {
                            style_blocks.push(html[idx..len].to_string());
                        }
                        idx = len;
                    }
                }
                continue;
            }
            tokens.push(HtmlToken::StartTag {
                name,
                attrs,
                self_closing,
            });
            continue;
        }
        tokens.push(HtmlToken::Text("<".to_string()));
        idx += 1;
    }
    tokens
}

/// Parses HTML tag attributes from immediately after the tag name up to the closing `>` or `/>`.
///
/// # Arguments
///
/// - `&str` - Full HTML source string.
/// - `usize` - Starting byte offset after the tag name.
///
/// # Returns
///
/// - `(Vec<(String, String)>, bool, usize)` - Parsed `(attrs, self_closing, next_byte_index)`.
fn parse_html_tag_attrs(html: &str, from: usize) -> (Vec<(String, String)>, bool, usize) {
    let bytes: &[u8] = html.as_bytes();
    let len: usize = bytes.len();
    let mut attrs: Vec<(String, String)> = Vec::new();
    let mut self_closing: bool = false;
    let mut pos: usize = from;
    while pos < len {
        while pos < len && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= len {
            break;
        }
        if bytes[pos] == HTML_BYTE_GT {
            pos += 1;
            break;
        }
        if bytes[pos] == HTML_BYTE_SLASH {
            if pos + 1 < len && bytes[pos + 1] == HTML_BYTE_GT {
                self_closing = true;
                pos += 2;
                break;
            }
            pos += 1;
            continue;
        }
        let key_start: usize = pos;
        while pos < len
            && !bytes[pos].is_ascii_whitespace()
            && bytes[pos] != HTML_BYTE_EQUALS
            && bytes[pos] != HTML_BYTE_GT
            && bytes[pos] != HTML_BYTE_SLASH
        {
            pos += 1;
        }
        if pos == key_start {
            pos += 1;
            continue;
        }
        let key: String = html[key_start..pos].to_ascii_lowercase();
        while pos < len && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let value: String = if pos < len && bytes[pos] == HTML_BYTE_EQUALS {
            pos += 1;
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos < len && (bytes[pos] == HTML_BYTE_QUOTE || bytes[pos] == HTML_BYTE_APOSTROPHE) {
                let quote: u8 = bytes[pos];
                pos += 1;
                let val_start: usize = pos;
                while pos < len && bytes[pos] != quote {
                    pos += 1;
                }
                let raw_val: &str = &html[val_start..pos];
                if pos < len && bytes[pos] == quote {
                    pos += 1;
                }
                decode_html_entities(raw_val)
            } else {
                let val_start: usize = pos;
                while pos < len
                    && !bytes[pos].is_ascii_whitespace()
                    && bytes[pos] != HTML_BYTE_GT
                    && !(bytes[pos] == HTML_BYTE_SLASH
                        && pos + 1 < len
                        && bytes[pos + 1] == HTML_BYTE_GT)
                {
                    pos += 1;
                }
                decode_html_entities(&html[val_start..pos])
            }
        } else {
            String::new()
        };
        if attrs.len() < 32 {
            attrs.push((key, value));
        }
    }
    (attrs, self_closing, pos)
}

/// Parses raw HTML5 text into a depth-bounded tolerant `HtmlPreviewDocument` with embedded `<style>` rules.
///
/// # Arguments
///
/// - `&str` - Raw HTML5 source string.
///
/// # Returns
///
/// - `HtmlPreviewDocument` - Parsed DOM forest and extracted stylesheet rules.
pub(crate) fn parse_html_document(html: &str) -> HtmlPreviewDocument {
    let mut style_blocks: Vec<String> = Vec::new();
    let tokens: Vec<HtmlToken> = tokenize_html(html, &mut style_blocks);
    let mut style_rules: Vec<HtmlStyleRule> = Vec::new();
    for css_block in style_blocks.iter() {
        parse_css_stylesheet(css_block.as_str(), &mut style_rules);
    }
    let mut root_nodes: Vec<HtmlNode> = Vec::new();
    let mut stack: Vec<HtmlElement> = Vec::new();
    let mut head_depth: usize = 0;
    for token in tokens.into_iter() {
        match token {
            HtmlToken::StartTag {
                name,
                attrs,
                self_closing,
            } => {
                if name == HTML_TAG_HEAD {
                    if !self_closing {
                        head_depth += 1;
                    }
                    continue;
                }
                if head_depth > 0 {
                    continue;
                }
                let is_void: bool = self_closing || is_html_void_tag(name.as_str());
                let elem: HtmlElement = HtmlElement {
                    tag: name,
                    attrs,
                    children: Vec::new(),
                };
                if is_void {
                    push_html_node(&mut root_nodes, &mut stack, HtmlNode::Element(elem));
                } else if stack.len() < HTML_PREVIEW_MAX_DEPTH {
                    stack.push(elem);
                }
            }
            HtmlToken::EndTag(name) => {
                if name == HTML_TAG_HEAD {
                    head_depth = head_depth.saturating_sub(1);
                    continue;
                }
                if head_depth > 0 {
                    continue;
                }
                let mut match_pos: Option<usize> = None;
                for rev_idx in (0..stack.len()).rev() {
                    if stack[rev_idx].tag == name {
                        match_pos = Some(rev_idx);
                        break;
                    }
                }
                if let Some(target_idx) = match_pos {
                    while stack.len() > target_idx {
                        if let Some(popped) = stack.pop() {
                            push_html_node(&mut root_nodes, &mut stack, HtmlNode::Element(popped));
                        }
                    }
                }
            }
            HtmlToken::Text(text) => {
                if head_depth > 0 {
                    continue;
                }
                push_html_node(&mut root_nodes, &mut stack, HtmlNode::Text(text));
            }
        }
    }
    while let Some(popped) = stack.pop() {
        push_html_node(&mut root_nodes, &mut stack, HtmlNode::Element(popped));
    }
    HtmlPreviewDocument {
        nodes: root_nodes,
        style_rules,
    }
}

/// Appends `node` to the top open element on `stack`, or to `root_nodes` when the stack is empty.
///
/// # Arguments
///
/// - `&mut Vec<HtmlNode>` - Root node list.
/// - `&mut [HtmlElement]` - Active open element stack.
/// - `HtmlNode` - Node to attach.
fn push_html_node(root_nodes: &mut Vec<HtmlNode>, stack: &mut [HtmlElement], node: HtmlNode) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else {
        root_nodes.push(node);
    }
}

/// Strips `/* ... */` comments and extracts simple selector rules from a `<style>` CSS sheet.
///
/// # Arguments
///
/// - `&str` - Raw CSS stylesheet text.
/// - `&mut Vec<HtmlStyleRule>` - Destination rule list bounded by `HTML_PREVIEW_MAX_STYLE_RULES`.
fn parse_css_stylesheet(css: &str, out: &mut Vec<HtmlStyleRule>) {
    let cleaned: Cow<'_, str> = strip_css_comments(css);
    let cleaned_ref: &str = cleaned.as_ref();
    let bytes: &[u8] = cleaned_ref.as_bytes();
    let len: usize = bytes.len();
    let mut idx: usize = 0;
    while idx < len && out.len() < HTML_PREVIEW_MAX_STYLE_RULES {
        let sel_start: usize = idx;
        while idx < len && bytes[idx] != HTML_BYTE_OPEN_BRACE && bytes[idx] != HTML_BYTE_CLOSE_BRACE
        {
            idx += 1;
        }
        if idx >= len {
            break;
        }
        if bytes[idx] == HTML_BYTE_CLOSE_BRACE {
            idx += 1;
            continue;
        }
        let raw_selector: &str = cleaned_ref[sel_start..idx].trim();
        idx += 1;
        let body_start: usize = idx;
        let mut brace_depth: usize = 1;
        while idx < len && brace_depth > 0 {
            if bytes[idx] == HTML_BYTE_OPEN_BRACE {
                brace_depth += 1;
            } else if bytes[idx] == HTML_BYTE_CLOSE_BRACE {
                brace_depth -= 1;
            }
            idx += 1;
        }
        let body_end: usize = if brace_depth == 0 { idx - 1 } else { idx };
        if raw_selector.starts_with('@') || raw_selector.is_empty() {
            continue;
        }
        let props: HtmlCssProps = parse_css_declarations(&cleaned_ref[body_start..body_end]);
        for part in raw_selector.split(',') {
            if out.len() >= HTML_PREVIEW_MAX_STYLE_RULES {
                break;
            }
            let sel: String = part.trim().to_ascii_lowercase();
            if !sel.is_empty() {
                out.push(HtmlStyleRule {
                    selector: sel,
                    props,
                });
            }
        }
    }
}

/// Removes `/* ... */` block comments from CSS source text with a zero-alloc fast path.
///
/// # Arguments
///
/// - `&str` - Raw CSS text.
///
/// # Returns
///
/// - `Cow<'_, str>` - Borrowed original slice when no comments exist, or stripped text.
fn strip_css_comments(css: &str) -> Cow<'_, str> {
    if !css.contains("/*") {
        return Cow::Borrowed(css);
    }
    let bytes: &[u8] = css.as_bytes();
    let len: usize = bytes.len();
    let mut out: String = String::with_capacity(len);
    let mut idx: usize = 0;
    while idx < len {
        if idx + 1 < len && bytes[idx] == HTML_BYTE_SLASH && bytes[idx + 1] == HTML_BYTE_STAR {
            idx += 2;
            while idx + 1 < len
                && !(bytes[idx] == HTML_BYTE_STAR && bytes[idx + 1] == HTML_BYTE_SLASH)
            {
                idx += 1;
            }
            idx = if idx + 1 < len { idx + 2 } else { len };
        } else {
            let start: usize = idx;
            while idx < len
                && !(idx + 1 < len
                    && bytes[idx] == HTML_BYTE_SLASH
                    && bytes[idx + 1] == HTML_BYTE_STAR)
            {
                idx += 1;
            }
            out.push_str(&css[start..idx]);
        }
    }
    Cow::Owned(out)
}

/// Checks whether a simple lowercase CSS selector (`tag`, `.class`, `#id`, `tag.class`) matches `elem`.
///
/// # Arguments
///
/// - `&str` - Lowercase selector token.
/// - `&HtmlElement` - Candidate HTML element.
///
/// # Returns
///
/// - `bool` - `true` when `elem` matches `selector`.
pub(crate) fn css_selector_matches(selector: &str, elem: &HtmlElement) -> bool {
    if selector == "*" {
        return true;
    }
    if let Some(id_name) = selector.strip_prefix('#') {
        return elem
            .attr("id")
            .is_some_and(|val: &str| val.eq_ignore_ascii_case(id_name));
    }
    if let Some(class_name) = selector.strip_prefix('.') {
        return elem.has_class(class_name);
    }
    if let Some((tag_part, class_part)) = selector.split_once('.') {
        return elem.tag.eq_ignore_ascii_case(tag_part) && elem.has_class(class_part);
    }
    elem.tag.eq_ignore_ascii_case(selector)
}

/// Parses semicolon-delimited CSS declarations (`color`, `background`, `padding`, `border-radius`, `font-size`, `font-weight`, `text-align`, `display`, `flex-direction`, `gap`).
///
/// # Arguments
///
/// - `&str` - Raw CSS declaration list.
///
/// # Returns
///
/// - `HtmlCssProps` - Parsed CSS property bag.
pub(crate) fn parse_css_declarations(decls: &str) -> HtmlCssProps {
    let mut props: HtmlCssProps = HtmlCssProps::default();
    for raw_decl in decls.split(';') {
        let Some((raw_key, raw_val)) = raw_decl.split_once(':') else {
            continue;
        };
        let key: &str = raw_key.trim();
        let val: &str = raw_val.trim().trim_end_matches("!important").trim();
        if key.is_empty() || val.is_empty() {
            continue;
        }
        if key.eq_ignore_ascii_case("color") {
            if let Some(col) = parse_css_color(val) {
                props.color = Some(col);
            }
        } else if key.eq_ignore_ascii_case("background")
            || key.eq_ignore_ascii_case("background-color")
        {
            if let Some(col) = parse_css_background_color(val) {
                props.background = Some(col);
            }
        } else if key.eq_ignore_ascii_case("padding") {
            if let Some(edges) = parse_css_edges(val, HTML_PREVIEW_MAX_PADDING) {
                props.padding = Some(edges);
            }
        } else if key.eq_ignore_ascii_case("margin") {
            if let Some(edges) = parse_css_edges(val, HTML_PREVIEW_MAX_MARGIN) {
                props.margin = Some(edges);
            }
        } else if key.eq_ignore_ascii_case("border-radius") {
            if let Some(px) = parse_css_length_px(val) {
                props.border_radius = Some(px.clamp(0.0, HTML_PREVIEW_MAX_RADIUS));
            }
        } else if key.eq_ignore_ascii_case("border") {
            for tok in val.split_ascii_whitespace() {
                if let Some(px) = parse_css_length_px(tok) {
                    props.border_width = Some(px.clamp(0.0, 8.0));
                } else if let Some(col) = parse_css_color(tok) {
                    props.border_color = Some(col);
                }
            }
        } else if key.eq_ignore_ascii_case("border-color") {
            if let Some(col) = parse_css_color(val) {
                props.border_color = Some(col);
            }
        } else if key.eq_ignore_ascii_case("border-width") {
            if let Some(px) = parse_css_length_px(val) {
                props.border_width = Some(px.clamp(0.0, 8.0));
            }
        } else if key.eq_ignore_ascii_case("font-size") {
            if let Some(px) = parse_css_length_px(val) {
                props.font_size =
                    Some(px.clamp(HTML_PREVIEW_MIN_FONT_SIZE, HTML_PREVIEW_MAX_FONT_SIZE));
            }
        } else if key.eq_ignore_ascii_case("font-weight") {
            props.font_weight = parse_css_font_weight(val);
        } else if key.eq_ignore_ascii_case("font-style") {
            if val.eq_ignore_ascii_case("italic") || val.eq_ignore_ascii_case("oblique") {
                props.font_italic = Some(true);
            } else if val.eq_ignore_ascii_case(HTML_CSS_NORMAL) {
                props.font_italic = Some(false);
            }
        } else if key.eq_ignore_ascii_case("text-decoration") {
            if val.eq_ignore_ascii_case(HTML_CSS_NONE) {
                props.text_underline = Some(false);
                props.text_strikethrough = Some(false);
            } else {
                for tok in val.split_ascii_whitespace() {
                    if tok.eq_ignore_ascii_case("underline") {
                        props.text_underline = Some(true);
                    } else if tok.eq_ignore_ascii_case("line-through") {
                        props.text_strikethrough = Some(true);
                    }
                }
            }
        } else if key.eq_ignore_ascii_case("line-height") {
            if let Ok(lh) = val.parse::<f32>()
                && lh.is_finite()
                && lh > 0.0
            {
                props.line_height =
                    Some(lh.clamp(HTML_PREVIEW_MIN_LINE_HEIGHT, HTML_PREVIEW_MAX_LINE_HEIGHT));
            }
        } else if key.eq_ignore_ascii_case("opacity") {
            if let Ok(op) = val.parse::<f32>()
                && op.is_finite()
            {
                props.opacity = Some(op.clamp(0.0, 1.0));
            }
        } else if key.eq_ignore_ascii_case("text-align") {
            props.text_align = if val.eq_ignore_ascii_case("center") {
                Some(TextAlign::Center)
            } else if val.eq_ignore_ascii_case("right") || val.eq_ignore_ascii_case("end") {
                Some(TextAlign::Right)
            } else if val.eq_ignore_ascii_case("left") || val.eq_ignore_ascii_case(HTML_CSS_START) {
                Some(TextAlign::Left)
            } else {
                None
            };
        } else if key.eq_ignore_ascii_case("display") {
            props.display = if val.eq_ignore_ascii_case("flex")
                || val.eq_ignore_ascii_case("inline-flex")
            {
                Some(HtmlDisplay::Flex)
            } else if val.eq_ignore_ascii_case("block") {
                Some(HtmlDisplay::Block)
            } else if val.eq_ignore_ascii_case("inline") || val.eq_ignore_ascii_case("inline-block")
            {
                Some(HtmlDisplay::Inline)
            } else if val.eq_ignore_ascii_case(HTML_CSS_NONE) {
                Some(HtmlDisplay::None)
            } else {
                None
            };
        } else if key.eq_ignore_ascii_case("flex-direction") {
            props.flex_direction = if val.eq_ignore_ascii_case("column")
                || val.eq_ignore_ascii_case("column-reverse")
            {
                Some(FlexDirection::Column)
            } else if val.eq_ignore_ascii_case("row") || val.eq_ignore_ascii_case("row-reverse") {
                Some(FlexDirection::Row)
            } else {
                None
            };
        } else if key.eq_ignore_ascii_case("justify-content") {
            props.justify_content = if val.eq_ignore_ascii_case("center") {
                Some(JustifyContent::Center)
            } else if val.eq_ignore_ascii_case("flex-end") || val.eq_ignore_ascii_case("end") {
                Some(JustifyContent::End)
            } else if val.eq_ignore_ascii_case("space-between") {
                Some(JustifyContent::SpaceBetween)
            } else if val.eq_ignore_ascii_case("space-around") {
                Some(JustifyContent::SpaceAround)
            } else if val.eq_ignore_ascii_case(HTML_CSS_FLEX_START)
                || val.eq_ignore_ascii_case(HTML_CSS_START)
            {
                Some(JustifyContent::Start)
            } else {
                None
            };
        } else if key.eq_ignore_ascii_case("align-items") {
            props.align_items = if val.eq_ignore_ascii_case("center") {
                Some(AlignItems::Center)
            } else if val.eq_ignore_ascii_case("flex-end") || val.eq_ignore_ascii_case("end") {
                Some(AlignItems::End)
            } else if val.eq_ignore_ascii_case("stretch") {
                Some(AlignItems::Stretch)
            } else if val.eq_ignore_ascii_case(HTML_CSS_FLEX_START)
                || val.eq_ignore_ascii_case(HTML_CSS_START)
            {
                Some(AlignItems::Start)
            } else {
                None
            };
        } else if key.eq_ignore_ascii_case("gap")
            && let Some(px) = parse_css_length_px(val)
        {
            props.gap = Some(px.clamp(0.0, HTML_PREVIEW_MAX_GAP));
        }
    }
    props
}

/// Parses a CSS `background` or `background-color` value, extracting solid colors from shorthand tokens.
///
/// # Arguments
///
/// - `&str` - Raw CSS background value.
///
/// # Returns
///
/// - `Option<Color>` - Resolved fill color if found.
fn parse_css_background_color(val: &str) -> Option<Color> {
    if let Some(direct) = parse_css_color(val) {
        return Some(direct);
    }
    for tok in val.split_ascii_whitespace() {
        let cleaned: &str = tok.trim_matches(|ch: char| ch == ',' || ch == '(' || ch == ')');
        if let Some(col) = parse_css_color(cleaned) {
            return Some(col);
        }
    }
    None
}

/// Parses a CSS `#hex`, `rgb(...)`, `rgba(...)`, or standard named color string into an Euv `Color`.
///
/// # Arguments
///
/// - `&str` - Raw CSS color value.
///
/// # Returns
///
/// - `Option<Color>` - Parsed `Color` when valid.
pub(crate) fn parse_css_color(raw: &str) -> Option<Color> {
    let trimmed: &str = raw.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        return parse_hex_color(hex);
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if let Some(inner) = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))
        .and_then(|rest: &str| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner
            .split([',', '/'])
            .map(|part: &str| part.trim())
            .filter(|part: &&str| !part.is_empty())
            .collect();
        if parts.len() >= 3 {
            let red_u8: u8 = parts[0].parse::<f32>().ok()?.clamp(0.0, 255.0).round() as u8;
            let green_u8: u8 = parts[1].parse::<f32>().ok()?.clamp(0.0, 255.0).round() as u8;
            let blue_u8: u8 = parts[2].parse::<f32>().ok()?.clamp(0.0, 255.0).round() as u8;
            let alpha_u8: u8 = if parts.len() >= 4 {
                let raw_a: f32 = parts[3].parse::<f32>().ok()?;
                if raw_a <= 1.0 {
                    (raw_a.clamp(0.0, 1.0) * 255.0).round() as u8
                } else {
                    raw_a.clamp(0.0, 255.0).round() as u8
                }
            } else {
                255
            };
            return Some(Color::rgba(red_u8, green_u8, blue_u8, alpha_u8));
        }
        return None;
    }
    if lower == "transparent" {
        return Some(COLOR_TRANSPARENT);
    }
    let named_hex: u32 = match lower.as_str() {
        "white" => 0xFFFFFF,
        "black" => 0x000000,
        "gray" | "grey" => 0x6B7280,
        "silver" => 0xCBD5E1,
        "slate" => 0x475569,
        "red" => 0xDC2626,
        "crimson" => 0xE11D48,
        "tomato" => 0xEF4444,
        "coral" => 0xF97316,
        "orange" => 0xEA580C,
        "amber" => 0xD97706,
        "gold" => 0xCA8A04,
        "yellow" => 0xEAB308,
        "lime" => 0x65A30D,
        "green" => 0x16A34A,
        "emerald" => 0x059669,
        "olive" => 0x6B722E,
        "teal" => 0x0D9488,
        "cyan" | "aqua" => 0x0891B2,
        "sky" => 0x0284C7,
        "blue" => 0x2563EB,
        "steelblue" => 0x4682B4,
        "navy" => 0x1E3A8A,
        "indigo" => 0x4F46E5,
        "violet" => 0x7C3AED,
        "purple" => 0x9333EA,
        "fuchsia" | "magenta" => 0xC026D3,
        "pink" => 0xDB2777,
        "maroon" => 0x881337,
        _ => return None,
    };
    Some(Color::hex(named_hex))
}

/// Parses a 3-, 4-, 6-, or 8-digit CSS hexadecimal color body without leading `#`.
///
/// # Arguments
///
/// - `&str` - Hexadecimal digits without `#`.
///
/// # Returns
///
/// - `Option<Color>` - Parsed `Color` when valid.
fn parse_hex_color(hex: &str) -> Option<Color> {
    if !hex.is_ascii() {
        return None;
    }
    let bytes: &[u8] = hex.as_bytes();
    match bytes.len() {
        3 => {
            let red_n: u8 = u8::from_str_radix(&hex[0..1], 16).ok()?;
            let green_n: u8 = u8::from_str_radix(&hex[1..2], 16).ok()?;
            let blue_n: u8 = u8::from_str_radix(&hex[2..3], 16).ok()?;
            Some(Color::rgb(red_n * 17, green_n * 17, blue_n * 17))
        }
        4 => {
            let red_n: u8 = u8::from_str_radix(&hex[0..1], 16).ok()?;
            let green_n: u8 = u8::from_str_radix(&hex[1..2], 16).ok()?;
            let blue_n: u8 = u8::from_str_radix(&hex[2..3], 16).ok()?;
            let alpha_n: u8 = u8::from_str_radix(&hex[3..4], 16).ok()?;
            Some(Color::rgba(
                red_n * 17,
                green_n * 17,
                blue_n * 17,
                alpha_n * 17,
            ))
        }
        6 => {
            let red_v: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green_v: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue_v: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Color::rgb(red_v, green_v, blue_v))
        }
        8 => {
            let red_v: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green_v: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue_v: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let alpha_v: u8 = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Color::rgba(red_v, green_v, blue_v, alpha_v))
        }
        _ => None,
    }
}

/// Parses a CSS length value (`px`, `rem`, `em`, `%`, or unitless `0`) into logical pixels.
///
/// # Arguments
///
/// - `&str` - Raw CSS length token.
///
/// # Returns
///
/// - `Option<f32>` - Logical pixel magnitude when finite and non-negative.
fn parse_css_length_px(raw: &str) -> Option<f32> {
    let lower: String = raw.trim().to_ascii_lowercase();
    let px_val: f32 = if let Some(num) = lower.strip_suffix("px") {
        num.trim().parse::<f32>().ok()?
    } else if let Some(num) = lower.strip_suffix("rem") {
        num.trim().parse::<f32>().ok()? * 16.0
    } else if let Some(num) = lower.strip_suffix("em") {
        num.trim().parse::<f32>().ok()? * HTML_PREVIEW_BODY_FONT_SIZE
    } else if let Some(num) = lower.strip_suffix('%') {
        let pct: f32 = num.trim().parse::<f32>().ok()?;
        if pct >= 50.0 {
            HTML_PREVIEW_MAX_RADIUS
        } else {
            pct * 0.32
        }
    } else {
        lower.parse::<f32>().ok()?
    };
    if px_val.is_finite() && px_val >= 0.0 {
        Some(px_val)
    } else {
        None
    }
}

/// Parses a 1-, 2-, 3-, or 4-value CSS `padding` shorthand into clamped `Edges`.
///
/// # Arguments
///
/// - `&str` - Raw CSS `padding` declaration value.
/// - `f32` - Maximum clamped padding edge in pixels.
///
/// # Returns
///
/// - `Option<Edges>` - Clamped edge insets.
fn parse_css_edges(raw: &str, max_px: f32) -> Option<Edges> {
    let mut vals: [f32; 4] = [0.0; 4];
    let mut count: usize = 0;
    for tok in raw.split_ascii_whitespace() {
        if count >= 4 {
            return None;
        }
        let px: f32 = parse_css_length_px(tok)?.clamp(0.0, max_px);
        vals[count] = px;
        count += 1;
    }
    match count {
        1 => Some(Edges::all(vals[0])),
        2 => Some(Edges::symmetric(vals[0], vals[1])),
        3 => Some(Edges::new(vals[0], vals[1], vals[2], vals[1])),
        4 => Some(Edges::new(vals[0], vals[1], vals[2], vals[3])),
        _ => None,
    }
}

/// Maps a CSS `font-weight` value to an Euv `FontWeight` without heap allocation.
///
/// # Arguments
///
/// - `&str` - Raw CSS `font-weight` value.
///
/// # Returns
///
/// - `Option<FontWeight>` - Resolved font weight.
fn parse_css_font_weight(raw: &str) -> Option<FontWeight> {
    let trimmed: &str = raw.trim();
    if trimmed.eq_ignore_ascii_case("bold")
        || trimmed.eq_ignore_ascii_case("bolder")
        || trimmed == "700"
        || trimmed == "800"
        || trimmed == "900"
    {
        Some(FontWeight::Bold)
    } else if trimmed.eq_ignore_ascii_case("semibold") || trimmed == "600" {
        Some(FontWeight::SemiBold)
    } else if trimmed.eq_ignore_ascii_case("medium") || trimmed == "500" {
        Some(FontWeight::Medium)
    } else if trimmed.eq_ignore_ascii_case(HTML_CSS_NORMAL)
        || trimmed.eq_ignore_ascii_case("lighter")
        || trimmed == "300"
        || trimmed == "400"
    {
        Some(FontWeight::Normal)
    } else {
        None
    }
}

/// Collapses runs of ASCII whitespace into single spaces with a zero-alloc fast path for already-normalized slices.
///
/// # Arguments
///
/// - `&str` - Raw text slice.
///
/// # Returns
///
/// - `Cow<'_, str>` - Borrowed slice when already normalized, or collapsed string.
fn collapse_html_whitespace(raw: &str) -> Cow<'_, str> {
    let bytes: &[u8] = raw.as_bytes();
    let mut needs_collapse: bool = false;
    let mut prev_space: bool = false;
    for &byte in bytes.iter() {
        if byte == b' ' {
            if prev_space {
                needs_collapse = true;
                break;
            }
            prev_space = true;
        } else if byte.is_ascii_whitespace() {
            needs_collapse = true;
            break;
        } else {
            prev_space = false;
        }
    }
    if !needs_collapse {
        return Cow::Borrowed(raw);
    }
    let mut out: String = String::with_capacity(raw.len());
    let mut prev_ws: bool = false;
    for ch in raw.chars() {
        if ch.is_ascii_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    Cow::Owned(out)
}

/// Collects raw text content recursively from a subtree (preserving formatting for `<pre>`).
///
/// # Arguments
///
/// - `&[HtmlNode]` - Child DOM nodes.
/// - `bool` - Whether to preserve newlines and leading/trailing spaces (`true` for `<pre>`).
/// - `&mut String` - Output buffer.
/// - `usize` - Remaining recursion depth budget.
fn collect_plain_text(nodes: &[HtmlNode], preserve_ws: bool, out: &mut String, depth: usize) {
    if depth == 0 {
        return;
    }
    for node in nodes.iter() {
        match node {
            HtmlNode::Text(txt) => {
                if preserve_ws {
                    out.push_str(txt.as_str());
                } else {
                    out.push_str(collapse_html_whitespace(txt.as_str()).as_ref());
                }
            }
            HtmlNode::Element(elem) => {
                if elem.tag == "br" {
                    out.push('\n');
                } else {
                    collect_plain_text(elem.children.as_slice(), preserve_ws, out, depth - 1);
                }
            }
        }
    }
}

/// Renders an HTML5 snippet or document into a native zero-WebView Euv `SceneTree` subtree.
///
/// # Arguments
///
/// - `&Context` - Active Euv build context.
/// - `&str` - Raw HTML5 source string.
/// - `ThemeTokens` - Active design-system theme tokens for Light and Dark mode rendering.
///
/// # Returns
///
/// - `NodeId` - Root preview container node mounted into the context's scene tree.
pub(crate) fn render_html_preview(ctx: &Context, html: &str, tokens: ThemeTokens) -> NodeId {
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| -> NodeId { render_html_preview_in_tree(tree, html, tokens) },
        NodeId::default(),
    )
}

/// Renders an HTML5 snippet or document directly into `tree` without acquiring a nested context lock.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `&str` - Raw HTML5 source string.
/// - `ThemeTokens` - Active design-system theme tokens.
///
/// # Returns
///
/// - `NodeId` - Root preview container node mounted in `tree`.
pub(crate) fn render_html_preview_in_tree(
    tree: &mut SceneTree,
    html: &str,
    tokens: ThemeTokens,
) -> NodeId {
    let doc: HtmlPreviewDocument = parse_html_document(html);
    let palette: ThemePalette = tokens.get_palette();
    let mut rctx: HtmlRenderContext = HtmlRenderContext::new(tokens, doc.style_rules);
    let base_style: HtmlInlineTextStyle = HtmlInlineTextStyle::from_tokens(tokens);
    let root_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(HTML_PREVIEW_BLOCK_GAP))
        Paint::Background(palette.get_card())
        Layout::Overflow(Overflow::Hidden)
    };
    let root: NodeId = tree.create_view(root_style);
    let _reserved: bool = rctx.try_reserve_node();
    render_node_slice(
        tree,
        root,
        doc.nodes.as_slice(),
        base_style,
        &mut rctx,
        HTML_PREVIEW_MAX_DEPTH + 1,
    );
    root
}

/// Renders a slice of sibling DOM nodes into `parent`, grouping consecutive inline nodes cleanly.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&[HtmlNode]` - Ordered sibling DOM nodes.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared theme, stylesheet, and node-budget context.
/// - `usize` - Remaining recursion depth budget.
fn render_node_slice(
    tree: &mut SceneTree,
    parent: NodeId,
    nodes: &[HtmlNode],
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    if depth == 0 || !rctx.try_reserve_node() {
        return;
    }
    let mut inline_batch: Vec<&HtmlNode> = Vec::new();
    for node in nodes.iter() {
        let is_block: bool = match node {
            HtmlNode::Text(_) => false,
            HtmlNode::Element(elem) => {
                let css: HtmlCssProps = rctx.resolve_css(elem);
                if matches!(css.display, Some(HtmlDisplay::None)) {
                    continue;
                }
                matches!(css.display, Some(HtmlDisplay::Block | HtmlDisplay::Flex))
                    || (css.display.is_none() && is_html_block_tag(elem.tag.as_str()))
            }
        };
        if is_block {
            flush_inline_batch(tree, parent, &mut inline_batch, inherited, rctx, depth);
            if let HtmlNode::Element(elem) = node {
                render_block_element(tree, parent, elem, inherited, rctx, depth - 1);
            }
        } else {
            inline_batch.push(node);
        }
    }
    flush_inline_batch(tree, parent, &mut inline_batch, inherited, rctx, depth);
}

/// Flushes accumulated sibling inline nodes into a single non-overlapping paragraph or wrapped span row.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&mut Vec<&HtmlNode>` - Buffered inline nodes (cleared after flush).
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn flush_inline_batch(
    tree: &mut SceneTree,
    parent: NodeId,
    batch: &mut Vec<&HtmlNode>,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    if batch.is_empty() {
        return;
    }
    let mut segments: Vec<HtmlInlineSegment> = Vec::new();
    for node in batch.iter() {
        collect_inline_segments(node, inherited, rctx, &mut segments, depth);
    }
    batch.clear();
    mount_inline_segments(tree, parent, segments, inherited, rctx);
}

/// Flattens inline DOM nodes into styled `HtmlInlineSegment` runs while honoring `<br>` and CSS styles.
///
/// # Arguments
///
/// - `&HtmlNode` - Current inline DOM node.
/// - `HtmlInlineTextStyle` - Inherited text style.
/// - `&HtmlRenderContext` - Render context for resolving stylesheet rules.
/// - `&mut Vec<HtmlInlineSegment>` - Output segment buffer.
/// - `usize` - Remaining depth budget.
fn collect_inline_segments(
    node: &HtmlNode,
    inherited: HtmlInlineTextStyle,
    rctx: &HtmlRenderContext,
    out: &mut Vec<HtmlInlineSegment>,
    depth: usize,
) {
    if depth == 0 {
        return;
    }
    match node {
        HtmlNode::Text(raw) => {
            let collapsed: Cow<'_, str> = collapse_html_whitespace(raw.as_str());
            if !collapsed.is_empty() {
                push_or_merge_text_segment(out, collapsed.into_owned(), inherited);
            }
        }
        HtmlNode::Element(elem) => {
            let css: HtmlCssProps = rctx.resolve_css(elem);
            if matches!(css.display, Some(HtmlDisplay::None)) {
                return;
            }
            let palette: ThemePalette = rctx.tokens.get_palette();
            match elem.tag.as_str() {
                "br" => {
                    out.push(HtmlInlineSegment::LineBreak);
                }
                "strong" | "b" => {
                    let mut next: HtmlInlineTextStyle = inherited;
                    next.weight = FontWeight::Bold;
                    next = next.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
                "em" | "i" => {
                    let mut next: HtmlInlineTextStyle = inherited;
                    next.italic = true;
                    next = next.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
                "u" => {
                    let mut next: HtmlInlineTextStyle = inherited;
                    next.underline = true;
                    next = next.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
                "s" | "del" | "strike" => {
                    let mut next: HtmlInlineTextStyle = inherited;
                    next.strikethrough = true;
                    next.color = palette.get_muted_foreground();
                    next = next.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
                "mark" => {
                    let mut next: HtmlInlineTextStyle = inherited;
                    let mark_bg: Color = if rctx.tokens.get_mode() == ThemeMode::Dark {
                        Color::rgb(113, 63, 18)
                    } else {
                        Color::rgb(254, 240, 138)
                    };
                    next.background = Some(mark_bg);
                    next.color = palette.readable_foreground_on(mark_bg);
                    next = next.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
                HTML_TAG_SUB | "sup" | "small" => {
                    let mut next: HtmlInlineTextStyle = inherited;
                    next.font_size = (inherited.font_size * 0.78).max(HTML_PREVIEW_MIN_FONT_SIZE);
                    next = next.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
                "kbd" => {
                    let mut key_txt: String = String::new();
                    collect_plain_text(elem.children.as_slice(), false, &mut key_txt, depth - 1);
                    let trimmed: String = key_txt.trim().to_string();
                    if !trimmed.is_empty() {
                        let next: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
                        out.push(HtmlInlineSegment::Kbd {
                            text: trimmed,
                            style: next,
                        });
                    }
                }
                "code" | "samp" => {
                    let mut code_txt: String = String::new();
                    collect_plain_text(elem.children.as_slice(), false, &mut code_txt, depth - 1);
                    let trimmed: String = code_txt.trim().to_string();
                    if !trimmed.is_empty() {
                        let next: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
                        out.push(HtmlInlineSegment::Code {
                            text: trimmed,
                            style: next,
                        });
                    }
                }
                "a" => {
                    let mut link_txt: String = String::new();
                    collect_plain_text(elem.children.as_slice(), false, &mut link_txt, depth - 1);
                    let href: String = elem.attr("href").unwrap_or("").trim().to_string();
                    let label: String = if link_txt.trim().is_empty() {
                        href.clone()
                    } else {
                        link_txt.trim().to_string()
                    };
                    if !label.is_empty() {
                        let mut next: HtmlInlineTextStyle = inherited;
                        next.color = palette.get_primary();
                        next.underline = true;
                        next = next.with_css(&css, rctx.tokens);
                        out.push(HtmlInlineSegment::Link {
                            text: label,
                            href,
                            style: next,
                        });
                    }
                }
                "img" => {
                    let alt: &str = elem.attr("alt").unwrap_or("").trim();
                    let src: &str = elem.attr("src").unwrap_or("").trim();
                    let label: String = if !alt.is_empty() {
                        format!("[IMG] {alt}")
                    } else if !src.is_empty() {
                        let tail: &str = src.rsplit('/').next().unwrap_or(src);
                        format!("[IMG] {tail}")
                    } else {
                        "[IMG] Image".to_string()
                    };
                    let next: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
                    out.push(HtmlInlineSegment::Badge {
                        label,
                        accent: false,
                        style: next,
                    });
                }
                HTML_TAG_BUTTON => {
                    let mut btn_txt: String = String::new();
                    collect_plain_text(elem.children.as_slice(), false, &mut btn_txt, depth - 1);
                    let label: String = if btn_txt.trim().is_empty() {
                        "Button".to_string()
                    } else {
                        btn_txt.trim().to_string()
                    };
                    let next: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
                    out.push(HtmlInlineSegment::Badge {
                        label,
                        accent: true,
                        style: next,
                    });
                }
                HTML_TAG_INPUT => {
                    let label: String = format_input_preview_label(elem);
                    let next: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
                    out.push(HtmlInlineSegment::Badge {
                        label,
                        accent: false,
                        style: next,
                    });
                }
                _ => {
                    let next: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
                    for child in elem.children.iter() {
                        collect_inline_segments(child, next, rctx, out, depth - 1);
                    }
                }
            }
        }
    }
}

/// Appends or coalesces adjacent plain `Text` segments that share the exact same `HtmlInlineTextStyle`.
///
/// # Arguments
///
/// - `&mut Vec<HtmlInlineSegment>` - Segment buffer.
/// - `String` - Collapsed text run to push.
/// - `HtmlInlineTextStyle` - Active text style.
fn push_or_merge_text_segment(
    out: &mut Vec<HtmlInlineSegment>,
    text: String,
    style: HtmlInlineTextStyle,
) {
    if let Some(HtmlInlineSegment::Text {
        text: prev_text,
        style: prev_style,
    }) = out.last_mut()
        && *prev_style == style
    {
        if prev_text.ends_with(' ') && text.starts_with(' ') {
            prev_text.push_str(text.trim_start_matches(' '));
        } else {
            prev_text.push_str(text.as_str());
        }
        return;
    }
    out.push(HtmlInlineSegment::Text { text, style });
}

/// Formats a readable native preview label for an `<input>` element based on its `type`, `value`, `placeholder`, and `checked` attributes.
///
/// # Arguments
///
/// - `&HtmlElement` - Input element to describe.
///
/// # Returns
///
/// - `String` - Compact native preview representation.
fn format_input_preview_label(elem: &HtmlElement) -> String {
    let input_type: String = elem.attr("type").unwrap_or("text").to_ascii_lowercase();
    if input_type == "checkbox" {
        let checked: bool = elem.attr(HTML_ATTR_CHECKED).is_some();
        return if checked {
            "[x] Checkbox".to_string()
        } else {
            "[ ] Checkbox".to_string()
        };
    }
    if input_type == "radio" {
        let checked: bool = elem.attr(HTML_ATTR_CHECKED).is_some();
        return if checked {
            "(*) Radio".to_string()
        } else {
            "( ) Radio".to_string()
        };
    }
    let val: &str = elem.attr(HTML_ATTR_VALUE).unwrap_or("").trim();
    let placeholder: &str = elem.attr("placeholder").unwrap_or("").trim();
    if input_type == "submit" || input_type == HTML_TAG_BUTTON {
        return if !val.is_empty() {
            val.to_string()
        } else {
            "Submit".to_string()
        };
    }
    if !val.is_empty() {
        val.to_string()
    } else if !placeholder.is_empty() {
        placeholder.to_string()
    } else {
        format!("[{input_type}]")
    }
}

/// Mounts flattened inline segments into `parent` with zero text overlap, using a single wrapping `Text` node for uniform lines and non-shrinking wrapped `Row` spans for mixed rich lines.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `Vec<HtmlInlineSegment>` - Flattened inline segments.
/// - `HtmlInlineTextStyle` - Fallback line typography.
/// - `&mut HtmlRenderContext` - Shared render context.
fn mount_inline_segments(
    tree: &mut SceneTree,
    parent: NodeId,
    segments: Vec<HtmlInlineSegment>,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
) {
    let mut lines: Vec<Vec<HtmlInlineSegment>> = vec![Vec::new()];
    for seg in segments.into_iter() {
        if matches!(seg, HtmlInlineSegment::LineBreak) {
            lines.push(Vec::new());
        } else if let Some(cur_line) = lines.last_mut() {
            cur_line.push(seg);
        }
    }
    for mut line in lines.into_iter() {
        trim_inline_line_edges(&mut line);
        if line.is_empty() {
            continue;
        }
        if line.len() == 1
            && let HtmlInlineSegment::Text { text, style } = &line[0]
        {
            if !rctx.try_reserve_node() {
                return;
            }
            let txt_style: Style = build_text_node_style(*style, true);
            let txt_node: NodeId = tree.create_text(text.clone(), txt_style);
            tree.append_child(parent, txt_node);
            continue;
        }
        if !rctx.try_reserve_node() {
            return;
        }
        let mut row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::RowGap(Length::Number(HTML_PREVIEW_INLINE_ROW_GAP))
            Space::ColumnGap(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let justify: JustifyContent = match inherited.align {
            TextAlign::Center => JustifyContent::Center,
            TextAlign::Right => JustifyContent::End,
            TextAlign::Left => JustifyContent::Start,
        };
        row_style.get_mut_layout().set_justify_content(justify);
        let row_node: NodeId = tree.create_view(row_style);
        tree.append_child(parent, row_node);
        for seg in line.into_iter() {
            mount_single_inline_segment(tree, row_node, seg, rctx);
        }
    }
}

/// Trims leading whitespace on the first text segment and trailing whitespace on the last text segment of a line.
///
/// # Arguments
///
/// - `&mut Vec<HtmlInlineSegment>` - Mutable line segments.
fn trim_inline_line_edges(line: &mut Vec<HtmlInlineSegment>) {
    while let Some(HtmlInlineSegment::Text { text, .. }) = line.first_mut() {
        let trimmed: String = text.trim_start().to_string();
        if trimmed.is_empty() {
            line.remove(0);
        } else {
            *text = trimmed;
            break;
        }
    }
    while let Some(HtmlInlineSegment::Text { text, .. }) = line.last_mut() {
        let trimmed: String = text.trim_end().to_string();
        if trimmed.is_empty() {
            line.pop();
        } else {
            *text = trimmed;
            break;
        }
    }
}

/// Builds an Euv `Style` for an HTML inline or block `NodeKind::Text`.
///
/// # Arguments
///
/// - `HtmlInlineTextStyle` - Resolved typography properties.
/// - `bool` - `true` for a full-width wrapping paragraph text node, `false` for a non-shrinking wrapped inline span.
///
/// # Returns
///
/// - `Style` - Configured text style with explicit line-height and zero overlap risk.
fn build_text_node_style(ts: HtmlInlineTextStyle, full_width: bool) -> Style {
    let mut node_style: Style = Style::default();
    if full_width {
        node_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0));
    } else {
        node_style
            .get_mut_layout()
            .set_flex_shrink(0.0)
            .set_max_width(Length::Percent(100.0));
    }
    if let Some(bg) = ts.background {
        node_style
            .get_mut_paint()
            .set_background(Some(bg))
            .set_radius(CornerRadius::all(3.0));
        node_style
            .get_mut_layout()
            .set_padding(Edges::symmetric(1.0, 4.0));
    }
    let line_height: f32 = ts.line_height.unwrap_or(if ts.font_size >= 18.0 {
        HTML_PREVIEW_HEADING_LINE_HEIGHT
    } else {
        HTML_PREVIEW_LINE_HEIGHT
    });
    node_style
        .get_mut_text()
        .set_font_size(ts.font_size)
        .set_weight(ts.weight)
        .set_line_height(line_height)
        .set_color(ts.color)
        .set_italic(ts.italic)
        .set_underline(ts.underline)
        .set_strikethrough(ts.strikethrough)
        .set_align(ts.align)
        .set_overflow(TextOverflow::Wrap);
    node_style
}

/// Mounts a single inline segment (`Text`, `Code`, `Link`, or `Badge`) inside a wrapped inline row.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Wrapped inline row node.
/// - `HtmlInlineSegment` - Segment to mount.
/// - `&mut HtmlRenderContext` - Shared render context.
fn mount_single_inline_segment(
    tree: &mut SceneTree,
    row_node: NodeId,
    seg: HtmlInlineSegment,
    rctx: &mut HtmlRenderContext,
) {
    if !rctx.try_reserve_node() {
        return;
    }
    let palette: ThemePalette = rctx.tokens.get_palette();
    let geometry: ThemeGeometry = rctx.tokens.get_geometry();
    match seg {
        HtmlInlineSegment::Text { text, style } => {
            let txt_style: Style = build_text_node_style(style, false);
            let txt_id: NodeId = tree.create_text(text, txt_style);
            tree.append_child(row_node, txt_id);
        }
        HtmlInlineSegment::Code { text, style } => {
            let pill_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Shrink(FlexFactor::None)
                Width::Max(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(1.0, 5.0))
                Space::Margin(Edges::symmetric(0.0, 2.0))
                Paint::Background(palette.get_muted())
                Paint::Border(Border::new(1.0, palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Layout::Overflow(Overflow::Hidden)
            };
            let pill_id: NodeId = tree.create_view(pill_style);
            tree.append_child(row_node, pill_id);
            if rctx.try_reserve_node() {
                let code_txt_style: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Width::Max(Length::Percent(100.0))
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number((style.font_size - 1.0).max(HTML_PREVIEW_MIN_FONT_SIZE)))
                    Text::LineHeight(LineHeight::Number(HTML_PREVIEW_LINE_HEIGHT))
                    Text::Color(palette.get_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                };
                let txt_id: NodeId = tree.create_text(text, code_txt_style);
                tree.append_child(pill_id, txt_id);
            }
        }
        HtmlInlineSegment::Kbd { text, style } => {
            let kbd_bg: Color = style.background.unwrap_or(palette.get_background());
            let kbd_fg: Color = palette.readable_foreground_on(kbd_bg);
            let kbd_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Shrink(FlexFactor::None)
                Width::Max(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(1.5, 6.0))
                Space::Margin(Edges::symmetric(0.0, 2.0))
                Paint::Background(kbd_bg)
                Paint::Border(Border::new(1.5, palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Layout::Overflow(Overflow::Hidden)
            };
            let kbd_id: NodeId = tree.create_view(kbd_style);
            tree.append_child(row_node, kbd_id);
            if rctx.try_reserve_node() {
                let kbd_txt_style: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Width::Max(Length::Percent(100.0))
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number((style.font_size - 1.5).max(HTML_PREVIEW_MIN_FONT_SIZE)))
                    Text::Weight(FontWeight::SemiBold)
                    Text::LineHeight(LineHeight::Number(1.3))
                    Text::Color(kbd_fg)
                    Text::Overflow(TextOverflow::Wrap)
                };
                let txt_id: NodeId = tree.create_text(text, kbd_txt_style);
                tree.append_child(kbd_id, txt_id);
            }
        }
        HtmlInlineSegment::Link { text, href, style } => {
            let mut link_style: Style = build_text_node_style(style, false);
            link_style
                .get_mut_text()
                .set_color(style.color)
                .set_underline(true);
            let link_id: NodeId = tree.create_text(text, link_style);
            if !href.is_empty()
                && let Some(link_node) = tree.get_node_mut(link_id)
            {
                let a11y: A11yProps = A11yProps::new(A11yRole::Link, href);
                link_node.set_a11y(Some(a11y));
            }
            tree.append_child(row_node, link_id);
        }
        HtmlInlineSegment::Badge {
            label,
            accent,
            style,
        } => {
            let bg: Color = style.background.unwrap_or_else(|| {
                if accent {
                    palette.get_primary()
                } else {
                    palette.get_muted()
                }
            });
            let fg: Color = if accent && style.background.is_none() {
                palette.get_primary_foreground()
            } else {
                rctx.tokens.get_palette().readable_foreground_on(bg)
            };
            let border_col: Color = if accent { bg } else { palette.get_border() };
            let pill_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Shrink(FlexFactor::None)
                Width::Max(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Space::Margin(Edges::symmetric(0.0, 2.0))
                Paint::Background(bg)
                Paint::Border(Border::new(1.0, border_col))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            };
            let pill_id: NodeId = tree.create_view(pill_style);
            tree.append_child(row_node, pill_id);
            if rctx.try_reserve_node() {
                let weight: FontWeight = if accent {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Medium
                };
                let label_style: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Width::Max(Length::Percent(100.0))
                    Text::Size(Length::Number(HTML_PREVIEW_CODE_FONT_SIZE))
                    Text::LineHeight(LineHeight::Number(HTML_PREVIEW_LINE_HEIGHT))
                    Text::Weight(weight)
                    Text::Color(fg)
                    Text::Overflow(TextOverflow::Wrap)
                };
                let txt_id: NodeId = tree.create_text(label, label_style);
                tree.append_child(pill_id, txt_id);
            }
        }
        HtmlInlineSegment::LineBreak => {}
    }
}

/// Dispatches a block-level HTML5 element to its dedicated native Euv renderer.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Block element to render.
/// - `HtmlInlineTextStyle` - Inherited text styling.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_block_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    if depth == 0 || !rctx.try_reserve_node() {
        return;
    }
    let css: HtmlCssProps = rctx.resolve_css(elem);
    if matches!(css.display, Some(HtmlDisplay::None)) {
        return;
    }
    let next_text: HtmlInlineTextStyle = inherited.with_css(&css, rctx.tokens);
    match elem.tag.as_str() {
        HTML_TAG_HTML | HTML_TAG_BODY => {
            if css.background.is_some() || css.padding.is_some() || css.border_radius.is_some() {
                render_generic_container(tree, parent, elem, &css, next_text, rctx, depth);
            } else {
                render_node_slice(
                    tree,
                    parent,
                    elem.children.as_slice(),
                    next_text,
                    rctx,
                    depth,
                );
            }
        }
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            render_heading_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        "p" => {
            render_paragraph_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        "ul" | "ol" => {
            render_list_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        "li" => {
            render_list_item(tree, parent, elem, None, next_text, rctx, depth);
        }
        HTML_TAG_BLOCKQUOTE => {
            render_blockquote_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        "pre" => {
            render_pre_element(tree, parent, elem, &css, rctx, depth);
        }
        "hr" => {
            let palette: ThemePalette = rctx.tokens.get_palette();
            let hr_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(HTML_PREVIEW_HR_HEIGHT))
                Flex::Shrink(FlexFactor::None)
                Space::Margin(Edges::symmetric(SPACE_XS, 0.0))
                Paint::Background(palette.get_border())
            };
            let hr_id: NodeId = tree.create_view(hr_style);
            tree.append_child(parent, hr_id);
        }
        "table" => {
            render_table_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        HTML_TAG_DETAILS => {
            render_details_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        "dl" => {
            render_definition_list(tree, parent, elem, &css, next_text, rctx, depth);
        }
        HTML_TAG_FIGURE => {
            render_figure_element(tree, parent, elem, &css, next_text, rctx, depth);
        }
        HTML_TAG_FIGCAPTION => {
            let mut cap_ts: HtmlInlineTextStyle = next_text;
            cap_ts.italic = true;
            cap_ts.font_size = (cap_ts.font_size - 1.5).max(HTML_PREVIEW_MIN_FONT_SIZE);
            if css.color.is_none() {
                cap_ts.color = rctx.tokens.get_palette().get_muted_foreground();
            }
            render_paragraph_element(tree, parent, elem, &css, cap_ts, rctx, depth);
        }
        HTML_TAG_PROGRESS | HTML_TAG_METER => {
            render_progress_element(tree, parent, elem, &css, rctx);
        }
        _ => {
            render_generic_container(tree, parent, elem, &css, next_text, rctx, depth);
        }
    }
}

/// Renders an `<h1>`–`<h6>` heading with semantic sizing, bold weight, and optional divider on `h1`/`h2`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Heading element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited text style with CSS applied.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_heading_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let level: usize = match elem.tag.as_str() {
        "h1" => 0,
        "h2" => 1,
        "h3" => 2,
        "h4" => 3,
        "h5" => 4,
        _ => 5,
    };
    let palette: ThemePalette = rctx.tokens.get_palette();
    let mut heading_ts: HtmlInlineTextStyle = inherited;
    heading_ts.font_size = css.font_size.unwrap_or(HTML_PREVIEW_HEADING_SIZES[level]);
    heading_ts.weight = css.font_weight.unwrap_or(FontWeight::Bold);
    let mut wrap_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_XS))
        Layout::Overflow(Overflow::Hidden)
    };
    if let Some(bg) = css.background {
        wrap_style.get_mut_paint().set_background(Some(bg));
    }
    if let Some(pad) = css.padding {
        wrap_style.get_mut_layout().set_padding(pad);
    }
    if let Some(radius) = css.border_radius {
        wrap_style
            .get_mut_paint()
            .set_radius(CornerRadius::all(radius));
    }
    let wrap_id: NodeId = tree.create_view(wrap_style);
    tree.append_child(parent, wrap_id);
    let mut segments: Vec<HtmlInlineSegment> = Vec::new();
    for child in elem.children.iter() {
        collect_inline_segments(child, heading_ts, rctx, &mut segments, depth);
    }
    mount_inline_segments(tree, wrap_id, segments, heading_ts, rctx);
    if level <= 1 && rctx.try_reserve_node() {
        let rule_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(palette.get_border())
        };
        let rule_id: NodeId = tree.create_view(rule_style);
        tree.append_child(wrap_id, rule_id);
    }
}

/// Renders a `<p>` paragraph element with optional CSS container box styling.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Paragraph element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited text style with CSS applied.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_paragraph_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let target_parent: NodeId =
        if css.background.is_some() || css.padding.is_some() || css.border_radius.is_some() {
            let mut box_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Overflow(Overflow::Hidden)
            };
            if let Some(bg) = css.background {
                box_style.get_mut_paint().set_background(Some(bg));
            }
            if let Some(pad) = css.padding {
                box_style.get_mut_layout().set_padding(pad);
            }
            if let Some(radius) = css.border_radius {
                box_style
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(radius));
            }
            let box_id: NodeId = tree.create_view(box_style);
            tree.append_child(parent, box_id);
            box_id
        } else {
            parent
        };
    let mut segments: Vec<HtmlInlineSegment> = Vec::new();
    for child in elem.children.iter() {
        collect_inline_segments(child, inherited, rctx, &mut segments, depth);
    }
    mount_inline_segments(tree, target_parent, segments, inherited, rctx);
}

/// Renders a generic HTML5 block container (`div`, `section`, `article`, `header`, `footer`, `main`, `nav`, etc.) supporting CSS `display: flex`, `gap`, `background`, `padding`, and `border-radius`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Container element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_generic_container(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let is_flex_row: bool = matches!(css.display, Some(HtmlDisplay::Flex))
        && !matches!(css.flex_direction, Some(FlexDirection::Column));
    let mut box_style: Style = if is_flex_row {
        style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(css.gap.unwrap_or(SPACE_SM)))
            Layout::Overflow(Overflow::Hidden)
        }
    } else {
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(css.gap.unwrap_or(SPACE_SM)))
            Layout::Overflow(Overflow::Hidden)
        }
    };
    if let Some(bg) = css.background {
        box_style.get_mut_paint().set_background(Some(bg));
    }
    if let Some(pad) = css.padding {
        box_style.get_mut_layout().set_padding(pad);
    }
    if let Some(margin) = css.margin {
        box_style.get_mut_layout().set_margin(margin);
    }
    if let Some(radius) = css.border_radius {
        box_style
            .get_mut_paint()
            .set_radius(CornerRadius::all(radius));
    }
    if css.border_color.is_some() || css.border_width.is_some() {
        let bw: f32 = css.border_width.unwrap_or(1.0);
        let bc: Color = css
            .border_color
            .unwrap_or_else(|| rctx.tokens.get_palette().get_border());
        box_style.get_mut_paint().set_border(Border::new(bw, bc));
    }
    if let Some(opacity) = css.opacity {
        box_style.get_mut_paint().set_opacity(opacity);
    }
    if let Some(justify) = css.justify_content {
        box_style.get_mut_layout().set_justify_content(justify);
    }
    if let Some(align) = css.align_items {
        box_style.get_mut_layout().set_align_items(align);
    }
    let box_id: NodeId = tree.create_view(box_style);
    tree.append_child(parent, box_id);
    render_node_slice(
        tree,
        box_id,
        elem.children.as_slice(),
        inherited,
        rctx,
        depth,
    );
}

/// Renders an unordered (`<ul>`) or ordered (`<ol>`) HTML list with non-shrinking markers.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - List element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_list_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let ordered: bool = elem.tag == "ol";
    let list_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Padding(css.padding.unwrap_or(Edges::new(0.0, 0.0, 0.0, SPACE_SM)))
        Space::Gap(Length::Number(css.gap.unwrap_or(SPACE_XS)))
        Layout::Overflow(Overflow::Hidden)
    };
    let list_id: NodeId = tree.create_view(list_style);
    tree.append_child(parent, list_id);
    let mut item_num: usize = 1;
    for child in elem.children.iter() {
        if let HtmlNode::Element(li_elem) = child
            && li_elem.tag == "li"
        {
            let marker: Option<usize> = if ordered { Some(item_num) } else { None };
            item_num += 1;
            render_list_item(tree, list_id, li_elem, marker, inherited, rctx, depth);
        }
    }
}

/// Renders one `<li>` item with a non-shrinking bullet/ordinal marker and a wrapping body column.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent list container node.
/// - `&HtmlElement` - List item element.
/// - `Option<usize>` - Ordinal index for `<ol>` items, or `None` for `<ul>` bullets.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_list_item(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    ordinal: Option<usize>,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    if !rctx.try_reserve_node() {
        return;
    }
    let palette: ThemePalette = rctx.tokens.get_palette();
    let row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Layout::Overflow(Overflow::Hidden)
    };
    let row_id: NodeId = tree.create_view(row_style);
    tree.append_child(parent, row_id);
    let marker_text: String = match ordinal {
        Some(num) => format!("{num}."),
        None => HTML_BULLET_CHAR.to_string(),
    };
    if rctx.try_reserve_node() {
        let marker_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Text::Size(Length::Number(inherited.font_size))
            Text::LineHeight(LineHeight::Number(HTML_PREVIEW_LINE_HEIGHT))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(palette.get_muted_foreground())
        };
        let marker_id: NodeId = tree.create_text(marker_text, marker_style);
        tree.append_child(row_id, marker_id);
    }
    if rctx.try_reserve_node() {
        let body_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
        };
        let body_id: NodeId = tree.create_view(body_style);
        tree.append_child(row_id, body_id);
        let item_css: HtmlCssProps = rctx.resolve_css(elem);
        let item_ts: HtmlInlineTextStyle = inherited.with_css(&item_css, rctx.tokens);
        render_node_slice(
            tree,
            body_id,
            elem.children.as_slice(),
            item_ts,
            rctx,
            depth,
        );
    }
}

/// Renders a `<blockquote>` element with a themed left accent rail and soft surface fill.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Blockquote element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_blockquote_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let palette: ThemePalette = rctx.tokens.get_palette();
    let geometry: ThemeGeometry = rctx.tokens.get_geometry();
    let quote_surface: SurfaceColors = palette.surface(SurfaceRole::Muted);
    let quote_bg: Color = css.background.unwrap_or(quote_surface.get_bg());
    let quote_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_MD))
        Space::Padding(css.padding.unwrap_or(Edges::symmetric(SPACE_SM, SPACE_MD)))
        Paint::Background(quote_bg)
        Paint::Radius(Length::Number(css.border_radius.unwrap_or(geometry.get_radius_sm())))
        Layout::Overflow(Overflow::Hidden)
    };
    let quote_id: NodeId = tree.create_view(quote_style);
    tree.append_child(parent, quote_id);
    if rctx.try_reserve_node() {
        let rail_style: Style = style! {
            Width::Size(Length::Number(HTML_PREVIEW_QUOTE_BAR_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(palette.get_primary())
        };
        let rail_id: NodeId = tree.create_view(rail_style);
        tree.append_child(quote_id, rail_id);
    }
    if rctx.try_reserve_node() {
        let content_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
        };
        let content_id: NodeId = tree.create_view(content_style);
        tree.append_child(quote_id, content_id);
        let mut quote_ts: HtmlInlineTextStyle = inherited;
        if css.color.is_none() {
            let quote_fg: Color = if css.background.is_some() {
                palette.readable_foreground_on(quote_bg)
            } else {
                quote_surface.get_fg()
            };
            let _: &mut HtmlInlineTextStyle = quote_ts.set_color(quote_fg);
        }
        render_node_slice(
            tree,
            content_id,
            elem.children.as_slice(),
            quote_ts,
            rctx,
            depth,
        );
    }
}

/// Renders a `<pre>` (or `<pre><code>...</code></pre>`) block preserving whitespace and newlines.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Preformatted element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_pre_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let palette: ThemePalette = rctx.tokens.get_palette();
    let geometry: ThemeGeometry = rctx.tokens.get_geometry();
    let mut raw_text: String = String::new();
    collect_plain_text(elem.children.as_slice(), true, &mut raw_text, depth);
    let trimmed: &str = raw_text.trim_matches('\n');
    let bg: Color = css.background.unwrap_or(palette.get_muted());
    let fg: Color = css
        .color
        .unwrap_or_else(|| rctx.tokens.get_palette().readable_foreground_on(bg));
    let box_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Start)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Height::Max(Length::Number(HTML_PREVIEW_PRE_MAX_HEIGHT))
        Space::Padding(css.padding.unwrap_or(Edges::all(SPACE_SM)))
        Paint::Background(bg)
        Paint::Border(Border::new(1.0, palette.get_border()))
        Paint::Radius(Length::Number(css.border_radius.unwrap_or(geometry.get_radius_md())))
        Layout::Overflow(Overflow::Scroll)
    };
    let box_id: NodeId = tree.create_scroll_view(box_style);
    tree.append_child(parent, box_id);
    if !trimmed.is_empty() && rctx.try_reserve_node() {
        let code_style: Style = style! {
            Width::Min(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(css.font_size.unwrap_or(HTML_PREVIEW_CODE_FONT_SIZE)))
            Text::LineHeight(LineHeight::Number(HTML_PREVIEW_LINE_HEIGHT))
            Text::Color(fg)
            Text::Overflow(TextOverflow::Clip)
        };
        let txt_id: NodeId = tree.create_text(trimmed.to_string(), code_style);
        tree.append_child(box_id, txt_id);
    }
}

/// Renders an HTML `<table>` (`<thead>`, `<tbody>`, `<tfoot>`, `<tr>`, `<th>`, `<td>`) with non-overlapping clipped flex cells.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - Table element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_table_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let mut rows: Vec<(&HtmlElement, bool)> = Vec::new();
    collect_table_rows(elem.children.as_slice(), false, &mut rows);
    if rows.is_empty() {
        return;
    }
    let palette: ThemePalette = rctx.tokens.get_palette();
    let geometry: ThemeGeometry = rctx.tokens.get_geometry();
    let mut row_cells_list: Vec<(Vec<&HtmlElement>, bool)> = Vec::with_capacity(rows.len());
    let mut col_widths: Vec<f32> = Vec::new();
    for (tr_elem, in_thead) in rows.into_iter() {
        let mut cells: Vec<&HtmlElement> = Vec::new();
        for child in tr_elem.children.iter() {
            if let HtmlNode::Element(cell_elem) = child
                && (cell_elem.tag == "th" || cell_elem.tag == "td")
            {
                cells.push(cell_elem);
            }
        }
        if cells.is_empty() {
            continue;
        }
        for (col_idx, cell_elem) in cells.iter().enumerate() {
            let mut plain: String = String::new();
            collect_plain_text(cell_elem.children.as_slice(), false, &mut plain, depth);
            let char_len: usize = plain.trim().chars().count();
            let est_w: f32 = ((char_len as f32) * 7.5 + 24.0)
                .clamp(HTML_PREVIEW_TABLE_MIN_COL_W, HTML_PREVIEW_TABLE_MAX_COL_W);
            if col_idx >= col_widths.len() {
                col_widths.push(est_w);
            } else {
                col_widths[col_idx] = col_widths[col_idx].max(est_w);
            }
        }
        let is_header_row: bool =
            in_thead || cells.iter().all(|cell: &&HtmlElement| cell.tag == "th");
        row_cells_list.push((cells, is_header_row));
    }
    if row_cells_list.is_empty() {
        return;
    }
    let col_dividers_w: f32 = col_widths.len().saturating_sub(1) as f32;
    let total_min_w: f32 = col_widths.iter().copied().sum::<f32>() + col_dividers_w;
    let safe_total_w: f32 = (total_min_w - col_dividers_w).max(1.0);
    let scroll_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Start)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Height::Max(Length::Number(HTML_PREVIEW_TABLE_MAX_HEIGHT))
        Paint::Background(css.background.unwrap_or(palette.get_background()))
        Paint::Border(Border::new(1.0, palette.get_border()))
        Paint::Radius(Length::Number(css.border_radius.unwrap_or(geometry.get_radius_md())))
        Layout::Overflow(Overflow::Scroll)
    };
    let scroll_id: NodeId = tree.create_scroll_view(scroll_style);
    tree.append_child(parent, scroll_id);
    if !rctx.try_reserve_node() {
        return;
    }
    let table_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(total_min_w))
        Flex::Shrink(FlexFactor::None)
    };
    let table_id: NodeId = tree.create_view(table_style);
    tree.append_child(scroll_id, table_id);
    for (row_idx, (cells, is_header_row)) in row_cells_list.into_iter().enumerate() {
        if !rctx.try_reserve_node() {
            return;
        }
        if row_idx > 0 && rctx.try_reserve_node() {
            let div_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(palette.get_border())
            };
            let div_id: NodeId = tree.create_view(div_style);
            tree.append_child(table_id, div_id);
        }
        let row_bg: Color = if is_header_row {
            palette.get_muted()
        } else if row_idx % 2 == 1 {
            palette.get_card()
        } else {
            palette.get_background()
        };
        let row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(total_min_w))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Stretch)
            Paint::Background(row_bg)
            Layout::Overflow(Overflow::Hidden)
        };
        let row_id: NodeId = tree.create_view(row_style);
        tree.append_child(table_id, row_id);
        for (col_idx, cell_elem) in cells.into_iter().enumerate() {
            if col_idx > 0 && rctx.try_reserve_node() {
                let v_div_style: Style = style! {
                    Width::Size(Length::Number(1.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Background(palette.get_border())
                };
                let v_div_id: NodeId = tree.create_view(v_div_style);
                tree.append_child(row_id, v_div_id);
            }
            if !rctx.try_reserve_node() {
                return;
            }
            let cell_css: HtmlCssProps = rctx.resolve_css(cell_elem);
            let mut cell_ts: HtmlInlineTextStyle = inherited.with_css(&cell_css, rctx.tokens);
            if is_header_row || cell_elem.tag == "th" {
                cell_ts.weight = cell_css.font_weight.unwrap_or(FontWeight::SemiBold);
            }
            let cw: f32 = col_widths
                .get(col_idx)
                .copied()
                .unwrap_or(HTML_PREVIEW_TABLE_MIN_COL_W);
            let pct: f32 = (cw / safe_total_w) * 100.0;
            let cell_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::None)
                Width::Size(Length::Percent(pct))
                Width::Min(Length::Number(cw))
                Space::Padding(cell_css.padding.unwrap_or(Edges::symmetric(SPACE_XS, SPACE_SM)))
                Layout::Overflow(Overflow::Hidden)
            };
            let cell_id: NodeId = tree.create_view(cell_style);
            tree.append_child(row_id, cell_id);
            let mut segments: Vec<HtmlInlineSegment> = Vec::new();
            for cell_child in cell_elem.children.iter() {
                collect_inline_segments(cell_child, cell_ts, rctx, &mut segments, depth);
            }
            mount_inline_segments(tree, cell_id, segments, cell_ts, rctx);
        }
    }
}

/// Collects `<tr>` rows recursively from `<table>`, `<thead>`, `<tbody>`, and `<tfoot>` children.
///
/// # Arguments
///
/// - `&'a [HtmlNode]` - Child nodes of a table or table section.
/// - `bool` - Whether inside a `<thead>` section.
/// - `&mut Vec<(&'a HtmlElement, bool)>` - Output list of `(tr_element, is_thead)`.
fn collect_table_rows<'a>(
    nodes: &'a [HtmlNode],
    in_thead: bool,
    out: &mut Vec<(&'a HtmlElement, bool)>,
) {
    for node in nodes.iter() {
        if let HtmlNode::Element(elem) = node {
            match elem.tag.as_str() {
                "tr" => out.push((elem, in_thead)),
                "thead" => collect_table_rows(elem.children.as_slice(), true, out),
                HTML_TAG_TBODY | HTML_TAG_TFOOT => {
                    collect_table_rows(elem.children.as_slice(), false, out)
                }
                _ => {}
            }
        }
    }
}

/// Renders an HTML `<details>` disclosure block with a themed `<summary>` header and optional body.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - `<details>` element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_details_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let palette: ThemePalette = rctx.tokens.get_palette();
    let geometry: ThemeGeometry = rctx.tokens.get_geometry();
    let is_open: bool = elem.attr(HTML_ATTR_OPEN).is_some();
    let mut summary_text: String = String::new();
    let mut body_nodes: Vec<&HtmlNode> = Vec::new();
    let mut found_summary: bool = false;
    for child in elem.children.iter() {
        if !found_summary
            && let HtmlNode::Element(sub_elem) = child
            && sub_elem.tag == HTML_TAG_SUMMARY
        {
            found_summary = true;
            collect_plain_text(
                sub_elem.children.as_slice(),
                false,
                &mut summary_text,
                depth,
            );
            continue;
        }
        body_nodes.push(child);
    }
    let summary_label: String = if summary_text.trim().is_empty() {
        "Details".to_string()
    } else {
        summary_text.trim().to_string()
    };
    let box_bg: Color = css.background.unwrap_or(palette.get_muted());
    let box_fg: Color = css
        .color
        .unwrap_or_else(|| palette.readable_foreground_on(box_bg));
    let box_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(css.padding.unwrap_or(Edges::symmetric(SPACE_SM, SPACE_MD)))
        Paint::Background(box_bg)
        Paint::Border(Border::new(1.0, css.border_color.unwrap_or(palette.get_border())))
        Paint::Radius(Length::Number(css.border_radius.unwrap_or(geometry.get_radius_md())))
        Layout::Overflow(Overflow::Hidden)
    };
    let box_id: NodeId = tree.create_view(box_style);
    tree.append_child(parent, box_id);
    if rctx.try_reserve_node() {
        let head_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let head_row: NodeId = tree.create_view(head_row_style);
        tree.append_child(box_id, head_row);
        if rctx.try_reserve_node() {
            let glyph: &str = if is_open {
                HTML_DISCLOSURE_OPEN
            } else {
                HTML_DISCLOSURE_CLOSED
            };
            let glyph_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Text::Size(Length::Number(inherited.font_size))
                Text::Weight(FontWeight::Bold)
                Text::Color(palette.get_primary())
            };
            let glyph_id: NodeId = tree.create_text(glyph.to_string(), glyph_style);
            tree.append_child(head_row, glyph_id);
        }
        if rctx.try_reserve_node() {
            let lbl_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(inherited.font_size))
                Text::Weight(FontWeight::SemiBold)
                Text::LineHeight(LineHeight::Number(HTML_PREVIEW_LINE_HEIGHT))
                Text::Color(box_fg)
                Text::Overflow(TextOverflow::Wrap)
            };
            let lbl_id: NodeId = tree.create_text(summary_label, lbl_style);
            tree.append_child(head_row, lbl_id);
        }
    }
    if is_open && !body_nodes.is_empty() && rctx.try_reserve_node() {
        let body_col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
        };
        let body_col: NodeId = tree.create_view(body_col_style);
        tree.append_child(box_id, body_col);
        let mut body_ts: HtmlInlineTextStyle = inherited;
        if css.color.is_none() {
            let _: &mut HtmlInlineTextStyle = body_ts.set_color(box_fg);
        }
        let cloned_children: Vec<HtmlNode> = body_nodes.into_iter().cloned().collect();
        render_node_slice(
            tree,
            body_col,
            cloned_children.as_slice(),
            body_ts,
            rctx,
            depth,
        );
    }
}

/// Renders an HTML `<dl>` definition list with bold `<dt>` terms and indented `<dd>` descriptions.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - `<dl>` element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_definition_list(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let palette: ThemePalette = rctx.tokens.get_palette();
    let dl_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(css.gap.unwrap_or(SPACE_XS)))
        Layout::Overflow(Overflow::Hidden)
    };
    let dl_id: NodeId = tree.create_view(dl_style);
    tree.append_child(parent, dl_id);
    for child in elem.children.iter() {
        if let HtmlNode::Element(item_elem) = child {
            if item_elem.tag == "dt" {
                let item_css: HtmlCssProps = rctx.resolve_css(item_elem);
                let mut dt_ts: HtmlInlineTextStyle = inherited.with_css(&item_css, rctx.tokens);
                dt_ts.weight = item_css.font_weight.unwrap_or(FontWeight::SemiBold);
                render_paragraph_element(tree, dl_id, item_elem, &item_css, dt_ts, rctx, depth);
            } else if item_elem.tag == "dd" {
                if !rctx.try_reserve_node() {
                    return;
                }
                let item_css: HtmlCssProps = rctx.resolve_css(item_elem);
                let mut dd_ts: HtmlInlineTextStyle = inherited.with_css(&item_css, rctx.tokens);
                if item_css.color.is_none() {
                    dd_ts.color = palette.get_muted_foreground();
                }
                let dd_box_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Padding(Edges::new(0.0, 0.0, SPACE_XS, SPACE_MD))
                    Space::Gap(Length::Number(SPACE_XS))
                    Layout::Overflow(Overflow::Hidden)
                };
                let dd_box: NodeId = tree.create_view(dd_box_style);
                tree.append_child(dl_id, dd_box);
                render_node_slice(
                    tree,
                    dd_box,
                    item_elem.children.as_slice(),
                    dd_ts,
                    rctx,
                    depth,
                );
            }
        }
    }
}

/// Renders an HTML `<figure>` container with subtle border framing and inner spacing.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - `<figure>` element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `HtmlInlineTextStyle` - Inherited typography state.
/// - `&mut HtmlRenderContext` - Shared render context.
/// - `usize` - Remaining recursion depth budget.
fn render_figure_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    inherited: HtmlInlineTextStyle,
    rctx: &mut HtmlRenderContext,
    depth: usize,
) {
    let palette: ThemePalette = rctx.tokens.get_palette();
    let geometry: ThemeGeometry = rctx.tokens.get_geometry();
    let fig_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Padding(css.padding.unwrap_or(Edges::all(SPACE_SM)))
        Space::Gap(Length::Number(css.gap.unwrap_or(SPACE_XS)))
        Paint::Background(css.background.unwrap_or(palette.get_background()))
        Paint::Border(Border::new(1.0, css.border_color.unwrap_or(palette.get_border())))
        Paint::Radius(Length::Number(css.border_radius.unwrap_or(geometry.get_radius_md())))
        Layout::Overflow(Overflow::Hidden)
    };
    let fig_id: NodeId = tree.create_view(fig_style);
    tree.append_child(parent, fig_id);
    render_node_slice(
        tree,
        fig_id,
        elem.children.as_slice(),
        inherited,
        rctx,
        depth,
    );
}

/// Renders an HTML `<progress>` or `<meter>` bar natively with a themed track, fill bar, and percentage readout.
///
/// # Arguments
///
/// - `&mut SceneTree` - Target scene tree.
/// - `NodeId` - Parent container node.
/// - `&HtmlElement` - `<progress>` or `<meter>` element.
/// - `&HtmlCssProps` - Resolved CSS overrides.
/// - `&mut HtmlRenderContext` - Shared render context.
fn render_progress_element(
    tree: &mut SceneTree,
    parent: NodeId,
    elem: &HtmlElement,
    css: &HtmlCssProps,
    rctx: &mut HtmlRenderContext,
) {
    let palette: ThemePalette = rctx.tokens.get_palette();
    let max_val: f32 = elem
        .attr("max")
        .and_then(|raw: &str| raw.trim().parse::<f32>().ok())
        .filter(|val: &f32| val.is_finite() && *val > 0.0)
        .unwrap_or(100.0);
    let cur_val: f32 = elem
        .attr(HTML_ATTR_VALUE)
        .and_then(|raw: &str| raw.trim().parse::<f32>().ok())
        .filter(|val: &f32| val.is_finite() && *val >= 0.0)
        .unwrap_or(0.0);
    let pct: f32 = ((cur_val / max_val) * 100.0).clamp(0.0, 100.0);
    let row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let row_id: NodeId = tree.create_view(row_style);
    tree.append_child(parent, row_id);
    if rctx.try_reserve_node() {
        let track_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(40.0))
            Height::Size(Length::Number(HTML_PREVIEW_PROGRESS_HEIGHT))
            Paint::Background(css.background.unwrap_or(palette.get_muted()))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Layout::Overflow(Overflow::Hidden)
        };
        let track_id: NodeId = tree.create_view(track_style);
        tree.append_child(row_id, track_id);
        if pct > 0.0 && rctx.try_reserve_node() {
            let fill_style: Style = style! {
                Width::Size(Length::Percent(pct))
                Height::Size(Length::Percent(100.0))
                Paint::Background(css.color.unwrap_or(palette.get_primary()))
                Paint::Radius(Length::Number(RADIUS_PILL))
            };
            let fill_id: NodeId = tree.create_view(fill_style);
            tree.append_child(track_id, fill_id);
        }
    }
    if rctx.try_reserve_node() {
        let pct_label: String = format!("{:.0}%", pct);
        let lbl_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(palette.get_muted_foreground())
        };
        let lbl_id: NodeId = tree.create_text(pct_label, lbl_style);
        tree.append_child(row_id, lbl_id);
    }
}
