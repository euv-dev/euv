use super::*;

/// Canonical waveform string labels for `HapticStyle`.
impl HapticStyle {
    /// Returns the normalized platform-bridge string token for this haptic waveform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Haptic waveform style.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Normalized lowercase waveform token.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Light => HAPTIC_STYLE_LIGHT,
            Self::Medium => HAPTIC_STYLE_MEDIUM,
            Self::Heavy => HAPTIC_STYLE_HEAVY,
            Self::Selection => HAPTIC_STYLE_SELECTION,
            Self::Success => HAPTIC_STYLE_SUCCESS,
            Self::Warning => HAPTIC_STYLE_WARNING,
            Self::Error => HAPTIC_STYLE_ERROR,
        }
    }
}

/// Safe optional accessors for `LiveActivityContent`.
impl LiveActivityContent {
    /// Returns the optional progress percentage in `0..=100`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Live activity content reference.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Clamped progress percentage, if set.
    #[must_use]
    pub fn progress(&self) -> Option<u8> {
        let Self {
            progress_percent, ..
        } = self;
        progress_percent.map(|item_val: u8| item_val.min(100))
    }
}

/// Safe optional accessors for `SystemNotification`.
impl SystemNotification {
    /// Returns the optional app icon badge count.
    ///
    /// # Arguments
    ///
    /// - `&Self` - System notification reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Badge count if specified.
    #[must_use]
    pub fn badge(&self) -> Option<u32> {
        let Self { badge_count, .. } = self;
        *badge_count
    }
}

/// Platform-aware Dynamic Island, permissions, haptics, tray, sharing, and A11y dispatch for `PlatformServiceHub`.
impl PlatformServiceHub {
    /// Resolves the optimal live-activity presentation surface for `platform`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `IslandPresentationMode` - Native Dynamic Island or graceful platform fallback mode.
    #[must_use]
    pub const fn default_island_mode(platform: PlatformKind) -> IslandPresentationMode {
        match platform {
            PlatformKind::Ios => IslandPresentationMode::Compact,
            PlatformKind::IpadOs => IslandPresentationMode::LockScreen,
            PlatformKind::Android | PlatformKind::HarmonyOs | PlatformKind::Wearable => {
                IslandPresentationMode::FallbackNotification
            }
            PlatformKind::MacOs
            | PlatformKind::Windows
            | PlatformKind::Linux
            | PlatformKind::Web
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp
            | PlatformKind::Terminal
            | PlatformKind::TerminalCli
            | PlatformKind::Headless => IslandPresentationMode::FallbackStatusBar,
        }
    }

