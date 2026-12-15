/// Execution priority tier for off-thread resource and media workloads isolated from the UI render thread.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ResourcePriority {
    /// Lowest-priority bulk work (disk scans, model/asset downloads, cache warming).
    Background = 0,
    /// Utility media priority (audio/TTS/STT playback, decoding, image/video asset loading).
    #[default]
    Media = 1,
    /// User-triggered off-thread work (immediate file reads, preview decoding) still isolated from UI rendering.
    Interactive = 2,
}
