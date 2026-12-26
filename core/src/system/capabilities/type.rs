use super::*;

/// Asynchronous callback receiving UTF-8 clipboard text resolved from the host OS or browser clipboard.
pub type ClipboardReadCallback = Rc<dyn Fn(Option<String>)>;

/// Recorded progress-notification tuple `(id, title, body, progress_percent, ongoing, target_route)`.
pub type ProgressNotificationRecord = (String, String, String, Option<u8>, bool, String);

/// Host callback implementing native OS file picker presentation for `PlatformServiceHub::present_file_dialog`.
pub type FileDialogBridgeFn = fn(&FileDialogOptions) -> FileDialogResult;