    /// Starts a Dynamic Island / Live Activity session on iOS/iPadOS or a graceful fallback on other platforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `String` - Unique activity identifier.
    /// - `LiveActivityContent` - Declarative compact, minimal, and expanded content payload.
    ///
    /// # Returns
    ///
    /// - `LiveActivityHandle` - Handle describing the active live activity and resolved presentation mode.
    pub fn start_live_activity(
        &mut self,
        activity_id: String,
        content: LiveActivityContent,
    ) -> LiveActivityHandle {
        let platform: PlatformKind = self.get_platform();
        let mode: IslandPresentationMode = Self::default_island_mode(platform);
        let handle: LiveActivityHandle =
            LiveActivityHandle::new(activity_id.clone(), platform, mode, content, true);
        self.get_mut_live_activities()
            .retain(|existing: &LiveActivityHandle| existing.get_activity_id() != &activity_id);
        self.get_mut_live_activities().push(handle.clone());
        let island_arg1: String = format_titled_notification_arg1(
            handle.get_content().get_title(),
            handle.get_content().get_target_route(),
        );
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_ISLAND,
            &island_arg1,
            handle.get_content().get_subtitle(),
        );
        handle
    }

    /// Updates an active Dynamic Island / Live Activity in place.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `&str` - Activity identifier.
    /// - `LiveActivityContent` - Updated content payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active session matching `activity_id` was updated.
    pub fn update_live_activity(
        &mut self,
        activity_id: &str,
        content: LiveActivityContent,
    ) -> bool {
        for item in self.get_mut_live_activities().iter_mut() {
            if item.get_activity_id() == activity_id && item.get_active() {
                item.set_content(content);
                return true;
            }
        }
        false
    }

    /// Ends an active Dynamic Island / Live Activity session.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `&str` - Activity identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active session was terminated.
    pub fn end_live_activity(&mut self, activity_id: &str) -> bool {
        for item in self.get_mut_live_activities().iter_mut() {
            if item.get_activity_id() == activity_id && item.get_active() {
                item.set_active(false);
                return true;
            }
        }
        false
    }

    /// Triggers a tactile haptic pulse when supported by the active platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `HapticStyle` - Requested tactile waveform.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when dispatched on a haptic-capable platform.
    pub fn trigger_haptic(&mut self, style: HapticStyle) -> bool {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let next: u64 = self.get_haptic_count().saturating_add(1);
            self.set_haptic_count(next);
            GuestSdkHost::host_haptic(AppGuestHostBridge::haptic_style_to_code(style));
            return true;
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let caps: PlatformCapabilities =
                PlatformCapabilities::for_platform(self.get_platform());
            if !caps.get_haptics() {
                return false;
            }
            let next: u64 = self.get_haptic_count().saturating_add(1);
            self.set_haptic_count(next);
            let _: bool = dispatch_native_action(NATIVE_ACTION_HAPTIC, style.as_str(), "");
            true
        }
    }

    /// Returns the native biometric authentication provider available on the active platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Service hub reference.
    ///
    /// # Returns
    ///
    /// - `BiometricKind` - Platform biometric authenticator kind.
    #[must_use]
    pub fn biometric_kind(&self) -> BiometricKind {
        match self.get_platform() {
            PlatformKind::Ios | PlatformKind::IpadOs => BiometricKind::FaceId,
            PlatformKind::MacOs => BiometricKind::TouchId,
            PlatformKind::Android | PlatformKind::HarmonyOs => BiometricKind::Fingerprint,
            PlatformKind::Windows => BiometricKind::WindowsHello,
            PlatformKind::Web => BiometricKind::Passkey,
            PlatformKind::Linux
            | PlatformKind::Wearable
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp
            | PlatformKind::Terminal
            | PlatformKind::TerminalCli
            | PlatformKind::Headless => BiometricKind::None,
        }
    }

    /// Installs or updates the desktop system tray / menu bar configuration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `SystemTrayConfig` - Tray icon tooltip, title, and menu items.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - `Ok(())` on desktop targets, or `Unsupported` on mobile/Web.
    pub fn configure_tray(&mut self, config: SystemTrayConfig) -> Result<(), PlatformError> {
        let caps: PlatformCapabilities = PlatformCapabilities::for_platform(self.get_platform());
        if !caps.get_system_tray() {
            return Err(PlatformError::Unsupported(format!(
                "System tray is unsupported on {}",
                self.get_platform().as_str()
            )));
        }
        let tooltip: String = config.get_tooltip().clone();
        let title: String = config.get_title().clone();
        self.set_tray(Some(config));
        let _: bool = dispatch_native_action(NATIVE_ACTION_TRAY, &tooltip, &title);
        Ok(())
    }

    /// Returns the active desktop tray configuration, if installed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Service hub reference.
    ///
    /// # Returns
    ///
    /// - `Option<&SystemTrayConfig>` - Configured tray metadata.
    #[must_use]
    pub fn tray_config(&self) -> Option<&SystemTrayConfig> {
        let Self { tray, .. } = self;
        tray.as_ref()
    }

    /// Dispatches a native OS notification and records it in telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `SystemNotification` - Notification payload.
    pub fn send_notification(&mut self, notification: SystemNotification) {
        let notify_arg1: String = format_titled_notification_arg1(
            notification.get_title(),
            notification.get_target_route(),
        );
        let bridge_ok: bool =
            dispatch_native_action(NATIVE_ACTION_NOTIFY, &notify_arg1, notification.get_body());
        if !bridge_ok {
            let _: bool = send_system_notification_fallback(
                notification.get_id(),
                notification.get_title(),
                notification.get_body(),
                notification.get_silent(),
                notification.get_target_route(),
            );
        }
        self.get_mut_notifications().push(notification);
    }

    /// Queues a screen reader accessibility live announcement and forwards it to the active native host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    /// - `String` - Message text to announce.
    /// - `A11yLiveRegion` - Politeness priority.
    pub fn announce_a11y(&mut self, message: String, politeness: A11yLiveRegion) {
        if message.trim().is_empty() || politeness == A11yLiveRegion::Off {
            return;
        }
        let _: bool =
            dispatch_native_action(NATIVE_ACTION_A11Y_ANNOUNCE, politeness.as_str(), &message);
        self.get_mut_announcements()
            .push(A11yAnnouncement::new(message, politeness));
    }

    /// Drains all queued live accessibility announcements awaiting platform-backend dispatch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable service hub.
    ///
    /// # Returns
    ///
    /// - `Vec<A11yAnnouncement>` - Drained announcements in FIFO order.
    pub fn drain_a11y_announcements(&mut self) -> Vec<A11yAnnouncement> {
        let queue: &mut Vec<A11yAnnouncement> = self.get_mut_announcements();
        if queue.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<A11yAnnouncement> = Vec::with_capacity(queue.len());
        out.append(queue);
        out
    }

    /// Resolves the native OS share sheet API descriptor for `payload`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Service hub reference.
    /// - `&SharePayload` - Share sheet title, text, and optional URL.
    ///
    /// # Returns
    ///
    /// - `Result<String, PlatformError>` - Native OS share dispatcher description.
    pub fn share(&self, payload: &SharePayload) -> Result<String, PlatformError> {
        let api: &str = match self.get_platform() {
            PlatformKind::Ios | PlatformKind::IpadOs => "UIActivityViewController",
            PlatformKind::MacOs => "NSSharingServicePicker",
            PlatformKind::Android => "android.content.Intent.ACTION_SEND",
            PlatformKind::HarmonyOs => SHARE_API_HARMONY,
            PlatformKind::Wearable => SHARE_API_WEARABLE,
            PlatformKind::MiniApp => SHARE_API_MINIAPP,
            PlatformKind::QuickApp => SHARE_API_QUICKAPP,
            PlatformKind::Terminal | PlatformKind::TerminalCli => SHARE_API_TERMINAL,
            PlatformKind::Windows => "Windows.ApplicationModel.DataTransfer.DataTransferManager",
            PlatformKind::Linux => "org.freedesktop.portal.OpenURI",
            PlatformKind::Web | PlatformKind::Headless => "navigator.share",
        };
        Ok(format!("{api}: {}", payload.get_title()))
    }

    /// Returns the canonical native OS file dialog API descriptor for the hub's active platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Service hub reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Platform-native file picker API name.
    #[must_use]
    pub const fn file_dialog_api(&self) -> &'static str {
        let Self { platform, .. } = *self;
        match platform {
            PlatformKind::MacOs => FILE_DIALOG_API_MACOS,
            PlatformKind::Ios | PlatformKind::IpadOs => FILE_DIALOG_API_IOS,
            PlatformKind::Windows => FILE_DIALOG_API_WINDOWS,
            PlatformKind::Linux => FILE_DIALOG_API_LINUX,
            PlatformKind::Android => FILE_DIALOG_API_ANDROID,
            PlatformKind::Web => FILE_DIALOG_API_WEB,
            PlatformKind::HarmonyOs => FILE_DIALOG_API_HARMONY,
            PlatformKind::Wearable
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp
            | PlatformKind::Terminal
            | PlatformKind::TerminalCli
            | PlatformKind::Headless => FILE_DIALOG_API_FALLBACK,
        }
    }

    /// Presents a native OS file or directory picker through the registered host bridge, returning a safe cancelled fallback when running headless.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Service hub reference.
    /// - `&FileDialogOptions` - Picker mode, title, default path, and extension filters.
    ///
    /// # Returns
    ///
    /// - `FileDialogResult` - Selected paths and canonical native API descriptor.
    #[must_use]
    pub fn present_file_dialog(&self, options: &FileDialogOptions) -> FileDialogResult {
        let api: &'static str = self.file_dialog_api();
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_FILE_DIALOG,
            options.get_title(),
            options.get_default_dir(),
        );
        if let Some(mut res) = dispatch_file_dialog_bridge(options) {
            if res.get_native_api().is_empty() {
                let _: &mut FileDialogResult = res.set_native_api(api.to_string());
            }
            return res;
        }
        FileDialogResult::new(Vec::new(), true, api.to_string())
    }
}

