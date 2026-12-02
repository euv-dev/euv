use super::*;

/// Shared fallback builder closure for dynamic component and page slots.
pub type DynamicSlotFallback = Rc<dyn Fn() -> NodeId>;
