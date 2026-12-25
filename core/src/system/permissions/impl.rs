use super::*;

/// Native OS manifest key and support queries for `SystemPermission`.
impl SystemPermission {
    /// Returns the canonical OS permission identifier for `platform`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - System permission category.
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Native Info.plist key, Android manifest permission, WinRT capability, XDG portal, or Web API name.
    #[must_use]
    pub const fn native_key(&self, platform: PlatformKind) -> &'static str {
        match platform {
            PlatformKind::MacOs | PlatformKind::Ios | PlatformKind::IpadOs => match *self {
                Self::Camera => "NSCameraUsageDescription",
                Self::Microphone => "NSMicrophoneUsageDescription",
                Self::LocationWhenInUse => "NSLocationWhenInUseUsageDescription",
                Self::LocationAlways => "NSLocationAlwaysAndWhenInUseUsageDescription",
                Self::Notifications => "UNUserNotificationCenter.requestAuthorization",
                Self::Photos => "NSPhotoLibraryUsageDescription",
                Self::Contacts => "NSContactsUsageDescription",
                Self::Calendar => "NSCalendarsUsageDescription",
                Self::Bluetooth => "NSBluetoothAlwaysUsageDescription",
                Self::Biometrics => "NSFaceIDUsageDescription",
                Self::FileStorage => "NSDocumentsFolderUsageDescription",
                Self::ClipboardRead => "UIPasteboard.general",
                Self::MotionSensors => "NSMotionUsageDescription",
                Self::LocalNetwork => "NSLocalNetworkUsageDescription",
            },
            PlatformKind::Android | PlatformKind::Wearable => match *self {
                Self::Camera => "android.permission.CAMERA",
                Self::Microphone => "android.permission.RECORD_AUDIO",
                Self::LocationWhenInUse => "android.permission.ACCESS_FINE_LOCATION",
                Self::LocationAlways => "android.permission.ACCESS_BACKGROUND_LOCATION",
                Self::Notifications => "android.permission.POST_NOTIFICATIONS",
                Self::Photos => "android.permission.READ_MEDIA_IMAGES",
                Self::Contacts => "android.permission.READ_CONTACTS",
                Self::Calendar => "android.permission.READ_CALENDAR",
                Self::Bluetooth => "android.permission.BLUETOOTH_CONNECT",
                Self::Biometrics => "android.permission.USE_BIOMETRIC",
                Self::FileStorage => "android.permission.READ_EXTERNAL_STORAGE",
                Self::ClipboardRead => "android.content.ClipboardManager",
                Self::MotionSensors => "android.permission.BODY_SENSORS",
                Self::LocalNetwork => "android.permission.NEARBY_WIFI_DEVICES",
            },
            PlatformKind::HarmonyOs => match *self {
                Self::Camera => PERM_OHOS_CAMERA,
                Self::Microphone => PERM_OHOS_MICROPHONE,
                Self::LocationWhenInUse => PERM_OHOS_LOCATION,
                Self::LocationAlways => PERM_OHOS_LOCATION_BG,
                Self::Notifications => PERM_OHOS_NOTIFICATIONS,
                Self::Photos => PERM_OHOS_PHOTOS,
                Self::Contacts => PERM_OHOS_CONTACTS,
                Self::Calendar => PERM_OHOS_CALENDAR,
                Self::Bluetooth => PERM_OHOS_BLUETOOTH,
                Self::Biometrics => PERM_OHOS_BIOMETRICS,
                Self::FileStorage => PERM_OHOS_STORAGE,
                Self::ClipboardRead => PERM_OHOS_CLIPBOARD,
                Self::MotionSensors => PERM_OHOS_SENSORS,
                Self::LocalNetwork => PERM_OHOS_LOCAL_NET,
            },
            PlatformKind::MiniApp => match *self {
                Self::Camera => PERM_MINI_CAMERA,
                Self::Microphone => PERM_MINI_RECORD,
                Self::LocationWhenInUse => PERM_MINI_LOCATION,
                Self::LocationAlways => PERM_MINI_LOCATION_BG,
                Self::Photos => PERM_MINI_ALBUM,
                Self::Bluetooth => PERM_MINI_BLUETOOTH,
                _ => PERM_MINI_SANDBOX,
            },
            PlatformKind::QuickApp => PERM_QUICKAPP_FEATURE,
            PlatformKind::Terminal | PlatformKind::TerminalCli => PERM_TERMINAL_NONE,
            PlatformKind::Windows => match *self {
                Self::Camera => "winrt.capability.webcam",
                Self::Microphone => "winrt.capability.microphone",
                Self::LocationWhenInUse | Self::LocationAlways => "winrt.capability.location",
                Self::Notifications => "winrt.capability.userNotificationListener",
                Self::Photos => "winrt.capability.picturesLibrary",
                Self::Contacts => "winrt.capability.contacts",
                Self::Calendar => "winrt.capability.appointments",
                Self::Bluetooth => "winrt.capability.bluetooth",
                Self::Biometrics => "Windows.Security.Credentials.UI.UserConsentVerifier",
                Self::FileStorage => "winrt.capability.broadFileSystemAccess",
                Self::ClipboardRead => "Windows.ApplicationModel.DataTransfer.Clipboard",
                Self::MotionSensors => "winrt.capability.activity",
                Self::LocalNetwork => "winrt.capability.privateNetworkClientServer",
            },
            PlatformKind::Linux => match *self {
                Self::Camera => "org.freedesktop.portal.Camera",
                Self::Microphone => "org.freedesktop.portal.Audio",
                Self::LocationWhenInUse | Self::LocationAlways => "org.freedesktop.portal.Location",
                Self::Notifications => "org.freedesktop.portal.Notification",
                Self::Photos | Self::FileStorage => "org.freedesktop.portal.FileChooser",
                Self::Contacts => "org.freedesktop.portal.Contacts",
                Self::Calendar => "org.freedesktop.portal.Calendar",
                Self::Bluetooth => "org.bluez.Adapter1",
                Self::Biometrics => "net.reactivated.Fprint.Device",
                Self::ClipboardRead => "org.freedesktop.portal.Clipboard",
                Self::MotionSensors => "net.hadess.SensorProxy",
                Self::LocalNetwork => "org.freedesktop.Avahi",
            },
            PlatformKind::Web | PlatformKind::Headless => match *self {
                Self::Camera => "camera",
                Self::Microphone => "microphone",
                Self::LocationWhenInUse | Self::LocationAlways => "geolocation",
                Self::Notifications => "notifications",
                Self::Photos | Self::FileStorage => "persistent-storage",
                Self::Contacts => "contacts",
                Self::Calendar => "calendar",
                Self::Bluetooth => "bluetooth",
                Self::Biometrics => "publickey-credentials-get",
                Self::ClipboardRead => "clipboard-read",
                Self::MotionSensors => "accelerometer",
                Self::LocalNetwork => "local-network-access",
            },
        }
    }

    /// Returns whether `platform` natively supports this permission category.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Permission category.
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when supported on `platform`.
    #[must_use]
    pub const fn is_supported_on(&self, platform: PlatformKind) -> bool {
        match platform {
            PlatformKind::Headless => !matches!(*self, Self::MotionSensors),
            PlatformKind::Linux => !matches!(*self, Self::MotionSensors),
            PlatformKind::Web => !matches!(*self, Self::LocationAlways | Self::Calendar),
            PlatformKind::Terminal | PlatformKind::TerminalCli => {
                matches!(
                    *self,
                    Self::FileStorage | Self::ClipboardRead | Self::LocalNetwork
                )
            }
            PlatformKind::MiniApp | PlatformKind::QuickApp => !matches!(
                *self,
                Self::Contacts | Self::Calendar | Self::Biometrics | Self::LocalNetwork
            ),
            PlatformKind::Wearable => {
                !matches!(*self, Self::Camera | Self::Photos | Self::FileStorage)
            }
            PlatformKind::MacOs
            | PlatformKind::Windows
            | PlatformKind::Ios
            | PlatformKind::IpadOs
            | PlatformKind::Android
            | PlatformKind::HarmonyOs => true,
        }
    }
}