/// Non-panicking optional accessors for `WebViewNativeLifecycle`.
impl WebViewNativeLifecycle {
    /// Returns whether a deferred native WebView open is currently queued awaiting enter settle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - WebView native lifecycle state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while a deferred `(url, title)` target is staged.
    #[must_use]
    pub(crate) fn has_pending_open(&self) -> bool {
        let Self { pending_open, .. } = self;
        pending_open.is_some()
    }

    /// Returns the currently attached native WebView `(url, title)` target, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - WebView native lifecycle state reference.
    ///
    /// # Returns
    ///
    /// - `Option<&(String, String)>` - Attached native target reference.
    #[must_use]
    pub(crate) fn try_get_attached_target(&self) -> Option<&(String, String)> {
        let Self {
            attached_target, ..
        } = self;
        attached_target.as_ref()
    }

    /// Returns the last `(Rect, f32)` frame dispatched to the native host WebView, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - WebView native lifecycle state reference.
    ///
    /// # Returns
    ///
    /// - `Option<(Rect, f32)>` - Last dispatched native frame snapshot.
    #[must_use]
    pub(crate) fn try_get_last_native_frame(&self) -> Option<(Rect, f32)> {
        let Self {
            last_native_frame, ..
        } = self;
        *last_native_frame
    }
}

