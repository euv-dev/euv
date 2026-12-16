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

    /// Runs the filtered hotspot stress suite and returns the structured report.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional substring filter selecting hotspot scenarios.
    ///
    /// # Returns
    ///
    /// - `Self` - Completed hotspot stress report.
    #[must_use]
    pub fn run_filtered(filter: Option<&str>) -> Self {
        run_filtered_hotspot_stress_suite(filter)
    }

    /// Formats this hotspot stress report into human-readable text.
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line formatted report text.
    #[must_use]
    pub fn format_text(&self) -> String {
        format_hotspot_stress_report(self)
    }

    /// Serializes this hotspot stress report into JSON.
    ///
    /// # Returns
    ///
    /// - `String` - JSON representation of this report.
    #[must_use]
    pub fn to_json(&self) -> String {
        hotspot_stress_to_json(self)
    }
}
