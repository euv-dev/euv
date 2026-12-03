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
}
