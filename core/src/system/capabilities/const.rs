/// Native action kind for tactile haptic feedback.
pub const NATIVE_ACTION_HAPTIC: &str = "haptic";
/// Native action kind for OS notifications.
pub const NATIVE_ACTION_NOTIFY: &str = "notify";
/// Native action kind for Dynamic Island / Live Activity updates.
pub const NATIVE_ACTION_ISLAND: &str = "island";
/// Native action kind for OS runtime permission prompts.
pub const NATIVE_ACTION_PERMISSION: &str = "permission";
/// Native action kind for immersive fullscreen toggling.
pub const NATIVE_ACTION_FULLSCREEN: &str = "fullscreen";
/// Native action kind for custom URI protocol registration confirmation.
pub const NATIVE_ACTION_PROTOCOL: &str = "protocol";
/// Native action kind for OS soft-keyboard / IME visibility synchronization.
pub const NATIVE_ACTION_IME: &str = "ime";
/// Native action argument instructing the host OS to display the system soft keyboard / IME.
pub const IME_ACTION_SHOW: &str = "show";
/// Native action argument instructing the host OS to dismiss the system soft keyboard / IME.
pub const IME_ACTION_HIDE: &str = "hide";
/// Native action kind for displaying a brief bottom system toast / snackbar prompt.
pub const NATIVE_ACTION_TOAST: &str = "toast";
/// Native action kind for requesting graceful OS application termination (e.g. Android `Activity.finish()`).
pub const NATIVE_ACTION_EXIT: &str = "exit";
/// Native action kind for reading or writing the host OS system clipboard.
pub const NATIVE_ACTION_CLIPBOARD: &str = "clipboard";
/// Native action kind for opening an external `http://` or `https://` URL in the system browser.
pub const NATIVE_ACTION_OPEN_URL: &str = "open_url";
/// Native action kind for presenting or dismissing an embedded bottom-sheet WebView.
pub const NATIVE_ACTION_WEBVIEW: &str = "webview";
/// Native action kind for updating or cancelling an ongoing OS notification-bar progress entry.
pub const NATIVE_ACTION_NOTIFY_PROGRESS: &str = "notify_progress";
/// Native action kind for launching a downloaded local OS installer package (`.apk`, `.dmg`, `.exe`, `.deb`).
pub const NATIVE_ACTION_INSTALL_PACKAGE: &str = "install_package";
/// Action verb closing an active native bottom-sheet WebView.
pub const WEBVIEW_ACTION_CLOSE: &str = "close";
/// Action verb synchronizing an active native bottom-sheet WebView viewport geometry and opacity.
pub const WEBVIEW_ACTION_FRAME: &str = "frame";
/// Action verb reloading the active webpage inside a native bottom-sheet WebView.
pub const WEBVIEW_ACTION_RELOAD: &str = "reload";
/// Native action kind for desktop system tray / menu bar updates.
pub const NATIVE_ACTION_TRAY: &str = "tray";
/// Native action kind for presenting native OS file/directory picker dialogs.
pub const NATIVE_ACTION_FILE_DIALOG: &str = "file_dialog";
/// Native action kind for scheduling or cancelling OS background tasks.
pub const NATIVE_ACTION_BG_TASK: &str = "bg_task";
/// Native action kind for synchronizing secrets with OS Keychain / Keystore / Credential Manager.
pub const NATIVE_ACTION_KEYCHAIN: &str = "keychain";
/// Native action kind for synchronizing and persisting the active root surface background color (`arg1 = RRGGBB`, `arg2 = "1"|"0"` dark luminance) to eliminate cold-start flashes.
pub const NATIVE_ACTION_LAUNCH_BG: &str = "launch_bg";

