use super::*;

/// Background staging compilation result produced by `StagedGuestModule::compile`.
pub(crate) type GuestStagingResult = Result<StagedGuestModule, GuestRuntimeError>;

/// Paired channel sender and receiver for off-thread guest WASM compilation.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type GuestStagingChannel = (Sender<GuestStagingResult>, Receiver<GuestStagingResult>);
