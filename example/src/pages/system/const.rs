pub(crate) const SYSTEM_TITLE: &str = "System Events & Lifecycle";
pub(crate) const SYSTEM_SUBTITLE: &str = "Normalized OS events, PageRetention::Freeze lifecycle log, and interactive keyboard / pointer telemetry.";
pub(crate) const SYS_EVENTS_CARD_TITLE: &str = "System Events & Lifecycle Monitor";
pub(crate) const SYS_EVENTS_CARD_SUB: &str = "Live normalized AppState, OS theme, network, keyboard, safe area, and Appear/Disappear hooks across all 7 targets.";
pub(crate) const BG_FREEZE_STATUS_FROZEN: &str = "FROZEN (0% CPU/GPU)";
pub(crate) const BG_FREEZE_STATUS_ACTIVE: &str = "ACTIVE";
pub(crate) const SYSTEM_BTN_SIM_LIFECYCLE: &str = "Sim Lifecycle";
pub(crate) const SYSTEM_BTN_SIM_BATTERY: &str = "Sim Battery";
pub(crate) const SYSTEM_BTN_SIM_THERMAL: &str = "Sim Thermal";
pub(crate) const SYSTEM_BTN_SIM_MEMORY: &str = "Sim Memory";
pub(crate) const SYSTEM_BTN_SIM_NETWORK: &str = "Sim Network";
pub(crate) const SYSTEM_BTN_CLEAR_LOG: &str = "Clear Event Log";
pub(crate) const SYSTEM_SIM_LIFECYCLE_ENTRY: &str = "Simulated(Lifecycle: Inactive -> Active)";
pub(crate) const SYSTEM_SIM_BATTERY_ENTRY: &str = "Simulated(Battery: LowPowerModeChanged(true))";
pub(crate) const SYSTEM_SIM_THERMAL_ENTRY: &str = "Simulated(Thermal: Nominal -> Fair)";
pub(crate) const SYSTEM_SIM_MEMORY_ENTRY: &str = "Simulated(MemoryWarning(Warning))";
pub(crate) const SYSTEM_SIM_NETWORK_ENTRY: &str = "Simulated(NetworkStatusChanged(Cellular))";
pub(crate) const SYSTEM_LOG_EMPTY: &str = "Event log cleared — trigger a real or simulated event.";
pub(crate) const SYSTEM_FREEZE_CARD_TITLE: &str = "PageRetention::Freeze Lifecycle Monitor";
pub(crate) const SYSTEM_FREEZE_CARD_SUB: &str =
    "Live lazy-mount, freeze, resume, and destroy counters with cached route retention states.";
pub(crate) const SYSTEM_CACHED_EMPTY: &str = "Cached Routes: / (Active)";
pub(crate) const SYSTEM_INPUT_CARD_TITLE: &str = "Interactive Keyboard & Pointer Telemetry Pad";
pub(crate) const SYSTEM_INPUT_CARD_SUB: &str = "Inspect live pointer coordinates, press states, and keyboard/IME input events via page-local signals.";
pub(crate) const SYSTEM_PAD_HINT: &str =
    "Click, press, or move pointer inside this pad to stream live pointer telemetry.";
pub(crate) const SYSTEM_PAD_IDLE: &str = "Idle";
pub(crate) const SYSTEM_PAD_PRESSED: &str = "Pressed";
pub(crate) const SYSTEM_PAD_HOVERED: &str = "Tracking";
pub(crate) const SYSTEM_KEY_NONE: &str = "None yet";
pub(crate) const SYSTEM_PHASE_ACTIVE: &str = "Active";
pub(crate) const SYSTEM_COORDS_ORIGIN: &str = "0, 0";
pub(crate) const SYSTEM_KEY_PLACEHOLDER: &str = "Type here to inspect keyboard / IME events...";
pub(crate) const SYSTEM_BTN_RESET_PAD: &str = "Reset Input Pad";
pub(crate) const SYSTEM_INPUT_LOG_EMPTY: &str =
    "No input telemetry captured yet — interact with the pad or input above.";
pub(crate) const SYSTEM_LOG_MAX: usize = 8;
pub(crate) const SYSTEM_INPUT_LOG_MAX: usize = 6;