/// Haptic waveform label for `HapticStyle::Light`.
pub(crate) const HAPTIC_STYLE_LIGHT: &str = "light";
/// Haptic waveform label for `HapticStyle::Medium`.
pub(crate) const HAPTIC_STYLE_MEDIUM: &str = "medium";
/// Haptic waveform label for `HapticStyle::Heavy`.
pub(crate) const HAPTIC_STYLE_HEAVY: &str = "heavy";
/// Haptic waveform label for `HapticStyle::Selection`.
pub(crate) const HAPTIC_STYLE_SELECTION: &str = "selection";
/// Haptic waveform label for `HapticStyle::Success`.
pub(crate) const HAPTIC_STYLE_SUCCESS: &str = "success";
/// Haptic waveform label for `HapticStyle::Warning`.
pub(crate) const HAPTIC_STYLE_WARNING: &str = "warning";
/// Haptic waveform label for `HapticStyle::Error`.
pub(crate) const HAPTIC_STYLE_ERROR: &str = "error";
/// Native file dialog API descriptor for macOS AppKit.
pub(crate) const FILE_DIALOG_API_MACOS: &str = "NSOpenPanel/NSSavePanel";
/// Native file dialog API descriptor for iOS / iPadOS UIKit.
pub(crate) const FILE_DIALOG_API_IOS: &str = "UIDocumentPickerViewController";
/// Native file dialog API descriptor for Windows Shell COM.
pub(crate) const FILE_DIALOG_API_WINDOWS: &str = "IFileOpenDialog/IFileSaveDialog";
/// Native file dialog API descriptor for Linux XDG Desktop Portal.
pub(crate) const FILE_DIALOG_API_LINUX: &str = "org.freedesktop.portal.FileChooser";
/// Native file dialog API descriptor for Android Storage Access Framework.
pub(crate) const FILE_DIALOG_API_ANDROID: &str = "Intent.ACTION_OPEN_DOCUMENT";
/// Native file dialog API descriptor for Web File System Access API.
pub(crate) const FILE_DIALOG_API_WEB: &str = "window.showOpenFilePicker";
/// Native file dialog API descriptor for HarmonyOS Picker.
pub(crate) const FILE_DIALOG_API_HARMONY: &str = "ohos.file.picker.DocumentViewPicker";
/// Native file dialog API descriptor for headless / terminal fallbacks.
pub(crate) const FILE_DIALOG_API_FALLBACK: &str = "euv.headless.file_dialog";

/// Native clipboard action verb for writing UTF-8 text to the host system clipboard.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const CLIPBOARD_ACTION_WRITE: &str = "write";
/// State token indicating an active in-progress OS notification.
pub(crate) const NOTIFY_PROGRESS_STATE_ACTIVE: &str = "active";
/// State token indicating a completed OS notification.
pub(crate) const NOTIFY_PROGRESS_STATE_DONE: &str = "done";
/// State token indicating cancellation/dismissal of an OS notification.
pub(crate) const NOTIFY_PROGRESS_STATE_CANCEL: &str = "cancel";
/// Fallback notification identifier when a caller passes an empty identifier.
pub(crate) const NOTIFY_PROGRESS_DEFAULT_ID: &str = "euv-update";
/// XML entity escape for ampersand.
#[cfg(target_os = "windows")]
pub(crate) const CAP_XML_AMP: &str = "&amp;";
/// XML entity escape for less-than.
#[cfg(target_os = "windows")]
pub(crate) const CAP_XML_LT: &str = "&lt;";
/// XML entity escape for greater-than.
#[cfg(target_os = "windows")]
pub(crate) const CAP_XML_GT: &str = "&gt;";
/// XML entity escape for double quote.
#[cfg(target_os = "windows")]
pub(crate) const CAP_XML_QUOT: &str = "&quot;";
/// XML entity escape for apostrophe.
#[cfg(target_os = "windows")]
pub(crate) const CAP_XML_APOS: &str = "&apos;";
/// Supported local installer package extensions accepted by `install_local_package`.
pub(crate) const INSTALLER_ALLOWED_EXTS: [&str; 6] =
    [".dmg", ".pkg", ".exe", ".msi", ".deb", ".apk"];
