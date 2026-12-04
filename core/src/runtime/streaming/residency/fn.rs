use super::*;

/// Computes the desired progressive `TextureResidencyTier` from projected screen coverage and camera distance.
///
/// # Arguments
///
/// - `f32` - Projected screen-space size in pixels.
/// - `f32` - Euclidean distance from camera to surface in meters.
/// - `bool` - Whether the texture is currently visible inside the view frustum.
///
/// # Returns
///
/// - `TextureResidencyTier` - Recommended progressive mipmap residency tier.
#[must_use]
pub(crate) fn target_tier_for_coverage(
    screen_coverage_px: f32,
    camera_distance: f32,
    visible: bool,
) -> TextureResidencyTier {
    if !visible {
        return TextureResidencyTier::MipTail;
    }
    if screen_coverage_px >= RESIDENCY_FULL_RES_COVERAGE_PX
        || (camera_distance <= RESIDENCY_FULL_RES_NEAR_DIST
            && screen_coverage_px >= RESIDENCY_FULL_RES_NEAR_COVERAGE_PX)
    {
        return TextureResidencyTier::FullRes;
    }
    if screen_coverage_px >= RESIDENCY_MID_MIP_COVERAGE_PX {
        return TextureResidencyTier::MidMip;
    }
    TextureResidencyTier::MipTail
}

/// Computes the GPU `minLodClamp` / `TEXTURE_BASE_LEVEL` corresponding to `tier` and `total_mip_levels`.
///
/// # Arguments
///
/// - `TextureResidencyTier` - Active texture residency tier.
/// - `u8` - Total allocated mipmap levels for the texture resource.
///
/// # Returns
///
/// - `u8` - Minimum resident mip level clamp (`0` = full resolution).
#[must_use]
pub(crate) fn min_lod_clamp_for_tier(tier: TextureResidencyTier, total_mip_levels: u8) -> u8 {
    let max_mip: u8 = total_mip_levels.saturating_sub(1);
    match tier {
        TextureResidencyTier::FullRes => 0,
        TextureResidencyTier::MidMip => max_mip / 2,
        TextureResidencyTier::MipTail | TextureResidencyTier::Unloaded => max_mip,
    }
}

/// Returns the VRAM footprint in bytes for `tier` given the texture's per-tier byte table.
///
/// # Arguments
///
/// - `TextureResidencyTier` - Target residency tier.
/// - `usize` - VRAM byte size at `MipTail`.
/// - `usize` - VRAM byte size at `MidMip`.
/// - `usize` - VRAM byte size at `FullRes`.
///
/// # Returns
///
/// - `usize` - VRAM bytes occupied at `tier`.
#[must_use]
pub(crate) fn tier_vram_bytes(
    tier: TextureResidencyTier,
    mip_tail_bytes: usize,
    mid_mip_bytes: usize,
    full_res_bytes: usize,
) -> usize {
    match tier {
        TextureResidencyTier::Unloaded => 0,
        TextureResidencyTier::MipTail => mip_tail_bytes,
        TextureResidencyTier::MidMip => mid_mip_bytes.max(mip_tail_bytes),
        TextureResidencyTier::FullRes => full_res_bytes.max(mid_mip_bytes).max(mip_tail_bytes),
    }
}

/// Returns the one-step demoted residency tier (`FullRes -> MidMip -> MipTail`).
///
/// # Arguments
///
/// - `TextureResidencyTier` - Current texture residency tier.
///
/// # Returns
///
/// - `Option<TextureResidencyTier>` - Next lower non-blank tier, or `None` if already at `MipTail`/`Unloaded`.
#[must_use]
pub(crate) fn demote_tier_one_step(tier: TextureResidencyTier) -> Option<TextureResidencyTier> {
    match tier {
        TextureResidencyTier::FullRes => Some(TextureResidencyTier::MidMip),
        TextureResidencyTier::MidMip => Some(TextureResidencyTier::MipTail),
        TextureResidencyTier::MipTail | TextureResidencyTier::Unloaded => None,
    }
}

/// Computes the 2-hand Clock-LRU scan-hand lead distance ahead of the eviction hand.
///
/// # Arguments
///
/// - `usize` - Current slot table capacity.
///
/// # Returns
///
/// - `usize` - Lead distance in slots (`>= 1`).
#[must_use]
pub(crate) fn clock_lead_distance(slot_count: usize) -> usize {
    (slot_count / 8).max(1)
}

/// Maps `StreamJobKind` to its corresponding `ResidencyAssetKind`.
///
/// # Arguments
///
/// - `StreamJobKind` - Streaming decode job category.
///
/// # Returns
///
/// - `ResidencyAssetKind` - Matching residency pool category.
#[must_use]
pub(crate) fn stream_job_to_residency_kind(kind: StreamJobKind) -> ResidencyAssetKind {
    match kind {
        StreamJobKind::TextureMip | StreamJobKind::TextureMipTail => ResidencyAssetKind::Texture,
        StreamJobKind::MeshEuv3d => ResidencyAssetKind::Mesh,
        StreamJobKind::Audio => ResidencyAssetKind::Audio,
        StreamJobKind::Font => ResidencyAssetKind::Font,
        StreamJobKind::ShaderCache => ResidencyAssetKind::ShaderCache,
        StreamJobKind::RawBytes => ResidencyAssetKind::RawBytes,
    }
}
