use super::*;

/// Execution and formatting entrypoints for `ColdStartTtffReport`.
impl ColdStartTtffReport {
    /// Runs `iterations` cold-start time-to-first-frame cycles and summarizes stage quantiles.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of cold-start iterations to measure.
    ///
    /// # Returns
    ///
    /// - `Self` - Completed TTFF stage breakdown report.
    #[must_use]
    pub fn run(iterations: usize) -> Self {
        run_cold_start_ttff_report(iterations)
    }

    /// Formats this TTFF stage breakdown report into human-readable text.
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line formatted report text.
    #[must_use]
    pub fn format_text(&self) -> String {
        format_cold_start_ttff_report(self)
    }

    /// Serializes this TTFF stage breakdown report into JSON.
    ///
    /// # Returns
    ///
    /// - `String` - JSON representation of this report.
    #[must_use]
    pub fn to_json(&self) -> String {
        cold_start_ttff_to_json(self)
    }
}
