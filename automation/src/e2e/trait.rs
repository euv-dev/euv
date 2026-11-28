use super::*;

/// Cross-platform E2E execution adapter contract separating shared flow semantics from platform-specific input/output capture.
pub trait UiE2ePlatformAdapter {
    /// Returns this adapter's platform, input/output capabilities, fidelity mode, and availability.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Adapter reference.
    ///
    /// # Returns
    ///
    /// - `UiE2eAdapterCapabilities` - Declared capabilities and host availability.
    fn capabilities(&self) -> UiE2eAdapterCapabilities;

    /// Executes `flow` via this platform adapter and returns an honest 4-state `UiE2ePlatformRunReport`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable adapter.
    /// - `&UiE2eFlowV1` - Versioned UI E2E flow specification.
    /// - `&UiE2eReplayer` - Configured E2E replayer policy (build tag, retries, secrets, fixtures).
    /// - `&str` - Unique execution run identifier.
    ///
    /// # Returns
    ///
    /// - `UiE2ePlatformRunReport` - Honest platform run report (`Pass`/`Fail`/`Inconclusive`/`Unsupported`).
    fn execute_flow(
        &mut self,
        flow: &UiE2eFlowV1,
        replayer: &UiE2eReplayer,
        run_id: &str,
    ) -> UiE2ePlatformRunReport;
}
