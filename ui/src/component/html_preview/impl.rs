use super::*;

impl HtmlElement {
    /// Looks up an attribute value by ASCII case-insensitive name.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Element to query.
    /// - `&str` - Attribute name to match.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Matching attribute value if present.
    pub(crate) fn attr(&self, key: &str) -> Option<&str> {
        for (attr_key, attr_val) in self.get_attrs().iter() {
            if attr_key.eq_ignore_ascii_case(key) {
                return Some(attr_val.as_str());
            }
        }
        None
    }

    /// Returns whether the element's `class` attribute contains the given whitespace-delimited class name.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Element to inspect.
    /// - `&str` - Target class token.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `class_name` is present in the element's `class` list.
    pub(crate) fn has_class(&self, class_name: &str) -> bool {
        let Some(classes) = self.attr(HTML_ATTR_CLASS) else {
            return false;
        };
        classes
            .split_ascii_whitespace()
            .any(|tok: &str| tok.eq_ignore_ascii_case(class_name))
    }
}

impl HtmlCssProps {
    /// Merges every `Some(...)` property from `other` onto `self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Destination property bag.
    /// - `&Self` - Higher-precedence property overrides.
    pub(crate) fn merge_from(&mut self, other: &Self) {
        if other.color.is_some() {
            let _: &mut Self = self.set_color(other.color);
        }
        if other.background.is_some() {
            let _: &mut Self = self.set_background(other.background);
        }
        if other.padding.is_some() {
            let _: &mut Self = self.set_padding(other.padding);
        }
        if other.border_radius.is_some() {
            let _: &mut Self = self.set_border_radius(other.border_radius);
        }
        if other.font_size.is_some() {
            let _: &mut Self = self.set_font_size(other.font_size);
        }
        if other.font_weight.is_some() {
            let _: &mut Self = self.set_font_weight(other.font_weight);
        }
        if other.text_align.is_some() {
            let _: &mut Self = self.set_text_align(other.text_align);
        }
        if other.display.is_some() {
            let _: &mut Self = self.set_display(other.display);
        }
        if other.flex_direction.is_some() {
            let _: &mut Self = self.set_flex_direction(other.flex_direction);
        }
        if other.gap.is_some() {
            let _: &mut Self = self.set_gap(other.gap);
        }
        if other.margin.is_some() {
            let _: &mut Self = self.set_margin(other.margin);
        }
        if other.border_color.is_some() {
            let _: &mut Self = self.set_border_color(other.border_color);
        }
        if other.border_width.is_some() {
            let _: &mut Self = self.set_border_width(other.border_width);
        }
        if other.font_italic.is_some() {
            let _: &mut Self = self.set_font_italic(other.font_italic);
        }
        if other.text_underline.is_some() {
            let _: &mut Self = self.set_text_underline(other.text_underline);
        }
        if other.text_strikethrough.is_some() {
            let _: &mut Self = self.set_text_strikethrough(other.text_strikethrough);
        }
        if other.line_height.is_some() {
            let _: &mut Self = self.set_line_height(other.line_height);
        }
        if other.opacity.is_some() {
            let _: &mut Self = self.set_opacity(other.opacity);
        }
        if other.justify_content.is_some() {
            let _: &mut Self = self.set_justify_content(other.justify_content);
        }
        if other.align_items.is_some() {
            let _: &mut Self = self.set_align_items(other.align_items);
        }
    }
}

impl HtmlInlineTextStyle {
    /// Builds the default body inline typography state from active `ThemeTokens`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Default body text style.
    pub(crate) fn from_tokens(tokens: ThemeTokens) -> Self {
        let palette: ThemePalette = tokens.get_palette();
        Self {
            font_size: HTML_PREVIEW_BODY_FONT_SIZE,
            weight: FontWeight::Normal,
            italic: false,
            underline: false,
            strikethrough: false,
            color: palette.get_foreground(),
            background: None,
            align: TextAlign::Left,
            line_height: None,
        }
    }

    /// Returns a copy with CSS property overrides applied.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base inline text style.
    /// - `&HtmlCssProps` - CSS overrides to merge.
    /// - `ThemeTokens` - Active theme tokens for automatic contrast resolution.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated inline text style.
    pub(crate) fn with_css(mut self, css: &HtmlCssProps, tokens: ThemeTokens) -> Self {
        if let Some(bg) = css.background {
            let _: &mut Self = self.set_background(Some(bg));
            if css.color.is_none() {
                let _: &mut Self = self.set_color(tokens.get_palette().readable_foreground_on(bg));
            }
        }
        if let Some(fg) = css.color {
            let _: &mut Self = self.set_color(fg);
        }
        if let Some(sz) = css.font_size {
            let _: &mut Self = self.set_font_size(sz);
        }
        if let Some(weight) = css.font_weight {
            let _: &mut Self = self.set_weight(weight);
        }
        if let Some(align) = css.text_align {
            let _: &mut Self = self.set_align(align);
        }
        if let Some(italic) = css.font_italic {
            let _: &mut Self = self.set_italic(italic);
        }
        if let Some(underline) = css.text_underline {
            let _: &mut Self = self.set_underline(underline);
        }
        if let Some(strikethrough) = css.text_strikethrough {
            let _: &mut Self = self.set_strikethrough(strikethrough);
        }
        if let Some(lh) = css.line_height {
            let _: &mut Self = self.set_line_height(Some(lh));
        }
        self
    }
}

