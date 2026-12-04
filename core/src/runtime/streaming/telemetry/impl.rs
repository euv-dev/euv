use super::*;

/// Lock-free snapshot capture for `StreamingTelemetryCounters`.
impl StreamingTelemetryCounters {
    /// Captures a consistent relaxed snapshot combined with the active memory ceilings.
    ///
    /// # Arguments
    ///
    /// - `usize` - Configured RAM budget ceiling in bytes.
    /// - `usize` - Configured VRAM budget ceiling in bytes.
    ///
    /// # Returns
    ///
    /// - `StreamingTelemetrySnapshot` - Point-in-time streaming telemetry snapshot.
    #[must_use]
    pub fn snapshot(
        &self,
        ram_budget_bytes: usize,
        vram_budget_bytes: usize,
    ) -> StreamingTelemetrySnapshot {
        let Self {
            active_jobs,
            coalesced_hits,
            cancelled_jobs,
            ram_used_bytes,
            vram_used_bytes,
            textures_mip_tail,
            textures_mid_mip,
            textures_full_res,
            evictions_to_mip_tail,
            decode_p99_us,
            vfs_syscalls_saved,
        } = self;
        StreamingTelemetrySnapshot {
            active_jobs: active_jobs.load(Ordering::Relaxed),
            coalesced_hits: coalesced_hits.load(Ordering::Relaxed),
            cancelled_jobs: cancelled_jobs.load(Ordering::Relaxed),
            ram_used_bytes: ram_used_bytes.load(Ordering::Relaxed),
            ram_budget_bytes,
            vram_used_bytes: vram_used_bytes.load(Ordering::Relaxed),
            vram_budget_bytes,
            textures_mip_tail: textures_mip_tail.load(Ordering::Relaxed),
            textures_mid_mip: textures_mid_mip.load(Ordering::Relaxed),
            textures_full_res: textures_full_res.load(Ordering::Relaxed),
            evictions_to_mip_tail: evictions_to_mip_tail.load(Ordering::Relaxed),
            decode_p99_us: decode_p99_us.load(Ordering::Relaxed),
            vfs_syscalls_saved: vfs_syscalls_saved.load(Ordering::Relaxed),
        }
    }
}
