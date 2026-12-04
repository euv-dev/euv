use super::*;

/// Selects the deterministic least-recently-used unpinned `Ready` slot contributing to the requested budget domains.
///
/// # Arguments
///
/// - `&[Option<AssetSlotEntry>]` - Active asset slot table.
/// - `bool` - Whether candidate must release CPU RAM bytes.
/// - `bool` - Whether candidate must release GPU VRAM bytes.
///
/// # Returns
///
/// - `Option<usize>` - Slot index with minimum `(last_access_tick, slot_id)`, or `None` if no unpinned match exists.
#[must_use]
pub(crate) fn select_lru_eviction_slot(
    entries: &[Option<AssetSlotEntry>],
    need_ram: bool,
    need_vram: bool,
) -> Option<usize> {
    let mut best_slot: Option<usize> = None;
    let mut best_tick: u64 = u64::MAX;
    for (slot_index, slot_opt) in entries.iter().enumerate() {
        let Some(entry) = slot_opt else {
            continue;
        };
        if entry.get_state() != AssetLoadState::Ready || entry.get_pinned() {
            continue;
        }
        let frees_ram: bool = need_ram && entry.get_ram_bytes() > 0;
        let frees_vram: bool = need_vram && entry.get_vram_bytes() > 0;
        if !frees_ram && !frees_vram {
            continue;
        }
        let tick: u64 = entry.get_last_access_tick();
        if best_slot.is_none() || tick < best_tick {
            best_tick = tick;
            best_slot = Some(slot_index);
        }
    }
    best_slot
}

/// Releases all `ResourceAccountant` records associated with `entry`, optionally deferring GPU VRAM handles to a fence.
///
/// # Arguments
///
/// - `&AssetSlotEntry` - Asset slot entry being released or evicted.
/// - `&mut ResourceAccountant` - Resource accountant receiving release notifications.
/// - `bool` - When `true`, leaves the GPU VRAM handle alive for `mark_owner_destroyed` fence tracking.
pub(crate) fn release_entry_accounting(
    entry: &AssetSlotEntry,
    accountant: &mut ResourceAccountant,
    defer_vram_for_fence: bool,
) {
    let task_handle: u64 = entry.get_task_account_handle();
    if task_handle != 0 {
        let _: bool = accountant.release_resource(TrackedResourceKind::AsyncTask, task_handle);
    }
    let ram_handle: u64 = entry.get_ram_account_handle();
    if ram_handle != 0 {
        let _: bool = accountant.release_resource(TrackedResourceKind::CacheAllocation, ram_handle);
    }
    let vram_handle: u64 = entry.get_vram_account_handle();
    if vram_handle != 0 && !defer_vram_for_fence {
        let _: bool = accountant.release_resource(TrackedResourceKind::GpuTexture, vram_handle);
    }
}
