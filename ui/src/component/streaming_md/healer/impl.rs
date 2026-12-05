use super::*;

/// Convenience inspection methods on `HealedMarkdownTail`.
impl HealedMarkdownTail {
    /// Returns `true` if any streaming repair rule modified or annotated the tail.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Healed tail metadata.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one unclosed construct was healed.
    #[must_use]
    pub fn any_healed(&self) -> bool {
        self.get_is_open_code_fence()
            || self.get_is_open_display_math()
            || self.get_is_open_inline_math()
            || self.get_is_thinking_open()
            || self.get_healed_table()
            || self.get_healed_link_or_image()
            || self.get_healed_inline_emphasis()
    }
}
