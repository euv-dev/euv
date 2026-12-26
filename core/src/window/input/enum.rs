use super::*;

/// Source pointer device class unified across desktop, tablet, mobile, and web.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PointerDevice {
    /// Mouse or trackpad cursor.
    #[default]
    Mouse,
    /// Capacitive touch finger contact.
    Touch,
    /// Stylus or Apple Pencil contact with pressure/tilt metadata.
    Stylus,
}

/// Mouse / stylus button identity.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PointerButton {
    /// Primary left click / finger tap.
    #[default]
    Primary,
    /// Secondary right click / context button.
    Secondary,
    /// Middle scroll-wheel click.
    Auxiliary,
}

/// Unified physical/logical key code covering desktop, iPadOS hardware keyboard, Android, and Web.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum KeyCode {
    /// Unmapped key.
    #[default]
    Unknown,
    /// Enter / Return key.
    Enter,
    /// Escape key.
    Escape,
    /// System Back navigation key/gesture (Android hardware/gesture Back, iOS/Web back command).
    Back,
    /// Tab key.
    Tab,
    /// Backspace key.
    Backspace,
    /// Delete key.
    Delete,
    /// Spacebar.
    Space,
    /// Arrow Up.
    ArrowUp,
    /// Arrow Down.
    ArrowDown,
    /// Arrow Left.
    ArrowLeft,
    /// Arrow Right.
    ArrowRight,
    /// Home key.
    Home,
    /// End key.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Insert key.
    Insert,
    /// Caps Lock key.
    CapsLock,
    /// Print Screen key.
    PrintScreen,
    /// Function key F1.
    F1,
    /// Function key F2.
    F2,
    /// Function key F3.
    F3,
    /// Function key F4.
    F4,
    /// Function key F5.
    F5,
    /// Function key F6.
    F6,
    /// Function key F7.
    F7,
    /// Function key F8.
    F8,
    /// Function key F9.
    F9,
    /// Function key F10.
    F10,
    /// Function key F11.
    F11,
    /// Function key F12.
    F12,
    /// Numpad digit 0.
    Numpad0,
    /// Numpad digit 1.
    Numpad1,
    /// Numpad digit 2.
    Numpad2,
    /// Numpad digit 3.
    Numpad3,
    /// Numpad digit 4.
    Numpad4,
    /// Numpad digit 5.
    Numpad5,
    /// Numpad digit 6.
    Numpad6,
    /// Numpad digit 7.
    Numpad7,
    /// Numpad digit 8.
    Numpad8,
    /// Numpad digit 9.
    Numpad9,
    /// Numpad addition (`+`).
    NumpadAdd,
    /// Numpad subtraction (`-`).
    NumpadSubtract,
    /// Numpad multiplication (`*`).
    NumpadMultiply,
    /// Numpad division (`/`).
    NumpadDivide,
    /// Numpad decimal point (`.`).
    NumpadDecimal,
    /// Numpad Enter key.
    NumpadEnter,
    /// Media Play/Pause hardware key.
    MediaPlayPause,
    /// Media Stop hardware key.
    MediaStop,
    /// Media Next Track hardware key.
    MediaNextTrack,
    /// Media Previous Track hardware key.
    MediaPrevTrack,
    /// System Volume Up key.
    VolumeUp,
    /// System Volume Down key.
    VolumeDown,
    /// System Volume Mute key.
    VolumeMute,
    /// Printable character key.
    Character(char),
}

/// Cross-platform OS drag-and-drop file payload delivered into the application window.
#[derive(Clone, Debug, PartialEq)]
pub enum FileDropEvent {
    /// One or more files are hovering over the window at logical `Point`.
    Hovered(Vec<String>, Point),
    /// One or more files were dropped onto the window at logical `Point`.
    Dropped(Vec<String>, Point),
    /// Ongoing external file drag left the window or was cancelled by the user.
    Cancelled,
}

/// Standard cross-platform physical gamepad button mapping (Xbox / PlayStation / Switch / Web Gamepad API).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GamepadButton {
    /// Bottom face button (A / Cross / B).
    #[default]
    South,
    /// Right face button (B / Circle / A).
    East,
    /// Left face button (X / Square / Y).
    West,
    /// Top face button (Y / Triangle / X).
    North,
    /// Left shoulder bumper (LB / L1).
    LeftBumper,
    /// Right shoulder bumper (RB / R1).
    RightBumper,
    /// Left analog trigger digital threshold (LT / L2).
    LeftTrigger,
    /// Right analog trigger digital threshold (RT / R2).
    RightTrigger,
    /// Back / View / Share / Select button.
    Select,
    /// Start / Menu / Options button.
    Start,
    /// Left thumbstick press (L3).
    LeftStick,
    /// Right thumbstick press (R3).
    RightStick,
    /// Directional pad Up.
    DPadUp,
    /// Directional pad Down.
    DPadDown,
    /// Directional pad Left.
    DPadLeft,
    /// Directional pad Right.
    DPadRight,
}