/// macOS command displaying native Notification Center banners via AppleScript.
#[cfg(target_os = "macos")]
pub(crate) const OS_CMD_OSASCRIPT: &str = "osascript";
/// macOS `osascript` inline expression switch.
#[cfg(target_os = "macos")]
pub(crate) const OS_CMD_OSASCRIPT_EVAL: &str = "-e";
/// Linux command displaying freedesktop desktop notifications with synchronous replacement hints.
#[cfg(target_os = "linux")]
pub(crate) const OS_CMD_NOTIFY_SEND: &str = "notify-send";
/// Linux application name reported to `notify-send`.
#[cfg(target_os = "linux")]
pub(crate) const OS_NOTIFY_APP_NAME: &str = "Euv";
/// Windows PowerShell executable used to display WinRT toast notifications.
#[cfg(target_os = "windows")]
pub(crate) const OS_CMD_POWERSHELL: &str = "powershell";
/// Windows PowerShell argument disabling profile scripts.
#[cfg(target_os = "windows")]
pub(crate) const OS_PS_NO_PROFILE: &str = "-NoProfile";
/// Windows PowerShell argument disabling interactive prompts.
#[cfg(target_os = "windows")]
pub(crate) const OS_PS_NON_INTERACTIVE: &str = "-NonInteractive";
/// Windows PowerShell argument setting window visibility.
#[cfg(target_os = "windows")]
pub(crate) const OS_PS_WINDOW_STYLE: &str = "-WindowStyle";
/// Windows PowerShell hidden window style value.
#[cfg(target_os = "windows")]
pub(crate) const OS_PS_HIDDEN: &str = "Hidden";
/// Windows PowerShell command switch.
#[cfg(target_os = "windows")]
pub(crate) const OS_PS_COMMAND: &str = "-Command";
/// Windows WinRT toast indeterminate progress attribute value.
#[cfg(target_os = "windows")]
pub(crate) const OS_WIN_TOAST_INDETERMINATE: &str = "indeterminate";
/// Fallback Windows toast tag when the notification identifier has no ASCII alphanumerics.
#[cfg(target_os = "windows")]
pub(crate) const OS_WIN_TOAST_DEFAULT_TAG: &str = "euvupd";
/// Required HTTPS scheme prefix for validated external URLs.
pub(crate) const URL_SCHEME_HTTPS: &str = "https://";
/// Allowed HTTP scheme prefix for validated external URLs.
pub(crate) const URL_SCHEME_HTTP: &str = "http://";
/// Environment flag disabling native OS browser spawning in headless runs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_EUV_HEADLESS: &str = "EUV_HEADLESS";
/// macOS command opening an external URL in the default browser.
#[cfg(target_os = "macos")]
pub(crate) const OS_CMD_OPEN: &str = "open";
/// Linux command opening an external URL in the default browser.
#[cfg(target_os = "linux")]
pub(crate) const OS_CMD_XDG_OPEN: &str = "xdg-open";
/// Windows shell command executable used to launch external URLs.
#[cfg(target_os = "windows")]
pub(crate) const OS_CMD_WIN_SHELL: &str = "cmd";
/// Windows shell switch running a single command string.
#[cfg(target_os = "windows")]
pub(crate) const OS_CMD_WIN_EXEC: &str = "/C";
/// Windows shell built-in launching the default browser for a URL.
#[cfg(target_os = "windows")]
pub(crate) const OS_CMD_WIN_START: &str = "start";
/// Native HarmonyOS system share API descriptor.
pub(crate) const SHARE_API_HARMONY: &str = "ohos.kit.ShareKit.systemShare";
/// Native Wearable companion share API descriptor.
pub(crate) const SHARE_API_WEARABLE: &str = "wearable.companion.share";
/// Native MiniApp unified share API descriptor.
pub(crate) const SHARE_API_MINIAPP: &str = "miniapp.onShareAppMessage";
/// Native QuickApp unified share API descriptor.
pub(crate) const SHARE_API_QUICKAPP: &str = "@system.share";
/// Native Terminal stdout/OSC52 share descriptor.
pub(crate) const SHARE_API_TERMINAL: &str = "terminal.stdout";
/// Case-insensitive dark appearance substring matched against Linux desktop theme hints.
pub(crate) const THEME_HINT_DARK_MARKER: &str = "dark";
/// Case-insensitive light appearance substring matched against Linux desktop theme hints.
pub(crate) const THEME_HINT_LIGHT_MARKER: &str = "light";
/// Objective-C class name for `NSPasteboard` used for bidirectional macOS clipboard reads.
#[cfg(target_os = "macos")]
pub(crate) const CAP_OBJC_CLS_NS_PASTEBOARD: &str = "NSPasteboard\0";
/// Objective-C selector for `generalPasteboard` on `NSPasteboard`.
#[cfg(target_os = "macos")]
pub(crate) const CAP_OBJC_SEL_GENERAL_PASTEBOARD: &str = "generalPasteboard\0";
/// Objective-C selector for `stringForType:` on `NSPasteboard`.
#[cfg(target_os = "macos")]
pub(crate) const CAP_OBJC_SEL_STRING_FOR_TYPE: &str = "stringForType:\0";
/// Objective-C selector for `UTF8String` on `NSString`.
#[cfg(target_os = "macos")]
pub(crate) const CAP_OBJC_SEL_UTF8_STRING: &str = "UTF8String\0";
/// Modern UTI identifier for UTF-8 plain text on macOS `NSPasteboard`.
#[cfg(target_os = "macos")]
pub(crate) const CAP_PASTEBOARD_TYPE_UTF8: &str = "public.utf8-plain-text";
/// Legacy `NSStringPboardType` identifier fallback for macOS `NSPasteboard` reads.
#[cfg(target_os = "macos")]
pub(crate) const CAP_PASTEBOARD_TYPE_LEGACY: &str = "NSStringPboardType";
/// Win32 clipboard format identifier `CF_UNICODETEXT` (`13`).
#[cfg(target_os = "windows")]
pub(crate) const WIN32_CF_UNICODETEXT: u32 = 13;
/// Win32 global memory allocation flag `GMEM_MOVEABLE` (`0x0002`).
#[cfg(target_os = "windows")]
pub(crate) const WIN32_GMEM_MOVEABLE: u32 = 0x0002;
/// Win32 registry root key `HKEY_CURRENT_USER` (`0x80000001`).
#[cfg(target_os = "windows")]
pub(crate) const WIN32_HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as isize;
/// Win32 registry flag `RRF_RT_REG_DWORD` (`0x00000010`).
#[cfg(target_os = "windows")]
pub(crate) const WIN32_RRF_RT_REG_DWORD: u32 = 0x0000_0010;
/// Win32 registry subkey storing Windows light/dark theme preferences.
#[cfg(target_os = "windows")]
pub(crate) const WIN32_REG_THEME_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
/// Win32 registry DWORD value indicating whether Windows apps use light theme (`0` = Dark).
#[cfg(target_os = "windows")]
pub(crate) const WIN32_REG_APPS_USE_LIGHT_THEME: &str = "AppsUseLightTheme";
/// Linux Wayland display environment variable.
#[cfg(target_os = "linux")]
pub(crate) const ENV_WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
/// Linux X11 display environment variable.
#[cfg(target_os = "linux")]
pub(crate) const ENV_X11_DISPLAY: &str = "DISPLAY";
/// Linux GTK theme override environment variable.
#[cfg(target_os = "linux")]
pub(crate) const ENV_GTK_THEME: &str = "GTK_THEME";
/// Terminal/desktop color foreground-background hint environment variable.
#[cfg(target_os = "linux")]
pub(crate) const ENV_COLORFGBG: &str = "COLORFGBG";
/// Wayland clipboard write executable.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_CMD_WL_COPY: &str = "wl-copy";
/// Wayland clipboard read executable.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_CMD_WL_PASTE: &str = "wl-paste";
/// Wayland clipboard paste flag avoiding trailing newline injection.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_ARG_NO_NEWLINE: &str = "--no-newline";
/// X11 clipboard utility `xclip`.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_CMD_XCLIP: &str = "xclip";
/// X11 `xclip` selection flag.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_ARG_SELECTION: &str = "-selection";
/// X11 `xclip` selection target `clipboard`.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_ARG_CLIPBOARD: &str = "clipboard";
/// X11 clipboard utility `xsel`.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_CMD_XSEL: &str = "xsel";
/// X11 `xsel` clipboard flag.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_ARG_XSEL_CLIPBOARD: &str = "--clipboard";
/// X11 `xsel` input flag.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_ARG_XSEL_INPUT: &str = "--input";
/// X11 `xsel` output flag.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_ARG_XSEL_OUTPUT: &str = "--output";
/// GNOME desktop settings query command.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_CMD_GSETTINGS: &str = "gsettings";
/// GNOME interface schema queried for system dark-mode preference.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_GSETTINGS_SCHEMA: &str = "org.gnome.desktop.interface";
/// GNOME color-scheme key (`prefer-dark` / `default`).
#[cfg(target_os = "linux")]
pub(crate) const LINUX_GSETTINGS_COLOR_SCHEME: &str = "color-scheme";
/// GNOME gtk-theme fallback key.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_GSETTINGS_GTK_THEME: &str = "gtk-theme";
/// Minimum effective opacity required before attaching a deferred native WebView so the half-sheet slide-up finishes smoothly.
pub(crate) const WEBVIEW_ATTACH_ALPHA_THRESHOLD: f32 = 0.9995;
/// Logical pixel tolerance for deduplicating redundant native WebView geometry updates.
pub(crate) const WEBVIEW_FRAME_POS_EPSILON: f32 = 0.25;
/// Opacity tolerance for deduplicating redundant native WebView alpha updates.
pub(crate) const WEBVIEW_FRAME_ALPHA_EPSILON: f32 = 0.005;
/// Maximum queued desktop OS notification click routes retained before evicting oldest entries.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) const NOTIFICATION_CLICK_ROUTE_QUEUE_CAP: usize = 32;
/// macOS dynamic framework path for `UserNotifications.framework`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_FRAMEWORK_PATH: &str =
    "/System/Library/Frameworks/UserNotifications.framework/UserNotifications\0";