impl HtmlRenderContext {
    /// Creates a new HTML preview render context with O(1) indexed stylesheet buckets and a zeroed node counter.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active design-system theme tokens.
    /// - `Vec<HtmlStyleRule>` - Parsed `<style>` rules.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized render context.
    pub(crate) fn new(tokens: ThemeTokens, rules: Vec<HtmlStyleRule>) -> Self {
        let mut rules_by_tag: HashMap<String, Vec<usize>> = HashMap::new();
        let mut rules_by_class: HashMap<String, Vec<usize>> = HashMap::new();
        let mut rules_by_id: HashMap<String, Vec<usize>> = HashMap::new();
        let mut wildcard_rules: Vec<usize> = Vec::new();
        for (idx, rule) in rules.iter().enumerate() {
            let sel: &str = rule.selector.as_str();
            if sel == "*" {
                wildcard_rules.push(idx);
            } else if let Some(id_name) = sel.strip_prefix('#') {
                rules_by_id
                    .entry(id_name.to_string())
                    .or_default()
                    .push(idx);
            } else if let Some(class_name) = sel.strip_prefix('.') {
                rules_by_class
                    .entry(class_name.to_string())
                    .or_default()
                    .push(idx);
            } else if let Some((tag_part, _)) = sel.split_once('.') {
                rules_by_tag
                    .entry(tag_part.to_string())
                    .or_default()
                    .push(idx);
            } else {
                rules_by_tag.entry(sel.to_string()).or_default().push(idx);
            }
        }
        Self {
            tokens,
            rules,
            rules_by_tag,
            rules_by_class,
            rules_by_id,
            wildcard_rules,
            node_count: 0,
        }
    }

    /// Reserves one node slot against `HTML_PREVIEW_MAX_NODES`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Render context.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when another scene node may be emitted.
    pub(crate) fn try_reserve_node(&mut self) -> bool {
        let cur_count: usize = self.get_node_count();
        if cur_count >= HTML_PREVIEW_MAX_NODES {
            return false;
        }
        let _: &mut Self = self.set_node_count(cur_count + 1);
        true
    }

    /// Resolves effective CSS properties for `elem` in O(1) indexed cascade order followed by inline `style="..."`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Render context carrying indexed stylesheet rules.
    /// - `&HtmlElement` - Element being styled.
    ///
    /// # Returns
    ///
    /// - `HtmlCssProps` - Merged CSS properties.
    pub(crate) fn resolve_css(&self, elem: &HtmlElement) -> HtmlCssProps {
        let mut resolved: HtmlCssProps = HtmlCssProps::default();
        let rules: &[HtmlStyleRule] = self.get_rules();
        if !rules.is_empty() {
            let mut matched_indices: Vec<usize> = Vec::new();
            let wildcard_rules: &[usize] = self.get_wildcard_rules();
            if !wildcard_rules.is_empty() {
                matched_indices.extend(wildcard_rules.iter().copied());
            }
            if let Some(tag_bucket) = self.get_rules_by_tag().get(elem.tag.as_str()) {
                for &rule_idx in tag_bucket.iter() {
                    if css_selector_matches(rules[rule_idx].selector.as_str(), elem) {
                        matched_indices.push(rule_idx);
                    }
                }
            }
            if let Some(classes) = elem.attr(HTML_ATTR_CLASS) {
                for class_tok in classes.split_ascii_whitespace() {
                    let lower_owned: String;
                    let lookup: &str =
                        if class_tok.bytes().all(|byte: u8| !byte.is_ascii_uppercase()) {
                            class_tok
                        } else {
                            lower_owned = class_tok.to_ascii_lowercase();
                            lower_owned.as_str()
                        };
                    if let Some(cls_bucket) = self.get_rules_by_class().get(lookup) {
                        matched_indices.extend(cls_bucket.iter().copied());
                    }
                }
            }
            if let Some(id_val) = elem.attr("id") {
                let lower_owned: String;
                let lookup: &str = if id_val.bytes().all(|byte: u8| !byte.is_ascii_uppercase()) {
                    id_val
                } else {
                    lower_owned = id_val.to_ascii_lowercase();
                    lower_owned.as_str()
                };
                if let Some(id_bucket) = self.get_rules_by_id().get(lookup) {
                    matched_indices.extend(id_bucket.iter().copied());
                }
            }
            if matched_indices.len() > 1 {
                matched_indices.sort_unstable();
                matched_indices.dedup();
            }
            for rule_idx in matched_indices.into_iter() {
                resolved.merge_from(&rules[rule_idx].props);
            }
        }
        if let Some(inline_css) = elem.attr("style") {
            let inline_props: HtmlCssProps = parse_css_declarations(inline_css);
            resolved.merge_from(&inline_props);
        }
        resolved
    }
}
