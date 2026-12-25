/// Default TTL in milliseconds (`5000` ms) for cached live OS permission probes.
pub const PERMISSION_DEFAULT_CACHE_TTL_MS: u64 = 5_000;

/// HarmonyOS camera permission key.
pub(crate) const PERM_OHOS_CAMERA: &str = "ohos.permission.CAMERA";
/// HarmonyOS microphone permission key.
pub(crate) const PERM_OHOS_MICROPHONE: &str = "ohos.permission.MICROPHONE";
/// HarmonyOS approximate/foreground location permission key.
pub(crate) const PERM_OHOS_LOCATION: &str = "ohos.permission.LOCATION";
/// HarmonyOS background location permission key.
pub(crate) const PERM_OHOS_LOCATION_BG: &str = "ohos.permission.LOCATION_IN_BACKGROUND";
/// HarmonyOS notification permission key.
pub(crate) const PERM_OHOS_NOTIFICATIONS: &str = "ohos.permission.NOTIFICATION_CONTROLLER";
/// HarmonyOS image media library permission key.
pub(crate) const PERM_OHOS_PHOTOS: &str = "ohos.permission.READ_IMAGEVIDEO";
/// HarmonyOS contacts permission key.
pub(crate) const PERM_OHOS_CONTACTS: &str = "ohos.permission.READ_CONTACTS";
/// HarmonyOS calendar permission key.
pub(crate) const PERM_OHOS_CALENDAR: &str = "ohos.permission.READ_CALENDAR";
/// HarmonyOS Bluetooth permission key.
pub(crate) const PERM_OHOS_BLUETOOTH: &str = "ohos.permission.ACCESS_BLUETOOTH";
/// HarmonyOS biometric authentication permission key.
pub(crate) const PERM_OHOS_BIOMETRICS: &str = "ohos.permission.ACCESS_BIOMETRIC";
/// HarmonyOS file storage permission key.
pub(crate) const PERM_OHOS_STORAGE: &str = "ohos.permission.READ_MEDIA";
/// HarmonyOS pasteboard permission key.
pub(crate) const PERM_OHOS_CLIPBOARD: &str = "ohos.permission.READ_PASTEBOARD";
/// HarmonyOS body/motion sensors permission key.
pub(crate) const PERM_OHOS_SENSORS: &str = "ohos.permission.ACTIVITY_MOTION";
/// HarmonyOS local network permission key.
pub(crate) const PERM_OHOS_LOCAL_NET: &str = "ohos.permission.INTERNET";
/// MiniApp camera authorization scope.
pub(crate) const PERM_MINI_CAMERA: &str = "scope.camera";
/// MiniApp microphone authorization scope.
pub(crate) const PERM_MINI_RECORD: &str = "scope.record";
/// MiniApp location authorization scope.
pub(crate) const PERM_MINI_LOCATION: &str = "scope.userLocation";
/// MiniApp background location authorization scope.
pub(crate) const PERM_MINI_LOCATION_BG: &str = "scope.userLocationBackground";
/// MiniApp album/photos authorization scope.
pub(crate) const PERM_MINI_ALBUM: &str = "scope.writePhotosAlbum";
/// MiniApp Bluetooth authorization scope.
pub(crate) const PERM_MINI_BLUETOOTH: &str = "scope.bluetooth";
/// MiniApp generic sandbox permission key.
pub(crate) const PERM_MINI_SANDBOX: &str = "scope.sandbox";
/// QuickApp generic system feature permission key.
pub(crate) const PERM_QUICKAPP_FEATURE: &str = "quickapp.system.feature";
/// Terminal unsupported/none permission descriptor.
pub(crate) const PERM_TERMINAL_NONE: &str = "terminal.none";
