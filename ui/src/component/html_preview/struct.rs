use super::*;

/// Parsed HTML element node holding a lowercase tag name, attribute pairs, and child nodes.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct HtmlElement {
    /// Lowercase tag name (`div`, `h1`, `table`, etc.).
    pub(crate) tag: String,
    /// Attribute `(name, value)` pairs with lowercase keys.
    pub(crate) attrs: Vec<(String, String)>,
    /// Ordered child DOM nodes.
    pub(crate) children: Vec<HtmlNode>,
}

/// Subset of CSS style declarations supported on HTML preview elements and `<style>` rules.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct HtmlCssProps {
    /// Foreground text color override.
    #[get(skip)]
    pub(crate) color: Option<Color>,
    /// Background fill color override.
    #[get(skip)]
    pub(crate) background: Option<Color>,
    /// Container inner padding override.
    #[get(skip)]
    pub(crate) padding: Option<Edges>,
    /// Corner radius override in logical pixels.
    #[get(skip)]
    pub(crate) border_radius: Option<f32>,
    /// Font size override in logical pixels.
    #[get(skip)]
    pub(crate) font_size: Option<f32>,
    /// Font weight override.
    #[get(skip)]
    pub(crate) font_weight: Option<FontWeight>,
    /// Text horizontal alignment override.
    #[get(skip)]
    pub(crate) text_align: Option<TextAlign>,
    /// Layout display mode override.
    #[get(skip)]
    pub(crate) display: Option<HtmlDisplay>,
    /// Explicit flex direction override when `display: flex`.
    #[get(skip)]
    pub(crate) flex_direction: Option<FlexDirection>,
    /// Spacing gap override in logical pixels.
    #[get(skip)]
    pub(crate) gap: Option<f32>,
    /// Container outer margin override.
    #[get(skip)]
    pub(crate) margin: Option<Edges>,
    /// Explicit border stroke color override.
    #[get(skip)]
    pub(crate) border_color: Option<Color>,
    /// Explicit border stroke width override in logical pixels.
    #[get(skip)]
    pub(crate) border_width: Option<f32>,
    /// Explicit italic style override.
    #[get(skip)]
    pub(crate) font_italic: Option<bool>,
    /// Explicit underline decoration override.
    #[get(skip)]
    pub(crate) text_underline: Option<bool>,
    /// Explicit strikethrough decoration override.
    #[get(skip)]
    pub(crate) text_strikethrough: Option<bool>,
    /// Explicit line-height multiplier override.
    #[get(skip)]
    pub(crate) line_height: Option<f32>,
    /// Explicit element opacity override (`0.0..=1.0`).
    #[get(skip)]
    pub(crate) opacity: Option<f32>,
    /// Explicit flex main-axis alignment override.
    #[get(skip)]
    pub(crate) justify_content: Option<JustifyContent>,
    /// Explicit flex cross-axis alignment override.
    #[get(skip)]
    pub(crate) align_items: Option<AlignItems>,
}

/// Single simple CSS rule extracted from an embedded `<style>` block.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct HtmlStyleRule {
    /// Lowercase trimmed selector (`h1`, `.card`, `#hero`, or `div.card`).
    pub(crate) selector: String,
    /// Parsed CSS property overrides for matching elements.
    pub(crate) props: HtmlCssProps,
}

/// Parsed HTML preview document combining top-level DOM nodes and embedded `<style>` rules.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct HtmlPreviewDocument {
    /// Top-level rendered DOM nodes (`<head>`, `<script>`, `<style>`, `<noscript>` stripped).
    pub(crate) nodes: Vec<HtmlNode>,
    /// Embedded CSS rules collected from `<style>` elements.
    pub(crate) style_rules: Vec<HtmlStyleRule>,
}

/// Inherited typography state propagated across nested inline HTML elements.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub(crate) struct HtmlInlineTextStyle {
    /// Active font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Active font weight.
    #[get(type(copy))]
    pub(crate) weight: FontWeight,
    /// Whether italic styling is enabled.
    #[get(type(copy))]
    pub(crate) italic: bool,
    /// Whether underline decoration is enabled.
    #[get(type(copy))]
    pub(crate) underline: bool,
    /// Whether strikethrough decoration is enabled.
    #[get(type(copy))]
    pub(crate) strikethrough: bool,
    /// Active foreground text color.
    #[get(type(copy))]
    pub(crate) color: Color,
    /// Optional inline highlight background color.
    #[get(skip)]
    pub(crate) background: Option<Color>,
    /// Active text alignment.
    #[get(type(copy))]
    pub(crate) align: TextAlign,
    /// Optional explicit line-height multiplier override.
    #[get(skip)]
    pub(crate) line_height: Option<f32>,
}

/// Shared rendering state passed through the HTML-to-SceneTree builder with O(1) indexed stylesheet lookup.
#[derive(Clone, Data, Debug)]
pub(crate) struct HtmlRenderContext {
    /// Active design-system theme tokens for Light and Dark modes.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Embedded CSS rules parsed from `<style>` blocks in source cascade order.
    pub(crate) rules: Vec<HtmlStyleRule>,
    /// Indices into `rules` keyed by lowercase tag name (`div`, `h1`, or `tag.class`).
    pub(crate) rules_by_tag: HashMap<String, Vec<usize>>,
    /// Indices into `rules` keyed by lowercase class name (`.card`).
    pub(crate) rules_by_class: HashMap<String, Vec<usize>>,
    /// Indices into `rules` keyed by lowercase element id (`#hero`).
    pub(crate) rules_by_id: HashMap<String, Vec<usize>>,
    /// Indices into `rules` for universal `*` rules.
    pub(crate) wildcard_rules: Vec<usize>,
    /// Running count of emitted scene nodes capped by `HTML_PREVIEW_MAX_NODES`.
    #[get(type(copy))]
    pub(crate) node_count: usize,
}
