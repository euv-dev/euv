use super::*;

/// Pre-verified, pre-compiled artifact representation prepared exclusively on the background worker thread.
#[derive(Clone, Debug)]
pub enum WarmedArtifact {
    /// Parsed and ABI-validated executable WebAssembly module ready for zero-parse mounting.
    Wasm(Arc<WasmParsedModule>),
    /// Verified ABI v2 Full-App Guest WebAssembly binary routed directly into `GuestHotSwapManager`.
    GuestApp(Arc<Vec<u8>>),
    /// Deserialized and validated declarative UI subtree ready for store-channel mounting.
    Declarative(DynamicNodeSpec),
    /// Immutable verified asset bytes.
    Asset(Arc<Vec<u8>>),
}
