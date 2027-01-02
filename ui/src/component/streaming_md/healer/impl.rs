use super::*;

/// Convenience inspection methods on `HealedMarkdownTail`.
impl HealedMarkdownTail {
    /// Deterministically heals an unfinalized streaming Markdown tail into syntactically closed Markdown.
    ///
    /// # Arguments
    ///
    /// - `&str` - Unfinalized active Markdown tail buffer.
    ///
    /// # Returns
    ///
    /// - `Self` - Syntactically balanced Markdown tail and structured open-construct flags.
    #[must_use]
    pub fn heal(tail: &str) -> Self {
        heal_streaming_markdown(tail)
    }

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