/// Standard cross-platform analog gamepad axis identifier.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GamepadAxis {
    /// Left thumbstick horizontal axis (`-1.0..=1.0`).
    #[default]
    LeftStickX,
    /// Left thumbstick vertical axis (`-1.0..=1.0`).
    LeftStickY,
    /// Right thumbstick horizontal axis (`-1.0..=1.0`).
    RightStickX,
    /// Right thumbstick vertical axis (`-1.0..=1.0`).
    RightStickY,
    /// Left analog trigger axis (`0.0..=1.0`).
    LeftTrigger,
    /// Right analog trigger axis (`0.0..=1.0`).
    RightTrigger,
}

/// Unified physical/Bluetooth gamepad lifecycle and input event.
#[derive(Clone, Debug, PartialEq)]
pub enum GamepadEvent {
    /// Gamepad controller connected with device identifier and display name.
    Connected {
        /// Controller slot identifier.
        id: u32,
        /// Human-readable OS controller name.
        name: String,
    },
    /// Gamepad controller disconnected.
    Disconnected {
        /// Controller slot identifier.
        id: u32,
    },
    /// Digital or pressure-sensitive gamepad button change.
    Button {
        /// Controller slot identifier.
        id: u32,
        /// Physical button identity.
        button: GamepadButton,
        /// Whether the button is currently pressed.
        pressed: bool,
        /// Normalized analog pressure in `[0.0, 1.0]`.
        value: f32,
    },
    /// Continuous analog stick or trigger axis update.
    Axis {
        /// Controller slot identifier.
        id: u32,
        /// Analog axis identity.
        axis: GamepadAxis,
        /// Normalized axis reading (`-1.0..=1.0` for sticks, `0.0..=1.0` for triggers).
        value: f32,
    },
}

/// Mobile / desktop application lifecycle state transitions.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LifecycleEvent {
    /// Application resumed foreground activity.
    Resumed,
    /// Application moved to background / inactive state.
    Paused,
    /// Operating system signaled low-memory pressure.
    LowMemory,
    /// Application is terminating.
    Terminated,
}

/// Input Method Editor (IME) composition event for CJK and mobile virtual keyboards.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImeEvent {
    /// IME enabled on the active text input.
    Enabled,
    /// In-progress pre-edit text with optional selection range.
    Preedit(String, Option<(usize, usize)>),
    /// Final committed text string.
    Commit(String),
    /// IME dismissed.
    Disabled,
}

/// Complete unified platform window event dispatched to the application loop.
#[derive(Clone, Debug, PartialEq)]
pub enum WindowEvent {
    /// Window logical and physical dimensions changed.
    Resized(WindowId, u32, u32, f32),
    /// Safe-area insets updated (rotation, Stage Manager, virtual keyboard).
    SafeAreaChanged(WindowId, SafeAreaInsets),
    /// OS light/dark appearance toggled.
    ThemeChanged(WindowId, ThemeMode),
    /// Window gained or lost focus.
    Focused(WindowId, bool),
    /// OS requested window closure.
    CloseRequested(WindowId),
    /// Pointer pressed down.
    PointerDown(WindowId, PointerEvent),
    /// Pointer moved.
    PointerMove(WindowId, PointerEvent),
    /// Pointer released.
    PointerUp(WindowId, PointerEvent),
    /// Pointer left the window content bounds or became occluded by another window.
    PointerLeave(WindowId),
    /// Pointer gesture cancelled by OS.
    PointerCancel(WindowId, u64),
    /// OS or browser pointer-lock capture state changed (`true` when locked for raw relative mouse motion).
    PointerLockChanged(WindowId, bool),
    /// Scroll wheel / trackpad / pan delta.
    Scroll(WindowId, Point),
    /// Keyboard key pressed.
    KeyDown(WindowId, KeyEvent),
    /// Keyboard key released.
    KeyUp(WindowId, KeyEvent),
    /// Direct UTF-8 text input event.
    TextInput(WindowId, String),
    /// IME composition lifecycle event.
    Ime(WindowId, ImeEvent),
    /// Application lifecycle transition.
    Lifecycle(LifecycleEvent),
    /// Platform requests a fresh rendered frame.
    RedrawRequested(WindowId),
    /// Operating system delivered a custom-scheme or universal deep link URI.
    DeepLink(DeepLinkEvent),
    /// Normalized cross-platform system or lifecycle event.
    System(SystemEvent),
    /// External OS file drag-and-drop event targeting the window.
    FileDrop(WindowId, FileDropEvent),
    /// Physical or Bluetooth gamepad connection, button, or analog axis event.
    Gamepad(WindowId, GamepadEvent),
}

/// Cross-platform high-level pointer/touch gesture classification emitted by `App`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GestureEventKind {
    /// Clean single tap or click within tap slop.
    #[default]
    Tap,
    /// Two consecutive clean taps within the double-tap time and distance window.
    DoubleTap,
    /// Stationary press held past the long-press threshold (`>= 450ms`).
    LongPress,
    /// Fast directional horizontal swipe to the left.
    SwipeLeft,
    /// Fast directional horizontal swipe to the right.
    SwipeRight,
    /// Fast directional vertical swipe upward.
    SwipeUp,
    /// Fast directional vertical swipe downward.
    SwipeDown,
    /// Continuous single-finger pan or drag gesture.
    Pan,
    /// Two-finger pinch-to-zoom gesture carrying relative `scale`.
    Pinch,
}
