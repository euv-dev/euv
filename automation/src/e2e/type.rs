use super::*;

/// Single E2E attempt outcome tuple containing the attempt record, optional first failure, and event log.
pub type UiE2eAttemptOutcome = (
    UiE2eAttemptRecord,
    Option<UiE2eStepResultV1>,
    Vec<UiE2eEventLogEntry>,
);
