/// Mathematical easing curves applied to retained scene node transitions.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Easing {
    /// Constant velocity interpolation.
    Linear,
    /// Smooth deceleration curve ideal for UI entrances and drawers.
    #[default]
    EaseOutCubic,
    /// Symmetric accelerate-then-decelerate curve.
    EaseInOutCubic,
    /// Subtle spring-like overshoot curve for modal and popover entrances.
    EaseOutBack,
    /// Emphasized quintic deceleration curve (`1 - (1 - t)^5`) for silky-smooth drawers and sheets.
    EaseOutQuint,
    /// Crisp cubic acceleration curve (`t^3`) for natural overlay and drawer exits.
    EaseInCubic,
    /// Lightly damped physical spring curve for expressive drawers, sheets, and floating cards.
    SpringGentle,
    /// Crisp high-stiffness spring curve for responsive modals, popovers, and pill transitions.
    SpringSnappy,
}

/// Application-wide reduced-motion accessibility preference.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ReducedMotion {
    /// Follow the operating system accessibility reduced-motion preference.
    #[default]
    System,
    /// Force reduced motion on (collapses spatial glide, spring overshoot, and FLIP animations).
    Enabled,
    /// Force full motion enabled even when the OS requests reduced motion.
    Disabled,
}

/// Playback repetition mode for a multi-stop `KeyframeTrack`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum KeyframeRepeat {
    /// Play once from `0.0` to `1.0` and clamp on the final stop.
    #[default]
    Once,
    /// Repeat cyclically from `0.0` back to `0.0`.
    Loop,
    /// Alternate forward (`0.0 -> 1.0`) and reverse (`1.0 -> 0.0`) seamlessly.
    PingPong,
}
