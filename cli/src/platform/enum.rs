use super::*;

/// High-level ecosystem category assigned to each concrete `euv` target platform.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum TargetCategory {
    /// Browser WebAssembly target.
    Web,
    /// Native desktop operating systems (`macos`, `windows`, `linux`).
    Desktop,
    /// Native mobile and simulator targets (`android`, `ios`, `ios-sim`, `ipad`, `ipad-sim`).
    Mobile,
    /// Terminal UI and non-interactive pipe CLI targets (`tui`, `cli`).
    Terminal,
    /// HarmonyOS / OpenHarmony native form factors.
    Harmony,
    /// Smartwatch and wearable ecosystems.
    Wearable,
    /// Super-app Mini-Program platforms.
    MiniApp,
    /// QuickApp Alliance and Huawei QuickApp ecosystems.
    QuickApp,
}
