use super::*;

/// Imperative listener callback invoked whenever `WasmDynamicManager` updates state, version, telemetry, or logs.
pub type WasmManagerChangeCallback = Rc<dyn Fn(&WasmManagerChange)>;