/// Static associated API wrappers on `SystemCapabilities`.
impl SystemCapabilities {
    /// Registers a platform-host native OS capability bridge (haptics, notifications, permissions, fullscreen, Dynamic Island).
    ///
    /// # Arguments
    ///
    /// - `fn(&str, &str, &str) -> bool` - Host callback handling `(kind, arg1, arg2)` and returning whether native OS execution succeeded.
    pub fn register_native_action_bridge(bridge: fn(&str, &str, &str) -> bool) {
        register_native_action_bridge(bridge)
    }

    /// Dispatches a native OS capability action `(kind, arg1, arg2)` to the registered host bridge, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Action category (`"haptic"`, `"notify"`, `"island"`, `"permission"`, `"fullscreen"`, `"protocol"`).
    /// - `&str` - Primary payload argument (e.g. title or permission key).
    /// - `&str` - Secondary payload argument (e.g. body or rationale).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when handled by an active native OS host bridge.
    pub fn dispatch_native_action(kind: &str, arg1: &str, arg2: &str) -> bool {
        dispatch_native_action(kind, arg1, arg2)
    }

    /// Copies `text` to the active OS or browser clipboard via direct platform hooks and any registered native action bridge.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text string to place on the system clipboard.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one native or host clipboard sink accepted `text`.
    pub fn write_clipboard(text: &str) -> bool {
        write_system_clipboard(text)
    }

