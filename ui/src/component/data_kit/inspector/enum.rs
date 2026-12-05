use super::*;

/// Typed interactive property field rendered inside a `EuvPropertyGroup` of `EuvPropertyInspector`.
#[derive(Clone, Debug)]
pub enum EuvPropertyField {
    /// Boolean switch property bound to `Signal<bool>`.
    Bool {
        /// Visible property label.
        label: String,
        /// Controlled boolean value signal.
        value: Signal<bool>,
    },
    /// Discrete integer stepper property bound to `Signal<i64>`.
    Number {
        /// Visible property label.
        label: String,
        /// Controlled integer value signal.
        value: Signal<i64>,
        /// Optional inclusive minimum value.
        min: Option<i64>,
        /// Optional inclusive maximum value.
        max: Option<i64>,
        /// Step increment per click (`>= 1`).
        step: i64,
    },
    /// Continuous numeric slider property bound to `Signal<f32>` with live formatted unit readout.
    Slider {
        /// Visible property label.
        label: String,
        /// Controlled floating-point value signal.
        value: Signal<f32>,
        /// Minimum range value.
        min: f32,
        /// Maximum range value.
        max: f32,
        /// Optional display unit suffix (e.g. `"px"`, `"deg"`, `"%"`).
        unit: String,
    },
    /// Single-line editable text property bound to `Signal<String>`.
    Text {
        /// Visible property label.
        label: String,
        /// Controlled text value signal.
        value: Signal<String>,
        /// Input placeholder prompt.
        placeholder: String,
    },
    /// Discrete enumerated option selector bound to `Signal<usize>`.
    Enum {
        /// Visible property label.
        label: String,
        /// Ordered option display labels.
        options: Vec<String>,
        /// Controlled selected option index signal.
        selected: Signal<usize>,
    },
    /// Swatch palette color property bound to `Signal<Color>`.
    Color {
        /// Visible property label.
        label: String,
        /// Controlled color value signal.
        value: Signal<Color>,
        /// Optional custom swatch presets (empty falls back to curated defaults).
        presets: Vec<Color>,
    },
    /// Non-editable monospaced read-only telemetry or diagnostic field.
    ReadOnly {
        /// Visible property label.
        label: String,
        /// Formatted read-only display value.
        value: String,
    },
}
