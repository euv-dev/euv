use super::*;

/// Asynchronous callback receiving UTF-8 clipboard text resolved from the host OS or browser clipboard.
pub type ClipboardReadCallback = Rc<dyn Fn(Option<String>)>;

/// Recorded progress-notification tuple `(id, title, body, progress_percent, ongoing)`.
pub type ProgressNotificationRecord = (String, String, String, Option<u8>, bool);