/// Permission inspection and authorization request helpers for `PermissionManager`.
impl PermissionManager {
    /// Checks the current status of `permission` on `platform`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Permission manager reference.
    /// - `SystemPermission` - Permission category to query.
    /// - `PlatformKind` - Active platform kind.
    ///
    /// # Returns
    ///
    /// - `PermissionStatus` - Resolved authorization status.
    #[must_use]
    pub fn check(&self, permission: SystemPermission, platform: PlatformKind) -> PermissionStatus {
        if !permission.is_supported_on(platform) {
            return PermissionStatus::Unsupported;
        }
        self.get_statuses()
            .get(&permission)
            .copied()
            .unwrap_or(PermissionStatus::NotDetermined)
    }

    /// Records an OS-resolved `PermissionStatus` update for `permission`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable permission manager.
    /// - `SystemPermission` - Target permission category.
    /// - `PermissionStatus` - New authorization status.
    pub fn set_status(&mut self, permission: SystemPermission, status: PermissionStatus) {
        let _: Option<PermissionStatus> = self.get_mut_statuses().insert(permission, status);
    }

    /// Initiates a cross-platform permission request with a privacy rationale and returns its `PermissionDescriptor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable permission manager.
    /// - `SystemPermission` - Permission category to request.
    /// - `String` - Human-readable usage rationale shown in native permission prompts.
    /// - `PlatformKind` - Active platform kind.
    ///
    /// # Returns
    ///
    /// - `PermissionDescriptor` - Complete native key, rationale, and resulting status.
    pub fn request(
        &mut self,
        permission: SystemPermission,
        rationale: String,
        platform: PlatformKind,
    ) -> PermissionDescriptor {
        let native_key: String = permission.native_key(platform).to_string();
        let _: Option<String> = self
            .get_mut_rationales()
            .insert(permission, rationale.clone());
        let status: PermissionStatus = if !permission.is_supported_on(platform) {
            PermissionStatus::Unsupported
        } else {
            let current: PermissionStatus = self.check(permission, platform);
            if current == PermissionStatus::NotDetermined {
                if !self.get_pending_requests().contains(&permission) {
                    self.get_mut_pending_requests().push(permission);
                }
                let _: bool =
                    dispatch_native_action(NATIVE_ACTION_PERMISSION, &native_key, &rationale);
            }
            current
        };
        PermissionDescriptor::new(permission, platform, native_key, rationale, status)
    }

