use super::*;

/// Resolved platform-specific permission metadata and current authorization status.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct PermissionDescriptor {
    /// Requested unified permission category.
    #[get(type(copy))]
    pub(crate) permission: SystemPermission,
    /// Active target platform.
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Native OS manifest key, Info.plist key, WinRT capability, Portal interface, or Web permission name.
    pub(crate) native_key: String,
    /// User-facing privacy rationale string.
    pub(crate) usage_rationale: String,
    /// Current resolved authorization state.
    #[get(type(copy))]
    pub(crate) status: PermissionStatus,
}

/// Cross-platform system permission manager tracking OS authorization state, TTL cache timestamps, and privacy rationales.
#[derive(Clone, Data, Debug, Default, New)]
pub struct PermissionManager {
    /// Cached or bridged permission statuses keyed by `SystemPermission`.
    #[new(skip)]
    pub(crate) statuses: HashMap<SystemPermission, PermissionStatus>,
    /// Declared user-facing usage rationales keyed by `SystemPermission`.
    #[new(skip)]
    pub(crate) rationales: HashMap<SystemPermission, String>,
    /// TTL in milliseconds governing when `check_live` re-queries the native OS permission probe (`0` = default 5000ms).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) cache_ttl_ms: u64,
    /// Last live OS probe timestamps in milliseconds keyed by `SystemPermission`.
    #[new(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cached_at_ms: HashMap<SystemPermission, u64>,
    /// In-flight permission prompts awaiting an asynchronous OS authorization callback.
    #[new(skip)]
    pub(crate) pending_requests: Vec<SystemPermission>,
}
