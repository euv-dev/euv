use super::*;

/// Session capability tier separating read-only runtime observation from interactive UI actions.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DevBridgeCapability {
    /// Permits read-only snapshots, queries, hit tests, A11y inspection, and coalesced observations only.
    #[default]
    ReadOnly,
    /// Permits read-only observation plus whitelisted interactive UI actions and E2E replay flows.
    ReadAndAct,
}

/// Decoded HTTP request routed off-thread into the bounded UI command queue.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[derive(Debug)]
pub(crate) enum BridgeWorkerRoute {
    /// Immediate response produced entirely on the background worker thread (e.g. OPTIONS, health, coalesced observation, or 400/401/403/429).
    Immediate {
        /// Raw pre-formatted HTTP/1.1 response payload.
        raw_http: String,
        /// Whether to increment `requests_served` upon completion.
        count_served: bool,
    },
    /// Typed AI Schema request queued to run on the UI thread within its frame budget.
    UiRequest(Box<AiSchemaRequest>),
}
