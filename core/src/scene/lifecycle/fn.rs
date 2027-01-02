use super::*;

/// Mounts any `Component` into the framework-managed ambient `Context` through its full `Lifecycle`.
///
/// # Arguments
///
/// - `CodeValue` - Owned component implementing `Component`.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
pub(crate) fn mount_component<CodeValue>(component: CodeValue) -> NodeId
where
    CodeValue: Component,
{
    component.mount()
}

/// Dispatches `Lifecycle::on_freeze` across all registered observers collected from a subtree.
///
/// # Arguments
///
/// - `&[(NodeId, Rc<dyn Lifecycle>)]` - Collected `(node, lifecycle)` pairs.
pub(crate) fn dispatch_lifecycle_freeze(observers: &[(NodeId, Rc<dyn Lifecycle>)]) {
    for (node_id, hook) in observers.iter() {
        hook.on_freeze(*node_id);
    }
}

/// Dispatches `Lifecycle::on_resume` across all registered observers collected from a subtree.
///
/// # Arguments
///
/// - `&[(NodeId, Rc<dyn Lifecycle>)]` - Collected `(node, lifecycle)` pairs.
pub(crate) fn dispatch_lifecycle_resume(observers: &[(NodeId, Rc<dyn Lifecycle>)]) {
    for (node_id, hook) in observers.iter() {
        hook.on_resume(*node_id);
    }
}

/// Dispatches `Lifecycle::on_activate` across all registered observers collected from a subtree.
///
/// # Arguments
///
/// - `&[(NodeId, Rc<dyn Lifecycle>)]` - Collected `(node, lifecycle)` pairs.
pub(crate) fn dispatch_lifecycle_activate(observers: &[(NodeId, Rc<dyn Lifecycle>)]) {
    for (node_id, hook) in observers.iter() {
        hook.on_activate(*node_id);
    }
}

/// Dispatches `Lifecycle::on_update` across all registered observers collected from a subtree.
///
/// # Arguments
///
/// - `&[(NodeId, Rc<dyn Lifecycle>)]` - Collected `(node, lifecycle)` pairs.
pub(crate) fn dispatch_lifecycle_update(observers: &[(NodeId, Rc<dyn Lifecycle>)]) {
    for (node_id, hook) in observers.iter() {
        hook.on_update(*node_id);
    }
}

/// Executes `on_unmount`, disposes collected owner scope tags, runs attached disposal `cleanups`, and finishes with `on_destroy` outside any scene borrow.
///
/// # Arguments
///
/// - `Vec<Box<dyn FnOnce()>>` - Cleanup callbacks collected from a disposed subtree.
/// - `Vec<(NodeId, Rc<dyn Lifecycle>)>` - Lifecycle observers collected from a disposed subtree.
/// - `Vec<u64>` - Raw owner scope tags collected from disposed nodes for zero-closure reactive scope teardown.
pub(crate) fn finalize_disposed_subtree(
    cleanups: Vec<Box<dyn FnOnce()>>,
    observers: Vec<(NodeId, Rc<dyn Lifecycle>)>,
    owner_tags: Vec<u64>,
) {
    for (node_id, hook) in observers.iter() {
        if let Err(err_msg) = run_isolated(|| {
            hook.on_unmount(*node_id);
        }) {
            let _: bool = report_active_error_boundary_fault(FaultOrigin::UserCallback, err_msg);
        }
    }
    for tag in owner_tags.into_iter() {
        if let Err(err_msg) = run_isolated(|| {
            core_dispose_owner_tag(tag);
        }) {
            let _: bool = report_active_error_boundary_fault(FaultOrigin::UserCallback, err_msg);
        }
    }
    for cleanup in cleanups.into_iter() {
        if let Err(err_msg) = run_isolated(cleanup) {
            let _: bool = report_active_error_boundary_fault(FaultOrigin::UserCallback, err_msg);
        }
    }
    for (_, hook) in observers.into_iter() {
        if let Err(err_msg) = run_isolated(|| {
            hook.on_destroy();
        }) {
            let _: bool = report_active_error_boundary_fault(FaultOrigin::UserCallback, err_msg);
        }
    }
}

/// Dispatches a normalized `SystemEvent` to every `Lifecycle` observer, invoking both its typed lifecycle method and `on_system_event`.
///
/// # Arguments
///
/// - `&[(NodeId, Rc<dyn Lifecycle>)]` - Collected `(node, lifecycle)` observer pairs.
/// - `&SystemEvent` - Normalized system event payload.
pub(crate) fn dispatch_lifecycle_system_event(
    observers: &[(NodeId, Rc<dyn Lifecycle>)],
    event: &SystemEvent,
) {
    for (_, hook) in observers.iter() {
        match event {
            SystemEvent::Appear => hook.on_appear(),
            SystemEvent::Disappear => hook.on_disappear(),
            SystemEvent::Foreground => hook.on_foreground(),
            SystemEvent::Background => hook.on_background(),
            SystemEvent::Inactive => hook.on_inactive(),
            SystemEvent::Terminate => hook.on_terminate(),
            _ => {}
        }
        hook.on_system_event(event);
    }
}
