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
        let Some(classes) = self.attr("class") else {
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
        self
    }
}

impl HtmlRenderContext {
    /// Creates a new HTML preview render context with a zeroed node counter.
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
        Self {
            tokens,
            rules,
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

    /// Resolves effective CSS properties for `elem` by cascading `<style>` rules followed by inline `style="..."`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Render context carrying stylesheet rules.
    /// - `&HtmlElement` - Element being styled.
    ///
    /// # Returns
    ///
    /// - `HtmlCssProps` - Merged CSS properties.
    pub(crate) fn resolve_css(&self, elem: &HtmlElement) -> HtmlCssProps {
        let mut resolved: HtmlCssProps = HtmlCssProps::default();
        for rule in self.get_rules().iter() {
            if css_selector_matches(rule.selector.as_str(), elem) {
                resolved.merge_from(&rule.props);
            }
        }
        if let Some(inline_css) = elem.attr("style") {
            let inline_props: HtmlCssProps = parse_css_declarations(inline_css);
            resolved.merge_from(&inline_props);
        }
        resolved
    }
}