    /// Updates the process-local clipboard fallback cache without invoking OS or DOM clipboard commands.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text string to store in the in-process fallback cache.
    pub fn cache_clipboard_text(text: &str) {
        cache_clipboard_text(text)
    }

    /// Clears the process-local clipboard fallback cache for isolated tests.
    pub fn clear_clipboard_cache() {
        clear_clipboard_cache()
    }

    /// Requests UTF-8 plain text from the host OS or browser clipboard asynchronously, invoking `on_ready` immediately on native targets and via `navigator.clipboard.readText()` with cache fallback on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `ClipboardReadCallback` - Callback receiving `Some(String)` when clipboard text is available, or `None` otherwise.
    pub fn request_clipboard(on_ready: ClipboardReadCallback) {
        request_system_clipboard(on_ready)
    }

    /// Validates that `url` is a safe external `http://` or `https://` URL without whitespace or control characters.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate external URL string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `url` has a valid `http://` or `https://` prefix, a non-empty host authority, and no control or whitespace characters.
    #[must_use]
    pub fn is_valid_external_url(url: &str) -> bool {
        is_valid_external_url(url)
    }

    /// Opens a validated `http://` or `https://` URL externally via the registered host bridge, browser `window.open`, or native desktop launcher.
    ///
    /// # Arguments
    ///
    /// - `&str` - External URL to open (`https://...` or `http://...`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the URL passed validation and was accepted by a host bridge or OS/browser launcher.
    pub fn open_external_url(url: &str) -> bool {
        open_external_url(url)
    }

    /// Emits or updates an OS notification-bar progress entry for long-running downloads and updates.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable notification identifier.
    /// - `&str` - Notification heading.
    /// - `&str` - Notification body text.
    /// - `Option<u8>` - Optional completion percentage (`0..=100`); `None` for indeterminate progress.
    /// - `bool` - `true` while ongoing; `false` when finished or failed.
    /// - `Option<&str>` - Optional deep-link URI navigated when the user taps the notification.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when dispatched or recorded in headless/test mode.
    pub fn notify_progress(
        id: &str,
        title: &str,
        body: &str,
        progress_percent: Option<u8>,
        ongoing: bool,
        target_route: Option<&str>,
    ) -> bool {
        send_progress_notification(id, title, body, progress_percent, ongoing, target_route)
    }

    /// Cancels an active progress notification identified by `id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable notification identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when cancellation was dispatched or recorded.
    pub fn cancel_progress_notification(id: &str) -> bool {
        cancel_progress_notification(id)
    }

    /// Launches the native OS installer for a downloaded local installer file.
    ///
    /// # Arguments
    ///
    /// - `&str` - Local path to a `.dmg`, `.pkg`, `.exe`, `.msi`, `.deb`, or `.apk` file.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the file exists, matches an allowed installer extension, and was handed off.
    pub fn install_local_package(path: &str) -> bool {
        install_local_package(path)
    }

    /// Returns the most recently emitted progress notification record, if any.
    ///
    /// # Returns
    ///
    /// - `Option<ProgressNotificationRecord>` - Latest recorded notification payload.
    #[must_use]
    pub fn last_progress_notification() -> Option<ProgressNotificationRecord> {
        safe_rwlock_read(&LAST_PROGRESS_NOTIFICATION).and_then(
            |guard: RwLockReadGuard<'_, Option<ProgressNotificationRecord>>| guard.clone(),
        )
    }

