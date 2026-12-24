/// Default primary allow action button label for `EuvPermissionPrompt`.
pub const PERMISSION_PROMPT_DEFAULT_ALLOW: &str = "Allow";

/// Default secondary decline action button label for `EuvPermissionPrompt`.
pub const PERMISSION_PROMPT_DEFAULT_DENY: &str = "Not Now";

/// Status badge label when permission has not yet been requested.
pub(crate) const PERM_STATUS_LABEL_NOT_DETERMINED: &str = "Pending";

/// Status badge label when permission is granted by the OS.
pub(crate) const PERM_STATUS_LABEL_GRANTED: &str = "Granted";

/// Status badge label when permission is denied by the user.
pub(crate) const PERM_STATUS_LABEL_DENIED: &str = "Denied";

/// Status badge label when permission is restricted by OS policy.
pub(crate) const PERM_STATUS_LABEL_RESTRICTED: &str = "Restricted";

/// Status badge label when permission is granted with limited scope.
pub(crate) const PERM_STATUS_LABEL_LIMITED: &str = "Limited";

/// Status badge label when permission is unsupported on the active platform.
pub(crate) const PERM_STATUS_LABEL_UNSUPPORTED: &str = "Unsupported";

/// Default permission display heading for camera access.
pub(crate) const PERM_TITLE_CAMERA: &str = "Camera Access";

/// Default permission display heading for microphone access.
pub(crate) const PERM_TITLE_MICROPHONE: &str = "Microphone Access";

/// Default permission display heading for foreground location access.
pub(crate) const PERM_TITLE_LOCATION: &str = "Location Access";

/// Default permission display heading for background location access.
pub(crate) const PERM_TITLE_LOCATION_ALWAYS: &str = "Background Location";

/// Default permission display heading for system notifications.
pub(crate) const PERM_TITLE_NOTIFICATIONS: &str = "Notifications";

/// Default permission display heading for photo library access.
pub(crate) const PERM_TITLE_PHOTOS: &str = "Photo Library";

/// Default permission display heading for contacts access.
pub(crate) const PERM_TITLE_CONTACTS: &str = "Contacts Access";

/// Default permission display heading for calendar access.
pub(crate) const PERM_TITLE_CALENDAR: &str = "Calendar Access";

/// Default permission display heading for Bluetooth access.
pub(crate) const PERM_TITLE_BLUETOOTH: &str = "Bluetooth Access";

/// Default permission display heading for biometric authentication.
pub(crate) const PERM_TITLE_BIOMETRICS: &str = "Biometric Auth";

/// Default permission display heading for local file storage access.
pub(crate) const PERM_TITLE_FILES: &str = "File Storage";

/// Default permission display heading for system clipboard read access.
pub(crate) const PERM_TITLE_CLIPBOARD: &str = "Clipboard Read";

/// Default permission display heading for motion sensor access.
pub(crate) const PERM_TITLE_MOTION: &str = "Motion Sensors";

/// Default permission display heading for local network discovery.
pub(crate) const PERM_TITLE_LOCAL_NET: &str = "Local Network";

/// Canonical lowercase permission token for camera.
pub(crate) const PERM_TOK_CAMERA: &str = "camera";

/// Canonical lowercase permission token for microphone.
pub(crate) const PERM_TOK_MICROPHONE: &str = "microphone";

/// Canonical lowercase permission token for foreground location.
pub(crate) const PERM_TOK_LOCATION: &str = "location";

/// Canonical lowercase permission token for background location.
pub(crate) const PERM_TOK_LOCATION_ALWAYS: &str = "location_always";

/// Canonical lowercase permission token for notifications.
pub(crate) const PERM_TOK_NOTIFICATIONS: &str = "notifications";

/// Canonical lowercase permission token for photo library.
pub(crate) const PERM_TOK_PHOTOS: &str = "photos";

/// Canonical lowercase permission token for contacts.
pub(crate) const PERM_TOK_CONTACTS: &str = "contacts";

/// Canonical lowercase permission token for calendar.
pub(crate) const PERM_TOK_CALENDAR: &str = "calendar";

/// Canonical lowercase permission token for Bluetooth.
pub(crate) const PERM_TOK_BLUETOOTH: &str = "bluetooth";

/// Canonical lowercase permission token for biometrics.
pub(crate) const PERM_TOK_BIOMETRICS: &str = "biometrics";

/// Canonical lowercase permission token for file storage.
pub(crate) const PERM_TOK_FILES: &str = "files";

/// Canonical lowercase permission token for clipboard read.
pub(crate) const PERM_TOK_CLIPBOARD: &str = "clipboard";

/// Canonical lowercase permission token for motion sensors.
pub(crate) const PERM_TOK_MOTION: &str = "motion";

/// Canonical lowercase permission token for local network.
pub(crate) const PERM_TOK_LOCAL_NET: &str = "local_network";

/// Canonical lowercase status token for `Granted`.
pub(crate) const PERM_STAT_GRANTED: &str = "granted";

/// Canonical lowercase status token for `Denied`.
pub(crate) const PERM_STAT_DENIED: &str = "denied";

/// Canonical lowercase status token for `Restricted`.
pub(crate) const PERM_STAT_RESTRICTED: &str = "restricted";

/// Canonical lowercase status token for `Limited`.
pub(crate) const PERM_STAT_LIMITED: &str = "limited";

/// Canonical lowercase status token for `Unsupported`.
pub(crate) const PERM_STAT_UNSUPPORTED: &str = "unsupported";
