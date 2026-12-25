/// Adaptive display refresh-rate tier supporting 0 Hz zero-wakeup idle through 240 Hz pro-gaming displays.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RefreshRateTier {
    /// Static settled scene with zero timer wakeups (`0 Hz`).
    Idle0Hz,
    /// Power-constrained background or slow-ticker cadence (`30 Hz`).
    PowerSaver30Hz,
    /// Standard desktop/mobile VSync cadence (`60 Hz`).
    #[default]
    Standard60Hz,
    /// Smooth mid-tier OLED mobile cadence (`90 Hz`).
    Smooth90Hz,
    /// Apple ProMotion / LTPO high-refresh cadence (`120 Hz`).
    ProMotion120Hz,
    /// High-refresh desktop monitor cadence (`144 Hz`).
    Gaming144Hz,
    /// Ultra-low-latency esports / LTPO peak cadence (`240 Hz`).
    Ultra240Hz,
}