/// Objective-C runtime class name registered for the singleton `UNUserNotificationCenterDelegate`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_DELEGATE_CLASS: &str = "EuvUserNotificationDelegate\0";
/// `UNNotificationContent.userInfo` dictionary key storing the click-to-jump target route.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_USER_INFO_ROUTE_KEY: &str = "euv_target_route";
/// Fallback notification title when a macOS `UNUserNotificationCenter` notification has an empty title.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_DEFAULT_TITLE: &str = "Euv";
/// Objective-C class name for `NSObject`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_NS_OBJECT: &str = "NSObject\0";
/// Objective-C class name for `NSBundle`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_NS_BUNDLE: &str = "NSBundle\0";
/// Objective-C class name for `NSDictionary`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_NS_DICTIONARY: &str = "NSDictionary\0";
/// Objective-C class name for `NSApplication`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_NS_APPLICATION: &str = "NSApplication\0";
/// Objective-C class name for `UNUserNotificationCenter`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_UN_CENTER: &str = "UNUserNotificationCenter\0";
/// Objective-C class name for `UNMutableNotificationContent`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_UN_CONTENT: &str = "UNMutableNotificationContent\0";
/// Objective-C class name for `UNNotificationRequest`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_UN_REQUEST: &str = "UNNotificationRequest\0";
/// Objective-C class name for `UNNotificationSound`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_CLS_UN_SOUND: &str = "UNNotificationSound\0";
/// Objective-C selector for `mainBundle` on `NSBundle`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_MAIN_BUNDLE: &str = "mainBundle\0";
/// Objective-C selector for `bundleIdentifier` on `NSBundle`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_BUNDLE_IDENTIFIER: &str = "bundleIdentifier\0";
/// Objective-C selector for `currentNotificationCenter` on `UNUserNotificationCenter`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_CURRENT_CENTER: &str = "currentNotificationCenter\0";
/// Objective-C selector for `setDelegate:` on `UNUserNotificationCenter`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_SET_DELEGATE: &str = "setDelegate:\0";
/// Objective-C selector for `alloc`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_ALLOC: &str = "alloc\0";
/// Objective-C selector for `init`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_INIT: &str = "init\0";
/// Objective-C selector for `setTitle:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_SET_TITLE: &str = "setTitle:\0";
/// Objective-C selector for `setBody:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_SET_BODY: &str = "setBody:\0";
/// Objective-C selector for `setSound:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_SET_SOUND: &str = "setSound:\0";
/// Objective-C selector for `defaultSound`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_DEFAULT_SOUND: &str = "defaultSound\0";
/// Objective-C selector for `setUserInfo:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_SET_USER_INFO: &str = "setUserInfo:\0";
/// Objective-C selector for `dictionaryWithObject:forKey:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_DICT_WITH_OBJ_KEY: &str = "dictionaryWithObject:forKey:\0";
/// Objective-C selector for `requestWithIdentifier:content:trigger:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_REQ_WITH_ID: &str = "requestWithIdentifier:content:trigger:\0";
/// Objective-C selector for `addNotificationRequest:withCompletionHandler:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_ADD_REQUEST: &str =
    "addNotificationRequest:withCompletionHandler:\0";