    /// Returns the most recently launched local installer path, if any.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Latest validated installer path.
    #[must_use]
    pub fn last_install_package_path() -> Option<String> {
        safe_rwlock_read(&LAST_INSTALL_PACKAGE_PATH)
            .and_then(|guard: RwLockReadGuard<'_, Option<String>>| guard.clone())
    }

    /// Dispatches an immediate embedded bottom-sheet WebView open/navigate request to any active native host bridge and records telemetry for simulator verification.
    ///
    /// # Arguments
    ///
    /// - `&str` - Validated `http://` or `https://` target URL.
    /// - `&str` - Sheet header title.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `url` passed validation and the WebView sheet state updated.
    pub fn open_webview_sheet_bridge(url: &str, title: &str) -> bool {
        open_webview_sheet_bridge(url, title)
    }

    /// Stages an embedded bottom-sheet WebView open request without blocking Frame 0, attaching the native host WebView once the half-sheet slide-up settles.
    ///
    /// # Arguments
    ///
    /// - `&str` - Validated `http://` or `https://` target URL.
    /// - `&str` - Sheet header title.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `url` passed validation and the deferred WebView open was staged.
    pub fn open_webview_sheet_bridge_deferred(url: &str, title: &str) -> bool {
        open_webview_sheet_bridge_deferred(url, title)
    }

    /// Cancels any pending deferred native WebView open when the half-sheet closes before settling.
    pub fn cancel_pending_webview_sheet_open() {
        cancel_pending_webview_sheet_open()
    }

    /// Synchronizes the screen-space logical viewport rectangle and opacity of the active embedded WebView sheet with the host overlay.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Screen-space logical viewport rectangle covering the embedded WebView content container.
    /// - `f32` - Effective composed opacity in `0.0..=1.0`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the geometry or opacity changed and was dispatched to the host overlay.
    pub fn sync_webview_sheet_frame(bounds: Rect, opacity: f32) -> bool {
        sync_webview_sheet_frame(bounds, opacity)
    }

    /// Reloads the active webpage inside any hosted native embedded bottom-sheet WebView.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active WebView target existed and a reload command was dispatched.
    pub fn reload_webview_sheet_bridge() -> bool {
        reload_webview_sheet_bridge()
    }

    /// Notifies any active native host bridge that the embedded bottom-sheet WebView was dismissed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when handled by an active native host bridge.
    pub fn close_webview_sheet_bridge() -> bool {
        close_webview_sheet_bridge()
    }

    /// Returns whether the native OS WebView has been attached for the active sheet session.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` once the native WebView has been opened/attached and not yet closed.
    #[must_use]
    pub fn is_webview_sheet_native_attached() -> bool {
        is_webview_sheet_native_attached()
    }

    /// Returns whether a deferred native WebView open is currently staged awaiting slide-up settle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while a deferred open is pending attachment.
    #[must_use]
    pub fn has_pending_webview_sheet_open() -> bool {
        has_pending_webview_sheet_open()
    }

    /// Returns cumulative `(native_open_count, native_frame_count, native_close_count)` dispatches emitted on this UI thread since the last history reset.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, u64)` - Tuple of `(open_dispatches, frame_dispatches, close_dispatches)`.
    #[must_use]
    pub fn webview_sheet_native_dispatch_counts() -> (u64, u64, u64) {
        webview_sheet_native_dispatch_counts()
    }

    /// Returns the most recently synchronized embedded WebView `(bounds, opacity)` frame, or `None` after close.
    ///
    /// # Returns
    ///
    /// - `Option<(Rect, f32)>` - Last dispatched embedded WebView viewport rectangle and opacity.
    #[must_use]
    pub fn last_webview_sheet_frame() -> Option<(Rect, f32)> {
        last_webview_sheet_frame()
    }

    /// Returns the most recently validated URL passed to `open_external_url` in this process.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Last external browser URL, if any.
    #[must_use]
    pub fn last_opened_external_url() -> Option<String> {
        last_opened_external_url()
    }

    /// Returns the currently active `(url, title)` pair opened via `open_webview_sheet_bridge`, or `None` after close.
    ///
    /// # Returns
    ///
    /// - `Option<(String, String)>` - Active WebView sheet URL and title, if open.
    #[must_use]
    pub fn active_webview_sheet_target() -> Option<(String, String)> {
        active_webview_sheet_target()
    }

    /// Clears recorded `open_external_url` and `open_webview_sheet_bridge` telemetry for isolated test runs.
    pub fn clear_link_action_history() {
        clear_link_action_history()
    }
}

/// Extended static associated API wrappers on `SystemCapabilities`.
impl SystemCapabilities {
    /// Registers an optional host callback providing live OS clipboard reads on embedded or mobile runtimes.
    ///
    /// # Arguments
    ///
    /// - `fn() -> Option<String>` - Host callback returning current UTF-8 clipboard text.
    pub fn register_clipboard_read_bridge(bridge: fn() -> Option<String>) {
        register_clipboard_read_bridge(bridge)
    }

