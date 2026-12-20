use super::*;

/// Background staging compilation result produced by `StagedGuestModule::compile`.
pub(crate) type GuestStagingResult = Result<StagedGuestModule, GuestRuntimeError>;

/// Paired channel sender and receiver for off-thread guest WASM compilation.
pub(crate) type GuestStagingChannel = (Sender<GuestStagingResult>, Receiver<GuestStagingResult>);