/// Objective-C selector for `requestAuthorizationWithOptions:completionHandler:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_REQ_AUTH: &str =
    "requestAuthorizationWithOptions:completionHandler:\0";
/// Objective-C selector for `userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_DID_RECEIVE_RESP: &str =
    "userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:\0";
/// Objective-C selector for `userNotificationCenter:willPresentNotification:withCompletionHandler:`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_WILL_PRESENT: &str =
    "userNotificationCenter:willPresentNotification:withCompletionHandler:\0";
/// Objective-C selector for `notification` on `UNNotificationResponse`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_NOTIFICATION: &str = "notification\0";
/// Objective-C selector for `request` on `UNNotification`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_REQUEST: &str = "request\0";
/// Objective-C selector for `content` on `UNNotificationRequest`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_CONTENT: &str = "content\0";
/// Objective-C selector for `userInfo` on `UNNotificationContent`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_USER_INFO: &str = "userInfo\0";
/// Objective-C selector for `objectForKey:` on `NSDictionary`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_OBJECT_FOR_KEY: &str = "objectForKey:\0";
/// Objective-C selector for `sharedApplication` on `NSApplication`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_SHARED_APP: &str = "sharedApplication\0";
/// Objective-C selector for `activateIgnoringOtherApps:` on `NSApplication`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_ACTIVATE_IGNORING: &str = "activateIgnoringOtherApps:\0";
/// Objective-C selector for `release`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_SEL_RELEASE: &str = "release\0";
/// Objective-C type encoding for 3-object delegate methods (`v@:@@@`).
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_OBJC_TYPES_CALLBACK: &str = "v@:@@@\0";
/// POSIX `RTLD_LAZY` flag (`1`) for dynamic `UserNotifications.framework` loading on macOS.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_RTLD_LAZY: i32 = 1;
/// `UNAuthorizationOptionAlert | UNAuthorizationOptionSound | UNAuthorizationOptionBadge` (`0x07`).
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_AUTH_OPTIONS: usize = 0x07;
/// `UNNotificationPresentationOptionBanner | UNNotificationPresentationOptionList | UNNotificationPresentationOptionSound` (`0x1A`).
#[cfg(target_os = "macos")]
pub(crate) const MACOS_UN_PRESENT_OPTIONS: usize = 0x1A;
/// Linux `gdbus` command executable used for freedesktop D-Bus notifications.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_CMD_GDBUS: &str = "gdbus";
/// `gdbus` subcommand invoking a D-Bus method (`call`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_GDBUS_ARG_CALL: &str = "call";
/// `gdbus` subcommand monitoring D-Bus signals (`monitor`).
#[cfg(target_os = "linux")]
pub(crate) const LINUX_GDBUS_ARG_MONITOR: &str = "monitor";
/// `gdbus` session bus flag (`--session`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_GDBUS_ARG_SESSION: &str = "--session";
/// `gdbus` destination flag (`--dest`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_GDBUS_ARG_DEST: &str = "--dest";
/// `gdbus` object path flag (`--object-path`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_GDBUS_ARG_OBJECT_PATH: &str = "--object-path";
/// `gdbus` method flag (`--method`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_GDBUS_ARG_METHOD: &str = "--method";
/// Freedesktop desktop notification D-Bus service name.
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_NOTIF_DEST: &str = "org.freedesktop.Notifications";
/// Freedesktop desktop notification D-Bus object path.
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_NOTIF_PATH: &str = "/org/freedesktop/Notifications";
/// Freedesktop desktop notification D-Bus `Notify` method name.
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_NOTIF_METHOD_NOTIFY: &str = "org.freedesktop.Notifications.Notify";
/// Freedesktop desktop notification D-Bus `ActionInvoked` signal marker.
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_NOTIF_ACTION_INVOKED: &str = "ActionInvoked";
/// Freedesktop desktop notification D-Bus `NotificationClosed` signal marker.
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_NOTIF_CLOSED: &str = "NotificationClosed";
/// Freedesktop default notification click action identifier (`default`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_ACTION_DEFAULT_KEY: &str = "default";
/// Freedesktop default notification click action button label (`Open`).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_DBUS_ACTION_OPEN_LABEL: &str = "Open";
/// GVariant unsigned 32-bit type prefix emitted by `gdbus` (`uint32 `).
#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_GDBUS_UINT32_PREFIX: &str = "uint32 ";
/// Linux `notify-send` flag waiting for notification action clicks (`--wait`).
#[cfg(target_os = "linux")]
pub(crate) const LINUX_NOTIFY_SEND_ARG_WAIT: &str = "--wait";
/// Linux `notify-send` flag registering the default click action (`--action=default=Open`).
#[cfg(target_os = "linux")]
pub(crate) const LINUX_NOTIFY_SEND_ARG_ACTION: &str = "--action=default=Open";
/// Maximum active Linux notification route mappings retained in memory.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_NOTIF_ROUTE_MAP_CAP: usize = 64;
/// Worker thread name for the singleton Linux `gdbus monitor` notification listener.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_DBUS_MONITOR_THREAD_NAME: &str = "euv-dbus-notif-mon";
/// Worker thread name for non-blocking Linux desktop notification delivery.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_DBUS_NOTIFY_THREAD_NAME: &str = "euv-dbus-notif-send";
