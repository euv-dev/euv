use super::*;

/// Bitmask helpers mapping each `EuvUiPart` slot to its presence bit inside `EuvPartStyles::mask`.
impl EuvUiPart {
    /// Returns the single-bit mask identifying this sub-part slot inside `EuvPartStyles::mask`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Semantic sub-part slot.
    ///
    /// # Returns
    ///
    /// - `u64` - Single-bit presence mask (`1u64 << bit`).
    #[inline(always)]
    #[must_use]
    pub(crate) const fn bit_mask(self) -> u64 {
        let bit: u32 = match self {
            Self::Root => 0,
            Self::Container => 1,
            Self::Header => 2,
            Self::Title => 3,
            Self::Subtitle => 4,
            Self::Description => 5,
            Self::Body => 6,
            Self::Content => 7,
            Self::Footer => 8,
            Self::Label => 9,
            Self::Text => 10,
            Self::Icon => 11,
            Self::Leading => 12,
            Self::Trailing => 13,
            Self::Prefix => 14,
            Self::Suffix => 15,
            Self::Trigger => 16,
            Self::Input => 17,
            Self::Placeholder => 18,
            Self::Track => 19,
            Self::Thumb => 20,
            Self::Fill => 21,
            Self::Indicator => 22,
            Self::Handle => 23,
            Self::Overlay => 24,
            Self::Backdrop => 25,
            Self::Panel => 26,
            Self::Dialog => 27,
            Self::Menu => 28,
            Self::Popover => 29,
            Self::List => 30,
            Self::Group => 31,
            Self::Row => 32,
            Self::Cell => 33,
            Self::Column => 34,
            Self::Item => 35,
            Self::ActiveItem => 36,
            Self::ItemHover => 37,
            Self::Badge => 38,
            Self::Tag => 39,
            Self::Avatar => 40,
            Self::CloseButton => 41,
            Self::Action => 42,
            Self::Actions => 43,
            Self::Toolbar => 44,
            Self::Sidebar => 45,
            Self::Separator => 46,
            Self::Divider => 47,
            Self::LineNumber => 48,
            Self::Code => 49,
            Self::Quote => 50,
            Self::Link => 51,
            Self::Tooltip => 52,
            Self::Empty => 53,
            Self::Error => 54,
            Self::Helper => 55,
            Self::FocusRing => 56,
            Self::Custom(_) => 63,
        };
        1_u64 << bit
    }
}

