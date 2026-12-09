use super::*;

/// Summary accessors for `HotspotStressReport`.
impl HotspotStressReport {
    /// Returns the number of hotspot benchmark entries contained in this report.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the hotspot stress report.
    ///
    /// # Returns
    ///
    /// - `usize` - Total number of recorded benchmark entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_entries().len()
    }

    /// Returns `true` when this report contains zero benchmark entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the hotspot stress report.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `entries` is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_entries().is_empty()
    }
}
