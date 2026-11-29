use super::*;

/// Runs `operation` with `ctx` bound as the active ambient `Context`, restoring any previous context on exit.
///
/// # Arguments
///
/// - `Context` - Framework context to bind during `operation`.
/// - `F` - Closure executing declarative UI construction (`view!` or components).
///
/// # Returns
///
/// - `R` - Value returned by `operation`.
pub fn with_context<F, R>(ctx: Context, operation: F) -> R
where
    F: FnOnce() -> R,
{
    let previous: Option<Context> =
        ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| slot.borrow_mut().replace(ctx));
    let _guard: ContextGuard = ContextGuard::new(previous);
    operation()
}

/// Borrows the active ambient `Context` without cloning its 216-byte struct or bumping its `Rc` handles.
///
/// # Arguments
///
/// - `F` - Closure receiving a borrowed `&Context` reference.
///
/// # Returns
///
/// - `R` - Value returned by `operation`.
pub fn with_current_context<F, R>(operation: F) -> R
where
    F: FnOnce(&Context) -> R,
{
    ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
        let borrowed: Ref<'_, Option<Context>> = slot.borrow();
        if let Some(ctx) = borrowed.as_ref() {
            operation(ctx)
        } else {
            drop(borrowed);
            let fallback: Context = Context::new(SceneHandle::new_tree(), PlatformKind::Headless);
            operation(&fallback)
        }
    })
}

/// Returns a cloned handle to the active ambient `Context`.
///
/// # Returns
///
/// - `Context` - Currently bound ambient framework context.
#[must_use]
pub fn current_context() -> Context {
    ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
        slot.borrow()
            .clone()
            .unwrap_or_else(|| Context::new(SceneHandle::new_tree(), PlatformKind::Headless))
    })
}

/// Returns `true` when an ambient `Context` is currently bound on this thread.
///
/// # Returns
///
/// - `bool` - Whether `with_context` or `App::mount` is active.
#[must_use]
pub fn has_context() -> bool {
    ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| slot.borrow().is_some())
}

/// Returns the active `PlatformKind` from the ambient `Context`.
///
/// # Returns
///
/// - `PlatformKind` - Execution platform kind.
#[must_use]
pub fn current_platform() -> PlatformKind {
    with_current_context(|ctx: &Context| ctx.get_platform())
}

/// Mounts a reactive `Text` node in the ambient `Context` without cloning the full `Context` struct.
///
/// # Arguments
///
/// - `Style` - Initial text style.
/// - `F` - Reactive text producer closure.
///
/// # Returns
///
/// - `NodeId` - Created reactive text node handle.
pub fn mount_reactive_text<F>(style: Style, producer: F) -> NodeId
where
    F: FnMut() -> String + 'static,
{
    let handle: SceneHandle = with_current_context(|ctx: &Context| ctx.get_scene().clone());
    let node_id: NodeId = handle.with_write(
        |tree: &mut SceneTree| tree.create_text(String::new(), style),
        NodeId::default(),
    );
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| handle.bind_text(node_id, producer));
    handle.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(node_id, scope);
        },
        (),
    );
    node_id
}

/// Binds a reactive `Style` closure onto `node_id` in the ambient `Context` without cloning `Context`.
///
/// # Arguments
///
/// - `NodeId` - Target scene node handle.
/// - `F` - Reactive `Style` producer closure.
pub fn bind_style_current<F>(node_id: NodeId, producer: F)
where
    F: FnMut() -> Style + 'static,
{
    let handle: SceneHandle = with_current_context(|ctx: &Context| ctx.get_scene().clone());
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| handle.bind_style(node_id, producer));
    handle.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(node_id, scope);
        },
        (),
    );
}

/// Mounts a reactive child builder onto `host` using the ambient `Context`.
///
/// # Arguments
///
/// - `NodeId` - Host container node handle.
/// - `F` - Reactive child builder returning ordered `NodeId` values.
pub fn bind_children_current<F>(host: NodeId, builder: F)
where
    F: FnMut() -> Vec<NodeId> + 'static,
{
    let mut ctx: Context = current_context();
    ctx.bind_children(host, builder);
}

/// Converts any string-like value into an owned `String` for declarative `view!` macro expansion.
///
/// # Arguments
///
/// - `T` - String-like text value implementing `Into<String>`.
///
/// # Returns
///
/// - `String` - Owned UTF-8 text string.
#[must_use]
pub fn into_text<T>(value: T) -> String
where
    T: Into<String>,
{
    value.into()
}
