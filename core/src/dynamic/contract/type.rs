use super::*;

/// Typed event callback accepted by `Context::mount_dynamic`.
pub type DynamicEventHandler<E> = Rc<dyn Fn(E)>;
