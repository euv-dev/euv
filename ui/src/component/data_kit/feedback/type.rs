use super::*;

/// Callback invoked with a string value (e.g. copied cell text inside `EuvDescriptions`).
pub type EuvFeedbackStrCallback = Rc<dyn Fn(&str)>;

/// Zero-argument callback invoked when a guided workflow completes (e.g. `EuvTour::on_finish`).
pub type EuvFeedbackVoidCallback = Rc<dyn Fn()>;

/// Callback invoked when the user activates a notification entry inside `EuvNotificationCenter`.
pub type EuvNotificationSelectCallback = Rc<dyn Fn(&EuvNotificationEntry)>;