    /// Clears any registered host clipboard read callback.
    pub fn clear_clipboard_read_bridge() {
        clear_clipboard_read_bridge()
    }

    /// Registers an optional host callback providing live OS light/dark theme detection.
    ///
    /// # Arguments
    ///
    /// - `fn() -> ThemeMode` - Host callback returning the current system appearance mode.
    pub fn register_theme_query_bridge(bridge: fn() -> ThemeMode) {
        register_theme_query_bridge(bridge)
    }

    /// Clears any registered host theme query callback.
    pub fn clear_theme_query_bridge() {
        clear_theme_query_bridge()
    }

    /// Registers an optional host callback presenting native OS open/save file dialogs.
    ///
    /// # Arguments
    ///
    /// - `FileDialogBridgeFn` - Host callback receiving `FileDialogOptions` and returning `FileDialogResult`.
    pub fn register_file_dialog_bridge(bridge: FileDialogBridgeFn) {
        register_file_dialog_bridge(bridge);
    }

    /// Clears any registered host file dialog bridge callback.
    pub fn clear_file_dialog_bridge() {
        clear_file_dialog_bridge();
    }

    /// Maps the Windows registry `AppsUseLightTheme` DWORD value into `ThemeMode`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Registry DWORD value (`0` denotes Dark mode, non-zero denotes Light mode).
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Resolved `ThemeMode::Dark` or `ThemeMode::Light`.
    #[must_use]
    pub const fn parse_windows_apps_use_light_theme(dword_value: u32) -> ThemeMode {
        parse_windows_apps_use_light_theme(dword_value)
    }

    /// Parses a Linux desktop theme string (such as `GTK_THEME`, `gsettings color-scheme`, or `gtk-theme`) into a `ThemeMode`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw theme hint string.
    ///
    /// # Returns
    ///
    /// - `Option<ThemeMode>` - Detected `Dark` or `Light` preference when recognized.
    #[must_use]
    pub fn parse_linux_theme_hint(raw_hint: &str) -> Option<ThemeMode> {
        parse_linux_theme_hint(raw_hint)
    }

    /// Parses a `COLORFGBG` (`"fg;bg"`) hint string into `ThemeMode` (`bg < 7` indicates dark background).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `COLORFGBG` environment string.
    ///
    /// # Returns
    ///
    /// - `Option<ThemeMode>` - Detected appearance mode when the background ANSI index parses cleanly.
    #[must_use]
    pub fn parse_colorfgbg_theme_hint(raw_value: &str) -> Option<ThemeMode> {
        parse_colorfgbg_theme_hint(raw_value)
    }

    /// Queries the active host OS light/dark appearance mode via registered bridge or native platform FFI.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Live OS light or dark appearance preference.
    #[must_use]
    pub fn query_system_theme_mode() -> ThemeMode {
        query_system_theme_mode()
    }

    /// Delivers asynchronous `guest-wasm` clipboard data to any awaiting callback and updates the local clipboard cache.
    ///
    /// # Arguments
    ///
    /// - `u64` - Host clipboard request handle ID.
    /// - `&str` - UTF-8 clipboard payload.
    pub(crate) fn deliver_guest_clipboard_data(request_id: u64, text: &str) {
        deliver_guest_clipboard_data(request_id, text);
    }
}
