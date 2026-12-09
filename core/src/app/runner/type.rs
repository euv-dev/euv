use super::*;

/// Platform-portable opt-in frame phase timestamp marker (`Option<Instant>` natively, zero-sized on WASM).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type PhaseMark = Option<Instant>;

/// Platform-portable opt-in frame phase timestamp marker (`Option<()>` on WASM where `Instant::now` is unavailable).
#[cfg(target_arch = "wasm32")]
pub(crate) type PhaseMark = Option<()>;

/// Captured touch-selection handle drag anchor `(handle_kind, fixed_node, fixed_char, grab_offset_y)`.
pub(crate) type TouchSelectionHandleGrab = (TouchSelectionHandleKind, Option<NodeId>, usize, f32);

/// Touch-selection pointer-down hit-test outcome `(toolbar_action, handle_grab, consumed_inside, owner_node)`.
pub(crate) type TouchSelectionDownOutcome = (
    Option<TouchSelectionToolbarAction>,
    Option<TouchSelectionHandleGrab>,
    bool,
    NodeId,
);