/// Fluent sub-part style collection and reactive visual override helpers for `EuvPartStyles`.
impl EuvPartStyles {
    /// Creates an empty `EuvPartStyles` map with zero heap allocation.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty sub-part style map.
    #[inline(always)]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            mask: 0,
        }
    }

    /// Inserts or merges a `Style` override for `part` fluently and returns `self`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source sub-part style map.
    /// - `EuvUiPart` - Target semantic sub-part slot.
    /// - `Style` - Style override merged onto `part`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated sub-part style map.
    #[must_use]
    pub fn with(mut self, part: EuvUiPart, style: Style) -> Self {
        let _: &mut Self = self.set(part, style);
        self
    }

    /// Inserts or merges a `Style` override for `part` in place.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable sub-part style map reference.
    /// - `EuvUiPart` - Target semantic sub-part slot.
    /// - `Style` - Style override merged onto `part`.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable sub-part style map reference for chaining.
    pub fn set(&mut self, part: EuvUiPart, style: Style) -> &mut Self {
        let bit: u64 = part.bit_mask();
        let next_mask: u64 = self.get_mask() | bit;
        let _: &mut Self = self.set_mask(next_mask);
        let entries: &mut Vec<(EuvUiPart, Style)> = self.get_mut_entries();
        if let Some((_, existing)) = entries
            .iter_mut()
            .find(|(slot, _): &&mut (EuvUiPart, Style)| *slot == part)
        {
            *existing = (*existing).merge(style);
        } else {
            entries.push((part, style));
        }
        self
    }

    /// Looks up the merged `Style` override configured for `part`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sub-part style map reference.
    /// - `EuvUiPart` - Target semantic sub-part slot.
    ///
    /// # Returns
    ///
    /// - `Option<Style>` - Configured override style for `part`, or `None`.
    #[inline(always)]
    #[must_use]
    pub fn get(&self, part: EuvUiPart) -> Option<Style> {
        if (self.get_mask() & part.bit_mask()) == 0 {
            return None;
        }
        self.get_entries()
            .iter()
            .find(|(slot, _): &&(EuvUiPart, Style)| *slot == part)
            .map(|(_, style): &(EuvUiPart, Style)| *style)
    }

    /// Returns `true` when no sub-part style overrides are configured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sub-part style map reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when zero entries exist.
    #[inline(always)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_mask() == 0
    }

    /// Applies any configured override for `part` on top of `base`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sub-part style map reference.
    /// - `EuvUiPart` - Target semantic sub-part slot.
    /// - `Style` - Default component sub-part style.
    ///
    /// # Returns
    ///
    /// - `Style` - Merged style with `part` overrides applied when present.
    #[inline(always)]
    #[must_use]
    pub fn apply(&self, part: EuvUiPart, base: Style) -> Style {
        if (self.get_mask() & part.bit_mask()) == 0 {
            return base;
        }
        base.with_overrides(self.get(part))
    }

    /// Applies `EuvUiPart::Root` followed by an optional top-level `root_override` on top of `base`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sub-part style map reference.
    /// - `Style` - Default component root style.
    /// - `Option<Style>` - Optional top-level `style` prop override taking precedence over `EuvUiPart::Root`.
    ///
    /// # Returns
    ///
    /// - `Style` - Combined root style.
    #[inline(always)]
    #[must_use]
    pub fn apply_root(&self, base: Style, root_override: Option<Style>) -> Style {
        let with_part: Style = self.apply(EuvUiPart::Root, base);
        if root_override.is_none() {
            return with_part;
        }
        with_part.with_overrides(root_override)
    }

    /// Merges all entries from `other` on top of `self` and returns the combined map.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base sub-part style map.
    /// - `Self` - Higher-precedence sub-part style map merged on top.
    ///
    /// # Returns
    ///
    /// - `Self` - Merged sub-part style map.
    #[must_use]
    pub fn merge_other(mut self, other: Self) -> Self {
        for (part, style) in other.get_entries().iter().copied() {
            let _: &mut Self = self.set(part, style);
        }
        self
    }

    /// Combines `EuvUiPart::Root` and an optional top-level `root_override` into a single `Option<Style>`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sub-part style map reference.
    /// - `Option<Style>` - Optional top-level `style` prop override.
    ///
    /// # Returns
    ///
    /// - `Option<Style>` - Effective combined root override, or `None` when neither is configured.
    #[must_use]
    pub(crate) fn root_override(&self, root_override: Option<Style>) -> Option<Style> {
        match (self.get(EuvUiPart::Root), root_override) {
            (Some(part_root), Some(top)) => Some(part_root.merge(top)),
            (Some(part_root), None) => Some(part_root),
            (None, Some(top)) => Some(top),
            (None, None) => None,
        }
    }

    /// Combines two ordered optional overrides (`first`, then `second`) into a single `Option<Style>`.
    ///
    /// # Arguments
    ///
    /// - `Option<Style>` - Lower-precedence optional style override.
    /// - `Option<Style>` - Higher-precedence optional style override.
    ///
    /// # Returns
    ///
    /// - `Option<Style>` - Combined optional override style.
    #[must_use]
    pub(crate) fn combine_optional(first: Option<Style>, second: Option<Style>) -> Option<Style> {
        match (first, second) {
            (Some(a), Some(b)) => Some(a.merge(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    /// Re-applies customized paint properties from `custom` onto `paint` after a reactive theme or state refresh.
    ///
    /// # Arguments
    ///
    /// - `&mut PaintStyle` - Target mutable paint style just updated by a reactive theme or state effect.
    /// - `Option<Style>` - Optional caller-supplied override style to preserve.
    pub(crate) fn reapply_paint_overrides(paint: &mut PaintStyle, custom: Option<Style>) {
        let Some(ov) = custom else {
            return;
        };
        let cp: PaintStyle = ov.get_paint();
        let dp: PaintStyle = PaintStyle::default();
        if let Some(bg) = cp.background_color() {
            let _: &mut PaintStyle = paint.set_background(Some(bg));
        }
        if let Some(grad) = cp.background_gradient() {
            let _: &mut PaintStyle = paint.set_gradient(Some(grad));
        }
        if cp.get_border() != dp.get_border() {
            let _: &mut PaintStyle = paint.set_border(cp.get_border());
        }
        if cp.get_radius() != dp.get_radius() {
            let _: &mut PaintStyle = paint.set_radius(cp.get_radius());
        }
        if let Some(shadow) = cp.box_shadow() {
            let _: &mut PaintStyle = paint.set_shadow(Some(shadow));
        }
        if let Some(ring) = cp.focus_ring_border() {
            let _: &mut PaintStyle = paint.set_focus_ring(Some(ring));
        }
        if cp.get_opacity() != dp.get_opacity() {
            let _: &mut PaintStyle = paint.set_opacity(cp.get_opacity());
        }
    }

    /// Re-applies customized typography properties from `custom` onto `text` after a reactive theme or state refresh.
    ///
    /// # Arguments
    ///
    /// - `&mut TextStyle` - Target mutable typography style just updated by a reactive theme or state effect.
    /// - `Option<Style>` - Optional caller-supplied override style to preserve.
    pub(crate) fn reapply_text_overrides(text: &mut TextStyle, custom: Option<Style>) {
        let Some(ov) = custom else {
            return;
        };
        let ct: TextStyle = ov.get_text();
        let dt: TextStyle = TextStyle::default();
        if ct.get_color() != dt.get_color() {
            let _: &mut TextStyle = text.set_color(ct.get_color());
        }
        if ct.get_font_size() != dt.get_font_size() {
            let _: &mut TextStyle = text.set_font_size(ct.get_font_size());
        }
        if ct.get_weight() != dt.get_weight() {
            let _: &mut TextStyle = text.set_weight(ct.get_weight());
        }
        if ct.get_family() != dt.get_family() {
            let _: &mut TextStyle = text.set_family(ct.get_family());
        }
        if ct.get_line_height() != dt.get_line_height() {
            let _: &mut TextStyle = text.set_line_height(ct.get_line_height());
        }
        if ct.get_letter_spacing() != dt.get_letter_spacing() {
            let _: &mut TextStyle = text.set_letter_spacing(ct.get_letter_spacing());
        }
        if ct.get_align() != dt.get_align() {
            let _: &mut TextStyle = text.set_align(ct.get_align());
        }
        if ct.get_overflow() != dt.get_overflow() {
            let _: &mut TextStyle = text.set_overflow(ct.get_overflow());
        }
        if ct.get_italic() != dt.get_italic() {
            let _: &mut TextStyle = text.set_italic(ct.get_italic());
        }
        if ct.get_underline() != dt.get_underline() {
            let _: &mut TextStyle = text.set_underline(ct.get_underline());
        }
        if ct.get_strikethrough() != dt.get_strikethrough() {
            let _: &mut TextStyle = text.set_strikethrough(ct.get_strikethrough());
        }
    }

    /// Re-applies customized paint and typography properties from `custom` onto `style` without disturbing layout visibility.
    ///
    /// # Arguments
    ///
    /// - `&mut Style` - Target mutable style updated by a reactive effect.
    /// - `Option<Style>` - Optional caller-supplied override style to preserve.
    pub(crate) fn reapply_visual_overrides(style: &mut Style, custom: Option<Style>) {
        Self::reapply_paint_overrides(style.get_mut_paint(), custom);
        Self::reapply_text_overrides(style.get_mut_text(), custom);
    }

    /// Merges the effective root override onto an already-mounted `SceneNode` in place when present.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Target mounted node handle.
    /// - `Option<Style>` - Optional override style to merge onto `node`.
    pub(crate) fn apply_override_to_tree_node(
        tree: &mut SceneTree,
        node_id: NodeId,
        override_style: Option<Style>,
    ) {
        let Some(ov) = override_style else {
            return;
        };
        if let Some(node) = tree.get_node_mut(node_id) {
            let merged: Style = node.get_style().merge(ov);
            let _: &mut SceneNode = node.set_style(merged);
            tree.mark_dirty(node_id, DIRTY_LAYOUT | DIRTY_PAINT);
        }
    }
}
