use super::*;

/// Maps a `StreamPriority` lane enum to its `0..STREAM_PRIORITY_LANE_COUNT` array index.
///
/// # Arguments
///
/// - `StreamPriority` - Priority lane enum value.
///
/// # Returns
///
/// - `usize` - Zero-based lane index (`0 = Critical`, `3 = BackgroundLow`).
#[must_use]
pub(crate) fn stream_priority_lane_index(priority: StreamPriority) -> usize {
    match priority {
        StreamPriority::Critical => 0,
        StreamPriority::VisibleHigh => 1,
        StreamPriority::PrefetchMedium => 2,
        StreamPriority::BackgroundLow => 3,
    }
}

/// Converts an `.euvpak` archive entry category into a matching `StreamJobKind`.
///
/// # Arguments
///
/// - `EuvPakEntryKind` - Archive entry category stored in `.euvpak` TOC.
///
/// # Returns
///
/// - `StreamJobKind` - Equivalent streaming decode job kind.
#[must_use]
pub(crate) fn euvpak_kind_to_stream_job_kind(kind: EuvPakEntryKind) -> StreamJobKind {
    match kind {
        EuvPakEntryKind::RawBytes => StreamJobKind::RawBytes,
        EuvPakEntryKind::MeshEuv3d => StreamJobKind::MeshEuv3d,
        EuvPakEntryKind::TextureMip => StreamJobKind::TextureMip,
        EuvPakEntryKind::TextureMipTail => StreamJobKind::TextureMipTail,
        EuvPakEntryKind::Audio => StreamJobKind::Audio,
        EuvPakEntryKind::Font => StreamJobKind::Font,
        EuvPakEntryKind::ShaderCache => StreamJobKind::ShaderCache,
    }
}

/// Returns the higher residency tier between `left` and `right`.
///
/// # Arguments
///
/// - `TextureResidencyTier` - First residency tier candidate.
/// - `TextureResidencyTier` - Second residency tier candidate.
///
/// # Returns
///
/// - `TextureResidencyTier` - Higher-detail residency tier.
#[must_use]
pub(crate) fn max_residency_tier(
    left: TextureResidencyTier,
    right: TextureResidencyTier,
) -> TextureResidencyTier {
    if (right as u8) > (left as u8) {
        right
    } else {
        left
    }
}
