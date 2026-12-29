use super::*;

/// Summary helpers for `ParallelAbReport`.
impl ParallelAbReport {
    /// Returns the number of benchmark cases that passed all acceptance criteria.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of passing cases.
    #[must_use]
    pub fn passed_count(&self) -> usize {
        self.get_cases()
            .iter()
            .filter(|case: &&ParallelAbCaseResult| case.get_passed())
            .count()
    }

    /// Runs the filtered parallel CPU+GPU A/B suite and returns the structured report.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional substring filter selecting A/B scenarios.
    ///
    /// # Returns
    ///
    /// - `Self` - Completed parallel A/B report.
    #[must_use]
    pub fn run_filtered(filter: Option<&str>) -> Self {
        run_filtered_parallel_ab_suite(filter)
    }

    /// Formats this parallel A/B report into human-readable text.
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line formatted report text.
    #[must_use]
    pub fn format_text(&self) -> String {
        format_parallel_ab_report(self)
    }

    /// Serializes this parallel A/B report into JSON.
    ///
    /// # Returns
    ///
    /// - `String` - JSON representation of this report.
    #[must_use]
    pub fn to_json(&self) -> String {
        parallel_ab_report_to_json(self)
    }
}
