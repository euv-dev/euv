use super::*;

/// Synchronous handoff for the explicit native-open API only.
pub(crate) type OpenResultChannel = (
    SyncSender<Result<(), AudioOutputError>>,
    Receiver<Result<(), AudioOutputError>>,
);

/// Native device thread and its startup slot, kept together until the late worker exits.
pub(super) type LatePcmWorker = (JoinHandle<()>, SemaphorePermit<'static>);

/// One-shot ownership handoff used only after a native open times out.
pub(super) type LatePcmChannel = (SyncSender<LatePcmWorker>, Receiver<LatePcmWorker>);
