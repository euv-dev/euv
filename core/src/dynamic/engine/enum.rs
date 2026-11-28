use super::*;

/// Pre-verified, pre-compiled artifact representation prepared exclusively on the background worker thread.
#[derive(Clone, Debug)]
pub enum WarmedArtifact {
    /// Parsed and ABI-validated executable WebAssembly module ready for zero-parse mounting.
    Wasm(Arc<WasmParsedModule>),
    /// Deserialized and validated declarative UI subtree ready for store-channel mounting.
    Declarative(DynamicNodeSpec),
    /// Immutable verified asset bytes.
    Asset(Arc<Vec<u8>>),
}
