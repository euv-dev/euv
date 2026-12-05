use super::*;

/// Computes the auto-growing logical height for the multi-line chat composer textarea based on line count.
///
/// # Arguments
///
/// - `&str` - Current composer draft text.
///
/// # Returns
///
/// - `f32` - Clamped height in `[CHAT_COMPOSER_MIN_HEIGHT, CHAT_COMPOSER_MAX_HEIGHT]`.
#[must_use]
pub fn compute_composer_height(draft: &str) -> f32 {
    let lines: usize = draft.split('\n').count().max(1);
    let raw: f32 = 30.0 + (lines as f32) * CHAT_COMPOSER_LINE_HEIGHT;
    raw.clamp(CHAT_COMPOSER_MIN_HEIGHT, CHAT_COMPOSER_MAX_HEIGHT)
}

/// Resolves the default display name and avatar initials for a `ChatRole`.
///
/// # Arguments
///
/// - `ChatRole` - Participant role.
///
/// # Returns
///
/// - `(&'static str, &'static str)` - `(default_author_label, avatar_initials)`.
#[must_use]
pub(crate) fn chat_role_identity(role: ChatRole) -> (&'static str, &'static str) {
    match role {
        ChatRole::User => (CHAT_ROLE_USER_LABEL, CHAT_AVATAR_USER),
        ChatRole::Assistant => (CHAT_ROLE_ASSISTANT_LABEL, CHAT_AVATAR_ASSISTANT),
        ChatRole::System => (CHAT_ROLE_SYSTEM_LABEL, CHAT_AVATAR_SYSTEM),
    }
}

/// Resolves the semantic surface role for a `ChatRole` avatar badge.
///
/// # Arguments
///
/// - `ChatRole` - Participant role.
///
/// # Returns
///
/// - `SurfaceRole` - Contrast-safe avatar surface role.
#[must_use]
pub(crate) fn chat_role_avatar_surface(role: ChatRole) -> SurfaceRole {
    match role {
        ChatRole::User => SurfaceRole::Primary,
        ChatRole::Assistant => SurfaceRole::Secondary,
        ChatRole::System => SurfaceRole::Muted,
    }
}

/// Maps `ChatToolStatus` to its display badge label and semantic `EuvTone`.
///
/// # Arguments
///
/// - `ChatToolStatus` - Tool invocation status.
///
/// # Returns
///
/// - `(&'static str, EuvTone)` - `(status_label, semantic_tone)`.
#[must_use]
pub(crate) fn chat_tool_status_meta(status: ChatToolStatus) -> (&'static str, EuvTone) {
    match status {
        ChatToolStatus::Pending => (CHAT_TOOL_PENDING, EuvTone::Neutral),
        ChatToolStatus::Running => (CHAT_TOOL_RUNNING, EuvTone::Primary),
        ChatToolStatus::Succeeded => (CHAT_TOOL_SUCCEEDED, EuvTone::Success),
        ChatToolStatus::Failed => (CHAT_TOOL_FAILED, EuvTone::Destructive),
    }
}