    /// Registers a native OS live permission status probe callback queried by `check_live`.
    ///
    /// # Arguments
    ///
    /// - `PermissionProbeBridgeFn` - Host callback returning live OS authorization status.
    pub fn register_probe_bridge(bridge: PermissionProbeBridgeFn) {
        EXTERNAL_PERMISSION_PROBE_BRIDGE.store(bridge as *mut (), Ordering::Release);
    }

    /// Clears any registered native OS permission status probe callback.
    pub fn clear_probe_bridge() {
        EXTERNAL_PERMISSION_PROBE_BRIDGE.store(null_mut(), Ordering::Release);
    }

    /// Queries the live OS authorization state for `permission` with bounded TTL caching, never fabricating `Granted` when `NotDetermined`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable permission manager.
    /// - `SystemPermission` - Permission category to check.
    /// - `PlatformKind` - Active execution platform.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `PermissionStatus` - Live or TTL-cached OS authorization status.
    pub fn check_live(
        &mut self,
        permission: SystemPermission,
        platform: PlatformKind,
        now_ms: u64,
    ) -> PermissionStatus {
        if !permission.is_supported_on(platform) {
            return PermissionStatus::Unsupported;
        }
        let ttl: u64 = if self.get_cache_ttl_ms() == 0 {
            PERMISSION_DEFAULT_CACHE_TTL_MS
        } else {
            self.get_cache_ttl_ms()
        };
        let Self {
            statuses,
            cached_at_ms,
            pending_requests,
            ..
        } = self;
        if let Some(&ts) = cached_at_ms.get(&permission)
            && now_ms.saturating_sub(ts) < ttl
            && let Some(&cached) = statuses.get(&permission)
        {
            return cached;
        }
        let raw_bridge: *mut () = EXTERNAL_PERMISSION_PROBE_BRIDGE.load(Ordering::Acquire);
        if !raw_bridge.is_null() {
            // SAFETY: `raw_bridge` is stored exclusively via `PermissionManager::register_probe_bridge`.
            let probe_fn: PermissionProbeBridgeFn = unsafe { transmute(raw_bridge) };
            if let Some(live_status) = probe_fn(permission, platform) {
                let _: Option<PermissionStatus> = statuses.insert(permission, live_status);
                let _: Option<u64> = cached_at_ms.insert(permission, now_ms);
                if live_status != PermissionStatus::NotDetermined {
                    pending_requests.retain(|p: &SystemPermission| *p != permission);
                }
                return live_status;
            }
        }
        statuses
            .get(&permission)
            .copied()
            .unwrap_or(PermissionStatus::NotDetermined)
    }

    /// Applies an authoritative OS authorization callback response for `permission`, clearing its pending request state and refreshing cache timestamp.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable permission manager.
    /// - `SystemPermission` - Permission category resolved by the OS.
    /// - `PermissionStatus` - Authoritative OS authorization outcome.
    /// - `u64` - Monotonic timestamp in milliseconds.
    pub fn complete_os_response(
        &mut self,
        permission: SystemPermission,
        status: PermissionStatus,
        now_ms: u64,
    ) {
        let Self {
            statuses,
            cached_at_ms,
            pending_requests,
            ..
        } = self;
        let _: Option<PermissionStatus> = statuses.insert(permission, status);
        let _: Option<u64> = cached_at_ms.insert(permission, now_ms);
        pending_requests.retain(|p: &SystemPermission| *p != permission);
    }

    /// Returns `true` when `permission` has an in-flight OS prompt awaiting user decision.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Permission manager reference.
    /// - `SystemPermission` - Permission category to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while awaiting OS authorization callback.
    #[must_use]
    pub fn is_request_pending(&self, permission: SystemPermission) -> bool {
        self.get_pending_requests().contains(&permission)
    }

    /// Clears cached live-probe timestamps so subsequent `check_live` calls re-query the OS bridge immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable permission manager.
    pub fn invalidate_cache(&mut self) {
        let Self { cached_at_ms, .. } = self;
        cached_at_ms.clear();
    }
}
