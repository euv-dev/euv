use super::*;

/// Returns the thread-local reactive fullscreen signal, resetting refcount cleanly if the reactive runtime was recreated.
///
/// # Returns
///
/// - `Signal<bool>` - Live reactive signal reporting whether any fullscreen portal is active.
fn fullscreen_signal() -> Signal<bool> {
    FULLSCREEN_ACTIVE_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            return sig;
        }
        FULLSCREEN_DEPTH.with(|depth: &Cell<usize>| depth.set(0));
        let fresh: Signal<bool> = Signal::new(false);
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(fresh);
        }
        fresh
    })
}

/// Returns the shared reactive fullscreen signal observed by `EuvAppShell` and fullscreen-aware components.
///
/// # Returns
///
/// - `Signal<bool>` - Reactive fullscreen active flag (`true` while one or more fullscreen portals are open).
#[must_use]
pub(crate) fn use_fullscreen_active() -> Signal<bool> {
    fullscreen_signal()
}

/// Returns the thread-local reactive shell chrome reveal epoch signal, recreating it cleanly after reactive runtime resets.
///
/// # Returns
///
/// - `Signal<u64>` - Monotonic reveal epoch observed by `EuvAppShell` to unconditionally show top and bottom navigation chrome.
fn shell_chrome_reveal_signal() -> Signal<u64> {
    SHELL_CHROME_REVEAL_SIG.with(|slot: &RefCell<Option<Signal<u64>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            return sig;
        }
        let fresh: Signal<u64> = Signal::new(0);
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(fresh);
        }
        fresh
    })
}

/// Returns the shared reactive reveal epoch observed by `EuvAppShell` so any route transition immediately restores hidden top and bottom navigation chrome.
///
/// # Returns
///
/// - `Signal<u64>` - Monotonic shell chrome reveal epoch signal.
#[must_use]
pub(crate) fn use_shell_chrome_reveal_epoch() -> Signal<u64> {
    shell_chrome_reveal_signal()
}

/// Registers synchronous shell chrome pre-reveal and post-mount scroll-observer hooks for an active `EuvAppShell`.
///
/// # Arguments
///
/// - `Signal<bool>` - Shell liveness signal checked to prune stale entries after reactive runtime resets.
/// - `PreRevealFn` - Synchronous callback revealing top and bottom navigation chrome immediately before a route transition.
/// - `SyncScrollFn` - Lightweight callback attaching scroll auto-hide observers onto newly mounted outlet pages.
///
/// # Returns
///
/// - `u64` - Unique registration handle to pass to `unregister_shell_chrome_hooks` on shell cleanup.
pub(crate) fn register_shell_chrome_hooks<PreRevealFn, SyncScrollFn>(
    liveness_sig: Signal<bool>,
    pre_reveal: PreRevealFn,
    sync_scroll_observers: SyncScrollFn,
) -> u64
where
    PreRevealFn: Fn(bool) + 'static,
    SyncScrollFn: Fn() + 'static,
{
    let hook_id: u64 = SHELL_CHROME_PRE_REVEAL_NEXT_ID.with(|counter: &Cell<u64>| {
        let next_id: u64 = counter.get();
        counter.set(next_id.wrapping_add(1).max(1));
        next_id
    });
    let entry: ShellChromePreRevealEntry = ShellChromePreRevealEntry {
        id: hook_id,
        liveness_sig,
        pre_reveal: Rc::new(pre_reveal),
        sync_scroll_observers: Rc::new(sync_scroll_observers),
    };
    SHELL_CHROME_PRE_REVEAL_HOOKS.with(|slot: &RefCell<Vec<ShellChromePreRevealEntry>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.retain(|existing: &ShellChromePreRevealEntry| {
                ReactiveRuntime::untracked(|| existing.liveness_sig.try_get()).is_some()
            });
            guard.push(entry);
        }
    });
    hook_id
}

/// Unregisters a previously registered `EuvAppShell` synchronous chrome hook entry on scope disposal.
///
/// # Arguments
///
/// - `u64` - Registration identifier returned by `register_shell_chrome_hooks`.
pub(crate) fn unregister_shell_chrome_hooks(hook_id: u64) {
    SHELL_CHROME_PRE_REVEAL_HOOKS.with(|slot: &RefCell<Vec<ShellChromePreRevealEntry>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.retain(|existing: &ShellChromePreRevealEntry| existing.id != hook_id);
        }
    });
}

/// Synchronously invokes every live `EuvAppShell` chrome pre-reveal hook before a route transition mounts or presents the next page.
///
/// # Arguments
///
/// - `bool` - Whether open mobile navigation drawers should also be closed for this route transition.
pub(crate) fn request_shell_chrome_pre_reveal(close_drawer: bool) {
    Context::request_cancel_scroll_inertia();
    if SHELL_CHROME_PRE_REVEAL_REENTRANT.with(Cell::get) {
        return;
    }
    let live_hooks: Vec<Rc<dyn Fn(bool)>> =
        SHELL_CHROME_PRE_REVEAL_HOOKS.with(|slot: &RefCell<Vec<ShellChromePreRevealEntry>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                guard.retain(|entry: &ShellChromePreRevealEntry| {
                    ReactiveRuntime::untracked(|| entry.liveness_sig.try_get()).is_some()
                });
                guard
                    .iter()
                    .map(|entry: &ShellChromePreRevealEntry| Rc::clone(&entry.pre_reveal))
                    .collect()
            } else {
                Vec::new()
            }
        });
    if live_hooks.is_empty() {
        return;
    }
    SHELL_CHROME_PRE_REVEAL_REENTRANT.with(|flag: &Cell<bool>| flag.set(true));
    for callback in live_hooks.into_iter() {
        callback(close_drawer);
    }
    SHELL_CHROME_PRE_REVEAL_REENTRANT.with(|flag: &Cell<bool>| flag.set(false));
}

/// Synchronizes shell scroll auto-hide observers onto newly mounted or activated `EuvRouterOutlet` page wrappers.
pub(crate) fn sync_shell_chrome_scroll_observers() {
    if SHELL_CHROME_PRE_REVEAL_REENTRANT.with(Cell::get) {
        return;
    }
    let live_hooks: Vec<Rc<dyn Fn()>> =
        SHELL_CHROME_PRE_REVEAL_HOOKS.with(|slot: &RefCell<Vec<ShellChromePreRevealEntry>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                guard.retain(|entry: &ShellChromePreRevealEntry| {
                    ReactiveRuntime::untracked(|| entry.liveness_sig.try_get()).is_some()
                });
                guard
                    .iter()
                    .map(|entry: &ShellChromePreRevealEntry| {
                        Rc::clone(&entry.sync_scroll_observers)
                    })
                    .collect()
            } else {
                Vec::new()
            }
        });
    if live_hooks.is_empty() {
        return;
    }
    SHELL_CHROME_PRE_REVEAL_REENTRANT.with(|flag: &Cell<bool>| flag.set(true));
    for callback in live_hooks.into_iter() {
        callback();
    }
    SHELL_CHROME_PRE_REVEAL_REENTRANT.with(|flag: &Cell<bool>| flag.set(false));
}

/// Signals every active `EuvAppShell` to immediately reveal both top and bottom navigation bars, cancel residual scroll inertia, and re-anchor scroll auto-hide tracking.
pub(crate) fn request_shell_chrome_reveal() {
    request_shell_chrome_pre_reveal(true);
    let sig: Signal<u64> = shell_chrome_reveal_signal();
    let next_epoch: u64 = ReactiveRuntime::untracked(|| sig.try_get())
        .unwrap_or(0)
        .wrapping_add(1);
    let _: bool = sig.set(next_epoch);
}

/// Returns whether any fullscreen portal is currently active without creating a reactive dependency.
///
/// # Returns
///
/// - `bool` - `true` while fullscreen depth is greater than zero.
#[must_use]
pub(crate) fn is_fullscreen_active() -> bool {
    let sig: Signal<bool> = fullscreen_signal();
    ReactiveRuntime::untracked(|| sig.try_get()).unwrap_or(false)
}

/// Registers the live application `Context` so UI fullscreen transitions stay synchronized with `Context::immersive_fullscreen`.
///
/// Installs a single deduplicated root-attached observer so external fullscreen exits (e.g. browser `Esc`/`fullscreenchange` or OS exit) automatically dismiss all open fullscreen portals and restore pre-fullscreen inline layouts.
///
/// # Arguments
///
/// - `&Context` - Live application context handle.
pub(crate) fn bind_fullscreen_context(ctx: &Context) {
    FULLSCREEN_CONTEXT_HANDLE.with(|slot: &RefCell<Option<Context>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(ctx.clone());
        }
    });
    let ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
    let target_id: SignalId = ctx_fs_sig.id();
    let already_watching: bool =
        FULLSCREEN_WATCHER_GUARD.with(|slot: &RefCell<Option<FullscreenWatcherGuard>>| {
            slot.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<FullscreenWatcherGuard>>| {
                    guard.as_ref().map(|entry: &FullscreenWatcherGuard| {
                        entry.signal_id == target_id && entry.alive.get()
                    })
                })
                .unwrap_or(false)
        });
    if already_watching {
        return;
    }
    let alive: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let alive_cleanup: Rc<Cell<bool>> = Rc::clone(&alive);
    let prev_ctx_fs: Cell<bool> =
        Cell::new(ReactiveRuntime::untracked(|| ctx_fs_sig.try_get()).unwrap_or(false));
    let (watch_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            alive_cleanup.set(false);
        });
        Effect::new(move || {
            let cur: bool = ctx_fs_sig.get();
            let was: bool = prev_ctx_fs.replace(cur);
            if was && !cur {
                let _: usize = sync_external_fullscreen_exit();
            }
        })
    });
    FULLSCREEN_WATCHER_GUARD.with(|slot: &RefCell<Option<FullscreenWatcherGuard>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(FullscreenWatcherGuard {
                signal_id: target_id,
                alive,
            });
        }
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.attach_scope(root, watch_scope);
        },
        (),
    );
}

/// Returns the currently bound live `Context` if its reactive runtime is still active.
///
/// # Returns
///
/// - `Option<Context>` - Bound live context, or `None` if unbound or disposed.
fn live_fullscreen_context() -> Option<Context> {
    FULLSCREEN_CONTEXT_HANDLE.with(|slot: &RefCell<Option<Context>>| {
        let candidate: Option<Context> = slot
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<Context>>| guard.clone());
        candidate.filter(|ctx: &Context| {
            ReactiveRuntime::untracked(|| ctx.immersive_fullscreen_signal().try_get().is_some())
        })
    })
}

/// Verifies that `portal` is a live, visible, non-empty fullscreen portal in `tree` with no hidden ancestor.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `NodeId` - Fullscreen portal node handle.
///
/// # Returns
///
/// - `bool` - `true` only when `portal` is mounted as `NodeKind::Portal`, visible (`Display != None`, `opacity > 0.0`), has children, and has no hidden or zero-opacity ancestor.
#[must_use]
pub(crate) fn is_fullscreen_portal_visible(tree: &SceneTree, portal: NodeId) -> bool {
    if portal == NodeId::default() {
        return false;
    }
    let Some(node) = tree.get_node(portal) else {
        return false;
    };
    if !matches!(node.get_kind(), NodeKind::Portal) {
        return false;
    }
    if node.style_ref().get_layout().get_display() == Display::None
        || node.style_ref().get_paint().get_opacity() <= 0.0
        || !tree.has_children(portal)
    {
        return false;
    }
    let mut cur: Option<NodeId> = node.parent_id();
    while let Some(anc_id) = cur {
        let Some(anc) = tree.get_node(anc_id) else {
            return false;
        };
        if anc.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        if anc.style_ref().get_paint().get_opacity() <= 0.0 {
            let fading_in: bool = tree.get_transitions().iter().any(|tr: &NodeTransition| {
                tr.get_node() == anc_id && !tr.get_hide_on_complete() && tr.get_to_opacity() > 0.0
            });
            if !fading_in {
                return false;
            }
        }
        cur = anc.parent_id();
    }
    true
}

/// Enters OS immersive fullscreen strictly when `portal` is verified live and visible in `ctx`'s scene tree.
///
/// Guarantees strong 1:1 consistency between fullscreen component visibility and system fullscreen state: if the portal failed to mount, was hidden, or has no children, system fullscreen is not invoked.
///
/// # Arguments
///
/// - `&Context` - Live application context handle.
/// - `NodeId` - Fullscreen portal node handle expected to be visible.
///
/// # Returns
///
/// - `bool` - `true` when `portal` is verified visible and fullscreen entry succeeded; `false` otherwise.
#[must_use]
pub(crate) fn enter_fullscreen_for_portal(ctx: &Context, portal: NodeId) -> bool {
    bind_fullscreen_context(ctx);
    let visible: bool = ctx.get_scene().with_read(
        |tree: &SceneTree| EuvFullscreenContext::is_portal_visible(tree, portal),
        false,
    );
    if !visible {
        return false;
    }
    enter_fullscreen();
    true
}

/// Increments the global fullscreen depth counter, hiding shell navigation chrome and requesting OS immersive fullscreen on `0 -> 1`.
pub(crate) fn enter_fullscreen() {
    let sig: Signal<bool> = fullscreen_signal();
    let prev: usize = FULLSCREEN_DEPTH.with(|depth: &Cell<usize>| {
        let cur: usize = depth.get();
        depth.set(cur.saturating_add(1));
        cur
    });
    let live_ctx: Option<Context> = live_fullscreen_context();
    if let Some(ref ctx) = live_ctx {
        ctx.enter_immersive_fullscreen();
    }
    if prev == 0 {
        let _: bool = sig.set_if_changed(true);
        if live_ctx.is_none() {
            let _: bool = SystemCapabilities::dispatch_native_action(
                NATIVE_ACTION_FULLSCREEN,
                FULLSCREEN_ACTION_ON,
                "",
            );
        }
        Context::notify_frame_needed();
    }
}

/// Decrements the global fullscreen depth counter, restoring shell navigation chrome, dismissing any remaining fullscreen portals, and exiting OS immersive fullscreen on `1 -> 0`.
pub(crate) fn exit_fullscreen() {
    let sig: Signal<bool> = fullscreen_signal();
    let prev: usize = FULLSCREEN_DEPTH.with(|depth: &Cell<usize>| {
        let cur: usize = depth.get();
        depth.set(cur.saturating_sub(1));
        cur
    });
    let live_ctx: Option<Context> = live_fullscreen_context();
    if prev <= 1 {
        if let Some(ref ctx) = live_ctx {
            ctx.set_immersive_fullscreen(false);
        }
        let _: bool = sig.set_if_changed(false);
        let _: usize = EuvOverlayStack::dismiss_fullscreen();
        if live_ctx.is_none() {
            let _: bool = SystemCapabilities::dispatch_native_action(
                NATIVE_ACTION_FULLSCREEN,
                FULLSCREEN_ACTION_OFF,
                "",
            );
        }
        Context::notify_frame_needed();
    } else if let Some(ref ctx) = live_ctx {
        ctx.exit_immersive_fullscreen();
    }
}

/// Synchronizes an external browser or OS fullscreen exit (`Esc`, `fullscreenchange`, window exit) by dismissing all open fullscreen portals (`Z_INDEX_FULLSCREEN`) and resetting global immersive fullscreen state.
///
/// # Returns
///
/// - `usize` - Number of open fullscreen component portals dismissed back to inline layout.
pub(crate) fn sync_external_fullscreen_exit() -> usize {
    let dismissed: usize = EuvOverlayStack::dismiss_fullscreen();
    FULLSCREEN_DEPTH.with(|depth: &Cell<usize>| depth.set(0));
    if let Some(ctx) = live_fullscreen_context() {
        ctx.set_immersive_fullscreen(false);
    }
    FULLSCREEN_ACTIVE_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            let _: bool = sig.set_if_changed(false);
        }
    });
    Context::notify_frame_needed();
    dismissed
}

/// Resets the global fullscreen depth counter to zero and restores chrome visibility (useful for test cleanup).
pub(crate) fn reset_fullscreen_state() {
    let was_active: bool = FULLSCREEN_DEPTH.with(|depth: &Cell<usize>| depth.replace(0) > 0);
    let live_ctx: Option<Context> = live_fullscreen_context();
    if let Some(ref ctx) = live_ctx {
        ctx.set_immersive_fullscreen(false);
    }
    FULLSCREEN_CONTEXT_HANDLE.with(|slot: &RefCell<Option<Context>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = None;
        }
    });
    FULLSCREEN_WATCHER_GUARD.with(|slot: &RefCell<Option<FullscreenWatcherGuard>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = None;
        }
    });
    FULLSCREEN_ACTIVE_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            let _: bool = sig.set_if_changed(false);
        }
    });
    if was_active && live_ctx.is_none() {
        let _: bool = SystemCapabilities::dispatch_native_action(
            NATIVE_ACTION_FULLSCREEN,
            FULLSCREEN_ACTION_OFF,
            "",
        );
    }
}

/// Returns the thread-local reactive generation signal notified whenever the ambient theme provider changes.
///
/// # Returns
///
/// - `Signal<u64>` - Live generation counter signal in the active reactive runtime.
fn theme_provider_signal() -> Signal<u64> {
    ACTIVE_THEME_GEN.with(|slot: &RefCell<Option<Signal<u64>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            return sig;
        }
        let fresh: Signal<u64> = Signal::new(0);
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(fresh);
        }
        fresh
    })
}

/// Detaches the previous provider without disposing a recycled effect ID after a runtime reset.
///
/// # Returns
///
/// - `Option<Rc<SceneHandle>>` - Still-mounted scene when replacing a provider outside a render context.
fn detach_selection_theme_watch() -> Option<Rc<SceneHandle>> {
    let (effect, owner): (Effect, Weak<SceneHandle>) = SELECTION_THEME_WATCH.take()?;
    let scene: Rc<SceneHandle> = owner.upgrade()?;
    effect.dispose();
    Some(scene)
}

/// Binds the ambient palette to the scene once, including providers installed before mounting.
///
/// # Arguments
///
/// - `Memo<ThemeTokens>` - Current provider's reactive theme tokens.
/// - `Option<Rc<SceneHandle>>` - Previous scene when replacing a provider outside a render context.
fn bind_selection_theme(tokens: Memo<ThemeTokens>, previous: Option<Rc<SceneHandle>>) {
    if let Some((effect, owner)) = SELECTION_THEME_WATCH.take()
        && owner.strong_count() != 0
    {
        SELECTION_THEME_WATCH.set(Some((effect, owner)));
        return;
    }
    let scene: Option<Rc<SceneHandle>> = if Context::has() {
        Some(Rc::new(Context::current().get_scene().clone()))
    } else {
        previous
    };
    if let Some(scene) = scene {
        let owner: Weak<SceneHandle> = Rc::downgrade(&scene);
        let effect: Effect = Effect::new(move || {
            if let Some(current) = tokens.try_get() {
                current.sync_touch_selection_theme(&scene);
            }
        });
        SELECTION_THEME_WATCH.set(Some((effect, owner)));
    }
}

/// Registers the active application `UiThemeState` for reactive in-place theme updates across components.
///
/// # Arguments
///
/// - `UiThemeState` - Reactive theme controller to install as the ambient theme.
pub(crate) fn provide_theme(theme: UiThemeState) {
    let tokens: Memo<ThemeTokens> = theme.get_tokens();
    let previous: Option<Rc<SceneHandle>> = detach_selection_theme_watch();
    ACTIVE_THEME_STATE.with(|slot: &RefCell<Option<UiThemeState>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(theme);
        }
    });
    bind_selection_theme(tokens, previous);
    let gen_sig: Signal<u64> = theme_provider_signal();
    let next_gen: u64 = gen_sig.get_untracked().wrapping_add(1);
    let _: bool = gen_sig.set(next_gen);
}

/// Clears any ambient `UiThemeState` registered on the current thread.
pub(crate) fn clear_provided_theme() {
    drop(detach_selection_theme_watch());
    ACTIVE_THEME_STATE.with(|slot: &RefCell<Option<UiThemeState>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = None;
        }
    });
    ACTIVE_THEME_GEN.with(|slot: &RefCell<Option<Signal<u64>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            let next_gen: u64 = sig.get_untracked().wrapping_add(1);
            let _: bool = sig.set(next_gen);
        }
    });
}

/// Returns the ambient `UiThemeState` if one is active and its reactive signals are still alive.
///
/// # Returns
///
/// - `Option<UiThemeState>` - Active reactive theme controller, or `None` when none is provided.
#[must_use]
pub(crate) fn active_theme_state() -> Option<UiThemeState> {
    ACTIVE_THEME_STATE.with(|slot: &RefCell<Option<UiThemeState>>| {
        let candidate: Option<UiThemeState> = slot
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<UiThemeState>>| guard.clone());
        candidate.filter(|theme: &UiThemeState| {
            ReactiveRuntime::untracked(|| theme.get_tokens().try_get().is_some())
        })
    })
}

/// Resolves live `ThemeTokens` reactively from the ambient `UiThemeState`, falling back to `fallback`.
///
/// # Arguments
///
/// - `ThemeTokens` - Static fallback tokens used when no ambient theme is provided.
///
/// # Returns
///
/// - `ThemeTokens` - Current theme tokens (subscribing the active reactive observer when ambient theme exists).
#[must_use]
pub(crate) fn use_live_tokens(fallback: ThemeTokens) -> ThemeTokens {
    let _: u64 = theme_provider_signal().get();
    let tokens_opt: Option<Memo<ThemeTokens>> =
        ACTIVE_THEME_STATE.with(|slot: &RefCell<Option<UiThemeState>>| {
            slot.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<UiThemeState>>| {
                    guard.as_ref().map(UiThemeState::get_tokens)
                })
        });
    match tokens_opt {
        Some(tokens) => tokens.try_get().unwrap_or(fallback),
        None => fallback,
    }
}

/// Resolves live `ThemeTokens` without subscribing reactive observers (suitable for canvas painters and handlers).
///
/// # Arguments
///
/// - `ThemeTokens` - Static fallback tokens used when no ambient theme is provided.
///
/// # Returns
///
/// - `ThemeTokens` - Current theme tokens read without reactive tracking.
#[must_use]
pub(crate) fn live_tokens_untracked(fallback: ThemeTokens) -> ThemeTokens {
    let tokens_opt: Option<Memo<ThemeTokens>> =
        ACTIVE_THEME_STATE.with(|slot: &RefCell<Option<UiThemeState>>| {
            slot.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<UiThemeState>>| {
                    guard.as_ref().map(UiThemeState::get_tokens)
                })
        });
    let Some(tokens) = tokens_opt else {
        return fallback;
    };
    let Some(resolved) = ReactiveRuntime::untracked(|| tokens.try_get()) else {
        return fallback;
    };
    bind_selection_theme(tokens, None);
    resolved
}

/// Remaps one RGB-matched color entry from `pairs` while preserving `color`'s alpha channel.
///
/// # Arguments
///
/// - `Color` - Existing color value.
/// - `&[(Color, Color)]` - Ordered `(old_color, new_color)` semantic lookup pairs.
///
/// # Returns
///
/// - `Option<Color>` - Remapped color preserving original alpha if matched.
fn remap_color_from_pairs(color: Color, pairs: &[(Color, Color)]) -> Option<Color> {
    if color.get_alpha() == 0 {
        return None;
    }
    let red_val: u8 = color.get_red();
    let green_val: u8 = color.get_green();
    let blue_val: u8 = color.get_blue();
    let alpha_val: u8 = color.get_alpha();
    // Pass 1: exact RGBA match prevents opaque tokens (e.g. `#000000` dark bg) from hijacking translucent tokens (e.g. `overlay` or `ring`).
    for &(old_c, new_c) in pairs.iter() {
        if old_c.get_red() == red_val
            && old_c.get_green() == green_val
            && old_c.get_blue() == blue_val
            && old_c.get_alpha() == alpha_val
        {
            return Some(new_c);
        }
    }
    // Pass 2: RGB fallback preserving custom alpha, skipping translucent-specific source tokens when matching opaque colors.
    for &(old_c, new_c) in pairs.iter() {
        if old_c.get_alpha() != 255 && alpha_val == 255 {
            continue;
        }
        if old_c.get_red() == red_val
            && old_c.get_green() == green_val
            && old_c.get_blue() == blue_val
        {
            let next_a: u8 = if old_c.get_alpha() == alpha_val && old_c.get_alpha() != 255 {
                new_c.get_alpha()
            } else {
                alpha_val
            };
            return Some(Color::rgba(
                new_c.get_red(),
                new_c.get_green(),
                new_c.get_blue(),
                next_a,
            ));
        }
    }
    None
}

/// Remaps `color` through `pairs`, returning the original color when no semantic token matches.
///
/// # Arguments
///
/// - `Color` - Existing color value.
/// - `&[(Color, Color)]` - Ordered `(old_color, new_color)` semantic lookup pairs.
///
/// # Returns
///
/// - `Color` - Remapped (or unchanged) color.
fn remap_color_or_keep(color: Color, pairs: &[(Color, Color)]) -> Color {
    remap_color_from_pairs(color, pairs).unwrap_or(color)
}

/// Remaps a single foreground / icon color from `from` theme tokens onto `to` theme tokens.
///
/// Useful for canvas painters (such as `EuvIcon`) that receive a resolved color at mount time and need to stay
/// synchronized when the ambient `UiThemeState` switches themes in-place.
///
/// # Arguments
///
/// - `Color` - Color captured under `from`.
/// - `ThemeTokens` - Origin theme tokens at mount time.
/// - `ThemeTokens` - Live target theme tokens.
///
/// # Returns
///
/// - `Color` - Remapped foreground / icon color (unchanged when `from == to` or no token matches).
#[must_use]
pub(crate) fn remap_theme_color(color: Color, from: ThemeTokens, to: ThemeTokens) -> Color {
    if from == to || color.get_alpha() == 0 {
        return color;
    }
    let pairs: ThemeRemapPairs = build_theme_remap_pairs(from, to);
    let ThemeRemapPairs { text, .. } = pairs;
    remap_color_or_keep(color, &text)
}

/// Remaps a `Shadow` matching one of `old_g`'s elevation levels onto `new_g`.
///
/// # Arguments
///
/// - `Shadow` - Existing shadow specification.
/// - `ThemeGeometry` - Previous theme geometry tokens.
/// - `ThemeGeometry` - Next theme geometry tokens.
///
/// # Returns
///
/// - `Shadow` - Updated shadow specification.
fn remap_theme_shadow(shadow: Shadow, old_g: ThemeGeometry, new_g: ThemeGeometry) -> Shadow {
    if shadow == old_g.get_shadow_lg() {
        new_g.get_shadow_lg()
    } else if shadow == old_g.get_shadow_md() {
        new_g.get_shadow_md()
    } else if shadow == old_g.get_shadow_sm() {
        new_g.get_shadow_sm()
    } else if shadow == old_g.get_shadow_xs() {
        new_g.get_shadow_xs()
    } else {
        shadow
    }
}

/// Builds the directed semantic `(from, to)` color and geometry lookup tables for one theme hop.
///
/// # Arguments
///
/// - `ThemeTokens` - Source theme tokens.
/// - `ThemeTokens` - Target theme tokens.
///
/// # Returns
///
/// - `ThemeRemapPairs` - Precomputed surface, border, and text lookup tables.
pub(crate) fn build_theme_remap_pairs(from: ThemeTokens, to: ThemeTokens) -> ThemeRemapPairs {
    let op: ThemePalette = from.get_palette();
    let np: ThemePalette = to.get_palette();
    let oe: CodeThemePalette = CodeThemePalette::resolve(from.get_mode());
    let ne: CodeThemePalette = CodeThemePalette::resolve(to.get_mode());
    let surface: [(Color, Color); THEME_SURFACE_PAIR_COUNT] = [
        (op.get_card(), np.get_card()),
        (op.get_background(), np.get_background()),
        (op.get_muted(), np.get_muted()),
        (op.get_secondary(), np.get_secondary()),
        (op.get_accent(), np.get_accent()),
        (op.get_primary(), np.get_primary()),
        (op.get_destructive(), np.get_destructive()),
        (op.get_success(), np.get_success()),
        (op.get_warning(), np.get_warning()),
        (op.get_overlay(), np.get_overlay()),
        (op.get_switch_track_off(), np.get_switch_track_off()),
        (op.get_switch_thumb(), np.get_switch_thumb()),
        (op.get_media_surface(), np.get_media_surface()),
        (op.get_border(), np.get_border()),
        (op.get_foreground(), np.get_foreground()),
        (op.get_primary_foreground(), np.get_primary_foreground()),
        (op.get_secondary_foreground(), np.get_secondary_foreground()),
        (op.get_muted_foreground(), np.get_muted_foreground()),
        (op.get_card_foreground(), np.get_card_foreground()),
        (
            op.get_destructive_foreground(),
            np.get_destructive_foreground(),
        ),
        (op.get_success_foreground(), np.get_success_foreground()),
        (op.get_warning_foreground(), np.get_warning_foreground()),
        (op.get_ring(), np.get_ring()),
        (oe.get_background(), ne.get_background()),
        (oe.get_header_bg(), ne.get_header_bg()),
        (oe.get_line_highlight(), ne.get_line_highlight()),
        (oe.get_inline_code_bg(), ne.get_inline_code_bg()),
        (oe.get_quote_bg(), ne.get_quote_bg()),
        (oe.get_diff_unchanged_bg(), ne.get_diff_unchanged_bg()),
        (oe.get_border(), ne.get_border()),
        (oe.get_quote_border(), ne.get_quote_border()),
        (oe.get_keyword(), ne.get_keyword()),
        (oe.get_link(), ne.get_link()),
        (oe.get_diff_add(), ne.get_diff_add()),
        (oe.get_diff_del(), ne.get_diff_del()),
    ];
    let border: [(Color, Color); THEME_BORDER_PAIR_COUNT] = [
        (op.get_border(), np.get_border()),
        (oe.get_border(), ne.get_border()),
        (op.get_primary(), np.get_primary()),
        (op.get_ring(), np.get_ring()),
        (oe.get_quote_border(), ne.get_quote_border()),
        (op.get_destructive(), np.get_destructive()),
        (op.get_success(), np.get_success()),
        (op.get_warning(), np.get_warning()),
        (oe.get_link(), ne.get_link()),
        (oe.get_diff_add(), ne.get_diff_add()),
        (oe.get_diff_del(), ne.get_diff_del()),
        (oe.get_keyword(), ne.get_keyword()),
        (op.get_accent(), np.get_accent()),
        (op.get_muted(), np.get_muted()),
        (op.get_foreground(), np.get_foreground()),
        (op.get_muted_foreground(), np.get_muted_foreground()),
        (op.get_card(), np.get_card()),
        (op.get_background(), np.get_background()),
        (op.get_secondary(), np.get_secondary()),
        (op.get_switch_track_off(), np.get_switch_track_off()),
        (op.get_primary_foreground(), np.get_primary_foreground()),
        (op.get_card_foreground(), np.get_card_foreground()),
    ];
    let text: [(Color, Color); THEME_TEXT_PAIR_COUNT] = [
        (op.get_foreground(), np.get_foreground()),
        (op.get_card_foreground(), np.get_card_foreground()),
        (op.get_muted_foreground(), np.get_muted_foreground()),
        (op.get_primary_foreground(), np.get_primary_foreground()),
        (op.get_primary(), np.get_primary()),
        (op.get_secondary_foreground(), np.get_secondary_foreground()),
        (
            op.get_destructive_foreground(),
            np.get_destructive_foreground(),
        ),
        (op.get_destructive(), np.get_destructive()),
        (op.get_success_foreground(), np.get_success_foreground()),
        (op.get_success(), np.get_success()),
        (op.get_warning_foreground(), np.get_warning_foreground()),
        (op.get_warning(), np.get_warning()),
        (op.get_background(), np.get_background()),
        (op.get_card(), np.get_card()),
        (op.get_muted(), np.get_muted()),
        (op.get_accent(), np.get_accent()),
        (op.get_border(), np.get_border()),
        (oe.get_foreground(), ne.get_foreground()),
        (oe.get_line_number(), ne.get_line_number()),
        (oe.get_line_number_active(), ne.get_line_number_active()),
        (oe.get_comment(), ne.get_comment()),
        (oe.get_keyword(), ne.get_keyword()),
        (oe.get_control(), ne.get_control()),
        (oe.get_self_keyword(), ne.get_self_keyword()),
        (oe.get_operator(), ne.get_operator()),
        (oe.get_string(), ne.get_string()),
        (oe.get_escape(), ne.get_escape()),
        (oe.get_number(), ne.get_number()),
        (oe.get_constant(), ne.get_constant()),
        (oe.get_function(), ne.get_function()),
        (oe.get_ty(), ne.get_ty()),
        (oe.get_primitive(), ne.get_primitive()),
        (oe.get_parameter(), ne.get_parameter()),
        (oe.get_property(), ne.get_property()),
        (oe.get_punctuation(), ne.get_punctuation()),
        (oe.get_punct_colon(), ne.get_punct_colon()),
        (oe.get_punct_semi(), ne.get_punct_semi()),
        (oe.get_punct_dot(), ne.get_punct_dot()),
        (oe.get_inline_code_fg(), ne.get_inline_code_fg()),
        (oe.get_link(), ne.get_link()),
        (oe.get_diff_add(), ne.get_diff_add()),
        (oe.get_diff_del(), ne.get_diff_del()),
        (oe.get_diff_header(), ne.get_diff_header()),
        (oe.bracket_color(0), ne.bracket_color(0)),
        (oe.bracket_color(1), ne.bracket_color(1)),
        (oe.bracket_color(2), ne.bracket_color(2)),
        (oe.bracket_color(3), ne.bracket_color(3)),
        (oe.bracket_color(4), ne.bracket_color(4)),
    ];
    ThemeRemapPairs {
        surface,
        border,
        text,
        from_geometry: from.get_geometry(),
        to_geometry: to.get_geometry(),
    }
}

/// Remaps every theme-dependent paint property (background, gradient stops, border, shadow, focus ring) of `paint`.
///
/// Corner radii, sizes, and layout are never touched: every `DesignScheme` shares one canonical geometry, so a theme
/// switch is a pure paint update.
///
/// # Arguments
///
/// - `PaintStyle` - Source paint captured under the source theme.
/// - `&ThemeRemapPairs` - Directed semantic lookup tables.
///
/// # Returns
///
/// - `PaintStyle` - Paint restyled for the target theme (non-theme fields untouched).
pub(crate) fn remap_theme_paint(paint: PaintStyle, pairs: &ThemeRemapPairs) -> PaintStyle {
    let ThemeRemapPairs {
        surface,
        border,
        from_geometry,
        to_geometry,
        ..
    } = pairs;
    let mut next: PaintStyle = paint;
    if let Some(bg) = paint.background_color() {
        next.set_background(Some(remap_color_or_keep(bg, surface)));
    }
    if let Some(gradient) = paint.background_gradient() {
        next.set_gradient(Some(LinearGradient::new(
            gradient.get_angle_deg(),
            remap_color_or_keep(gradient.get_start_color(), surface),
            remap_color_or_keep(gradient.get_end_color(), surface),
        )));
    }
    let stroke: Border = paint.get_border();
    if stroke.get_width() > 0.0 {
        next.set_border(Border::new(
            stroke.get_width(),
            remap_color_or_keep(stroke.get_color(), border),
        ));
    }
    if let Some(ring) = paint.focus_ring_border() {
        next.set_focus_ring(Some(Border::new(
            ring.get_width(),
            remap_color_or_keep(ring.get_color(), border),
        )));
    }
    if let Some(sh) = paint.box_shadow() {
        next.set_shadow(Some(remap_theme_shadow(sh, *from_geometry, *to_geometry)));
    }
    next
}

/// Returns whether two paints agree on every theme-dependent color property (ignores radii, opacity, transform, cursor, events).
///
/// # Arguments
///
/// - `&PaintStyle` - Left paint.
/// - `&PaintStyle` - Right paint.
///
/// # Returns
///
/// - `bool` - `true` when background, gradient, border, shadow, and focus ring are identical.
fn theme_paint_eq(lhs: &PaintStyle, rhs: &PaintStyle) -> bool {
    lhs.background_color() == rhs.background_color()
        && lhs.background_gradient() == rhs.background_gradient()
        && lhs.get_border() == rhs.get_border()
        && lhs.box_shadow() == rhs.box_shadow()
        && lhs.focus_ring_border() == rhs.focus_ring_border()
}

/// Returns whether `paint` / `text` carry any visible theme-dependent color worth recording as a theme origin.
///
/// # Arguments
///
/// - `&PaintStyle` - Node paint.
/// - `Color` - Node text color.
///
/// # Returns
///
/// - `bool` - `true` when a background, gradient, border, shadow, focus ring, or visible text color exists.
fn has_theme_paint(paint: &PaintStyle, text: Color) -> bool {
    paint.background_color().is_some()
        || paint.background_gradient().is_some()
        || paint.get_border().get_width() > 0.0
        || paint.box_shadow().is_some()
        || paint.focus_ring_border().is_some()
        || text.get_alpha() > 0
}

/// Copies every theme-dependent color property from `themed` onto `target`, preserving radii and dynamic non-theme state.
///
/// # Arguments
///
/// - `&mut PaintStyle` - Live paint to update in place.
/// - `&PaintStyle` - Paint carrying the new theme-dependent values.
fn apply_theme_paint(target: &mut PaintStyle, themed: &PaintStyle) {
    target
        .set_background(themed.background_color())
        .set_gradient(themed.background_gradient())
        .set_border(themed.get_border())
        .set_shadow(themed.box_shadow())
        .set_focus_ring(themed.focus_ring_border());
}

/// Returns the cached directed lookup tables for `(from, to)`, building and caching them on first use.
///
/// # Arguments
///
/// - `&mut Vec<(ThemeKey, ThemeKey, ThemeRemapPairs)>` - Per-remap pair cache.
/// - `ThemeTokens` - Source theme tokens.
/// - `ThemeTokens` - Target theme tokens.
///
/// # Returns
///
/// - `ThemeRemapPairs` - Directed lookup tables.
fn cached_remap_pairs(
    cache: &mut Vec<(ThemeKey, ThemeKey, ThemeRemapPairs)>,
    from: ThemeTokens,
    to: ThemeTokens,
) -> ThemeRemapPairs {
    let from_key: ThemeKey = from.key();
    let to_key: ThemeKey = to.key();
    if let Some(&(_, _, pairs)) =
        cache
            .iter()
            .find(|entry: &&(ThemeKey, ThemeKey, ThemeRemapPairs)| {
                entry.0 == from_key && entry.1 == to_key
            })
    {
        return pairs;
    }
    let pairs: ThemeRemapPairs = build_theme_remap_pairs(from, to);
    cache.push((from_key, to_key, pairs));
    pairs
}

/// Marks every node in `nodes` as reactively theme-owned so generic in-place theme remaps skip their paint.
///
/// Components whose themed paint depends on interactive state (switch tracks, checkbox boxes, active tabs, slider
/// fills, ...) MUST mark those nodes and repaint them from `use_live_tokens()` inside their own reactive `Effect`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `&[NodeId]` - Component-owned node handles.
pub(crate) fn mark_theme_owned(tree: &mut SceneTree, nodes: &[NodeId]) {
    for &nid in nodes.iter() {
        tree.set_theme_owned(nid, true);
    }
}

/// Remaps colors, borders, radii, and shadows in-place across the scene subtree rooted at `root` without tearing down nodes or resetting scroll positions.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Root node handle of the subtree to restyle in-place.
/// - `ThemeTokens` - Previously applied theme tokens.
/// - `ThemeTokens` - Newly active theme tokens.
pub(crate) fn remap_subtree_theme_in_place(
    tree: &mut SceneTree,
    root: NodeId,
    old_tokens: ThemeTokens,
    new_tokens: ThemeTokens,
) {
    UiThemeState::remap_subtree_excluding(tree, root, None, old_tokens, new_tokens);
}

/// Remaps colors, borders, radii, and shadows in-place across the scene subtree rooted at `root`, optionally skipping an independently managed child subtree `exclude`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Root node handle of the subtree to restyle in-place.
/// - `Option<NodeId>` - Optional descendant root handle excluded from traversal.
/// - `ThemeTokens` - Previously applied theme tokens.
/// - `ThemeTokens` - Newly active theme tokens.
pub(crate) fn remap_subtree_theme_excluding(
    tree: &mut SceneTree,
    root: NodeId,
    exclude: Option<NodeId>,
    old_tokens: ThemeTokens,
    new_tokens: ThemeTokens,
) {
    let excluded: &[NodeId] = exclude.as_slice();
    remap_subtree_theme_excluding_nodes(tree, root, excluded, old_tokens, new_tokens);
}

/// Returns whether two colors have identical RGB channels (ignoring alpha).
///
/// # Arguments
///
/// - `Color` - Left color.
/// - `Color` - Right color.
///
/// # Returns
///
/// - `bool` - `true` when red, green, and blue channels match.
fn rgb_eq(lhs: Color, rhs: Color) -> bool {
    lhs.get_red() == rhs.get_red()
        && lhs.get_green() == rhs.get_green()
        && lhs.get_blue() == rhs.get_blue()
}

/// Composites an optional node background fill over its inherited opaque ancestor background.
///
/// # Arguments
///
/// - `Option<Color>` - Node background fill, if any.
/// - `Color` - Inherited opaque ancestor background.
///
/// # Returns
///
/// - `Color` - Resulting opaque effective background.
fn effective_bg_over(bg: Option<Color>, parent_bg: Color) -> Color {
    match bg {
        Some(fill) if fill.get_alpha() > 0 => blend_over(fill, parent_bg),
        _ => parent_bg,
    }
}

/// Returns whether `color` matches one of `palette`'s primary surface fill tokens.
///
/// # Arguments
///
/// - `Color` - Candidate opaque color.
/// - `ThemePalette` - Palette to compare against.
///
/// # Returns
///
/// - `bool` - `true` when `color` matches a semantic surface role in `palette`.
fn is_palette_surface(color: Color, palette: ThemePalette) -> bool {
    rgb_eq(color, palette.get_background())
        || rgb_eq(color, palette.get_card())
        || rgb_eq(color, palette.get_muted())
        || rgb_eq(color, palette.get_secondary())
        || rgb_eq(color, palette.get_accent())
        || rgb_eq(color, palette.get_primary())
        || rgb_eq(color, palette.get_destructive())
        || rgb_eq(color, palette.get_success())
        || rgb_eq(color, palette.get_warning())
}

/// Resolves `(init_old_bg, init_new_bg)` behind `root`, handling both callers that already updated ancestor chrome to
/// `new_tokens` (such as `EuvAppShell`) and callers whose ancestors are still painted in `old_tokens`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `NodeId` - Subtree root being remapped.
/// - `ThemeTokens` - Source theme tokens.
/// - `ThemeTokens` - Target theme tokens.
/// - `&ThemeRemapPairs` - Directed `(old_tokens -> new_tokens)` lookup tables.
///
/// # Returns
///
/// - `(Color, Color)` - `(parent_old_bg, parent_new_bg)` behind `root`.
fn resolve_root_ancestor_bgs(
    tree: &SceneTree,
    root: NodeId,
    old_tokens: ThemeTokens,
    new_tokens: ThemeTokens,
    hop_pairs: &ThemeRemapPairs,
) -> (Color, Color) {
    let op: ThemePalette = old_tokens.get_palette();
    let np: ThemePalette = new_tokens.get_palette();
    let mut chain: Vec<Color> = Vec::new();
    let mut cur: Option<NodeId> = tree.get_node(root).and_then(SceneNode::parent_id);
    while let Some(pid) = cur {
        let Some(pnode) = tree.get_node(pid) else {
            break;
        };
        if let Some(bg) = pnode.style_ref().get_paint().background_color()
            && bg.get_alpha() > 0
        {
            chain.push(bg);
            if bg.get_alpha() == 255 {
                break;
            }
        }
        cur = pnode.parent_id();
    }
    if chain.is_empty() {
        return (op.get_background(), np.get_background());
    }
    let mut eff_anc: Color = np.get_background().with_alpha(255);
    for bg in chain.into_iter().rev() {
        eff_anc = blend_over(bg, eff_anc);
    }
    if is_palette_surface(eff_anc, np) && !is_palette_surface(eff_anc, op) {
        let rev_pairs: ThemeRemapPairs = build_theme_remap_pairs(new_tokens, old_tokens);
        let init_old_bg: Color = remap_color_or_keep(eff_anc, &rev_pairs.surface);
        (init_old_bg, eff_anc)
    } else {
        let init_new_bg: Color = remap_color_or_keep(eff_anc, &hop_pairs.surface);
        (eff_anc, init_new_bg)
    }
}

/// Remaps a text color contextually against its origin ancestor background and enforces a hard WCAG contrast floor
/// against `new_eff_bg` so invisible text (`fg ~= bg`) is impossible after any theme switch.
///
/// # Arguments
///
/// - `Color` - Original text color captured under `from`.
/// - `Color` - Effective opaque background behind the node under `from`.
/// - `Color` - Effective opaque background behind the node under `to`.
/// - `ThemeTokens` - Origin theme tokens.
/// - `ThemeTokens` - Target theme tokens.
/// - `&ThemeRemapPairs` - Directed semantic lookup tables for `(from, to)`.
/// - `bool` - Whether to enforce the hard WCAG contrast floor (enabled for text and input nodes).
///
/// # Returns
///
/// - `Color` - Contrast-safe remapped text color.
fn remap_contextual_text(
    origin_text: Color,
    origin_eff_bg: Color,
    new_eff_bg: Color,
    from: ThemeTokens,
    to: ThemeTokens,
    pairs: &ThemeRemapPairs,
    enforce_contrast: bool,
) -> Color {
    if origin_text.get_alpha() == 0 {
        return origin_text;
    }
    let op: ThemePalette = from.get_palette();
    let np: ThemePalette = to.get_palette();
    let contextual: Option<Color> = if rgb_eq(origin_eff_bg, op.get_primary())
        && rgb_eq(origin_text, op.get_primary_foreground())
    {
        Some(np.get_primary_foreground())
    } else if rgb_eq(origin_eff_bg, op.get_destructive())
        && rgb_eq(origin_text, op.get_destructive_foreground())
    {
        Some(np.get_destructive_foreground())
    } else if rgb_eq(origin_eff_bg, op.get_success())
        && rgb_eq(origin_text, op.get_success_foreground())
    {
        Some(np.get_success_foreground())
    } else if rgb_eq(origin_eff_bg, op.get_warning())
        && rgb_eq(origin_text, op.get_warning_foreground())
    {
        Some(np.get_warning_foreground())
    } else if rgb_eq(origin_eff_bg, op.get_secondary())
        && rgb_eq(origin_text, op.get_secondary_foreground())
    {
        Some(np.get_secondary_foreground())
    } else if rgb_eq(origin_eff_bg, op.get_card()) && rgb_eq(origin_text, op.get_card_foreground())
    {
        Some(np.get_card_foreground())
    } else if (rgb_eq(origin_eff_bg, op.get_background())
        || rgb_eq(origin_eff_bg, op.get_muted())
        || rgb_eq(origin_eff_bg, op.get_accent()))
        && rgb_eq(origin_text, op.get_foreground())
    {
        Some(np.get_foreground())
    } else if (rgb_eq(origin_eff_bg, op.get_background())
        || rgb_eq(origin_eff_bg, op.get_card())
        || rgb_eq(origin_eff_bg, op.get_muted())
        || rgb_eq(origin_eff_bg, op.get_accent()))
        && rgb_eq(origin_text, op.get_muted_foreground())
    {
        Some(np.get_muted_foreground())
    } else {
        None
    };
    let oe: CodeThemePalette = CodeThemePalette::resolve(from.get_mode());
    let ne: CodeThemePalette = CodeThemePalette::resolve(to.get_mode());
    let is_code_surface: bool = CodeThemePalette::is_eva_editor_surface(origin_eff_bg);
    let code_pairs: [(Color, Color); 31] = [
        (oe.get_foreground(), ne.get_foreground()),
        (oe.get_line_number(), ne.get_line_number()),
        (oe.get_line_number_active(), ne.get_line_number_active()),
        (oe.get_comment(), ne.get_comment()),
        (oe.get_keyword(), ne.get_keyword()),
        (oe.get_control(), ne.get_control()),
        (oe.get_self_keyword(), ne.get_self_keyword()),
        (oe.get_operator(), ne.get_operator()),
        (oe.get_string(), ne.get_string()),
        (oe.get_escape(), ne.get_escape()),
        (oe.get_number(), ne.get_number()),
        (oe.get_constant(), ne.get_constant()),
        (oe.get_function(), ne.get_function()),
        (oe.get_ty(), ne.get_ty()),
        (oe.get_primitive(), ne.get_primitive()),
        (oe.get_parameter(), ne.get_parameter()),
        (oe.get_property(), ne.get_property()),
        (oe.get_punctuation(), ne.get_punctuation()),
        (oe.get_punct_colon(), ne.get_punct_colon()),
        (oe.get_punct_semi(), ne.get_punct_semi()),
        (oe.get_punct_dot(), ne.get_punct_dot()),
        (oe.get_inline_code_fg(), ne.get_inline_code_fg()),
        (oe.get_link(), ne.get_link()),
        (oe.get_diff_add(), ne.get_diff_add()),
        (oe.get_diff_del(), ne.get_diff_del()),
        (oe.get_diff_header(), ne.get_diff_header()),
        (oe.bracket_color(0), ne.bracket_color(0)),
        (oe.bracket_color(1), ne.bracket_color(1)),
        (oe.bracket_color(2), ne.bracket_color(2)),
        (oe.bracket_color(3), ne.bracket_color(3)),
        (oe.bracket_color(4), ne.bracket_color(4)),
    ];
    let code_mapped: Option<Color> = remap_color_from_pairs(origin_text, &code_pairs);
    if is_code_surface && let Some(matched) = code_mapped {
        return matched;
    }
    let ThemeRemapPairs { text, .. } = pairs;
    let candidate: Color = match contextual {
        Some(matched) => matched.with_alpha(origin_text.get_alpha()),
        None => remap_color_or_keep(origin_text, text),
    };
    if !enforce_contrast {
        return candidate;
    }
    let is_muted: bool = rgb_eq(origin_text, op.get_muted_foreground())
        || rgb_eq(origin_text, oe.get_comment())
        || rgb_eq(origin_text, oe.get_line_number())
        || code_mapped.is_some();
    let min_ratio: f32 = if is_muted {
        CONTRAST_MIN_MUTED
    } else {
        CONTRAST_MIN_TEXT
    };
    if contrast_ratio(candidate, new_eff_bg) >= min_ratio {
        return candidate;
    }
    let safe: Color = np.readable_foreground_on(new_eff_bg);
    if origin_text.get_alpha() < 255 {
        let preserved: Color = safe.with_alpha(origin_text.get_alpha());
        if contrast_ratio(preserved, new_eff_bg) >= min_ratio {
            return preserved;
        }
    }
    safe
}

/// Remaps an optional `hover_style` while ensuring any hover background remains readable beneath the container's resting text polarity.
///
/// # Arguments
///
/// - `Option<PaintStyle>` - Original hover paint style.
/// - `&ThemeRemapPairs` - Directed lookup tables.
/// - `ThemePalette` - Target theme palette.
/// - `Color` - Target effective background behind the node's parent.
/// - `Color` - Target effective resting background of this node.
///
/// # Returns
///
/// - `Option<PaintStyle>` - Contrast-safe remapped hover paint style.
fn remap_safe_hover(
    hover: Option<PaintStyle>,
    pairs: &ThemeRemapPairs,
    np: ThemePalette,
    parent_new_bg: Color,
    resting_new_bg: Color,
) -> Option<PaintStyle> {
    hover.map(|paint: PaintStyle| {
        let mut next: PaintStyle = remap_theme_paint(paint, pairs);
        if let Some(hover_bg) = next.background_color()
            && hover_bg.get_alpha() > 0
        {
            let eff_hover: Color = blend_over(hover_bg, parent_new_bg);
            let resting_fg: Color = np.readable_foreground_on(resting_new_bg);
            if contrast_ratio(resting_fg, eff_hover) < CONTRAST_MIN_MUTED {
                let accent_eff: Color = blend_over(np.get_accent(), parent_new_bg);
                let safe_bg: Color = if contrast_ratio(resting_fg, accent_eff) >= CONTRAST_MIN_TEXT
                {
                    np.get_accent()
                } else {
                    resting_new_bg
                };
                next.set_background(Some(safe_bg));
            }
        }
        next
    })
}

/// Remaps colors, borders, radii, and shadows in-place across the scene subtree rooted at `root`, skipping every descendant root listed in `excluded`.
///
/// Every node is restyled from its recorded theme-origin snapshot (single hop) rather than from the previously
/// applied theme, carrying `(old_eff_bg, new_eff_bg)` down the tree for contextual foreground pairing and enforcing
/// a hard WCAG contrast safety net so multi-hop switches never accumulate drift or produce invisible text.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Root node handle of the subtree to restyle in-place.
/// - `&[NodeId]` - Descendant root handles excluded from traversal.
/// - `ThemeTokens` - Previously applied theme tokens.
/// - `ThemeTokens` - Newly active theme tokens.
pub(crate) fn remap_subtree_theme_excluding_nodes(
    tree: &mut SceneTree,
    root: NodeId,
    excluded: &[NodeId],
    old_tokens: ThemeTokens,
    new_tokens: ThemeTokens,
) {
    if old_tokens == new_tokens {
        return;
    }
    let old_key_idx: u16 = old_tokens.key().lut_index() as u16;
    let np: ThemePalette = new_tokens.get_palette();
    let mut pair_cache: Vec<(ThemeKey, ThemeKey, ThemeRemapPairs)> = Vec::with_capacity(4);
    let hop_pairs: ThemeRemapPairs = cached_remap_pairs(&mut pair_cache, old_tokens, new_tokens);
    let (init_old_bg, init_new_bg): (Color, Color) =
        resolve_root_ancestor_bgs(tree, root, old_tokens, new_tokens, &hop_pairs);
    let mut stack: Vec<(NodeId, Color, Color)> = vec![(root, init_old_bg, init_new_bg)];
    while let Some((nid, parent_old_bg, parent_new_bg)) = stack.pop() {
        if excluded.contains(&nid) {
            continue;
        }
        let Some((cur_style, cur_hover, is_canvas, is_text_like)) = tree
            .get_node(nid)
            .filter(|node: &&SceneNode| node.get_alive())
            .map(|node: &SceneNode| {
                (
                    node.get_style(),
                    node.hover_paint(),
                    matches!(node.get_kind(), NodeKind::Canvas(_)),
                    matches!(node.get_kind(), NodeKind::Text(_) | NodeKind::Input(_)),
                )
            })
        else {
            continue;
        };
        let cur_paint: PaintStyle = cur_style.get_paint();
        let cur_eff_bg: Color = effective_bg_over(cur_paint.background_color(), parent_old_bg);
        if tree.is_theme_owned(nid) {
            let op: ThemePalette = old_tokens.get_palette();
            let (owned_old_bg, owned_new_bg): (Color, Color) = match cur_paint.background_color() {
                Some(bg) if bg.get_alpha() > 0 => {
                    if is_palette_surface(bg, np) && !is_palette_surface(bg, op) {
                        let rev_pairs: ThemeRemapPairs =
                            cached_remap_pairs(&mut pair_cache, new_tokens, old_tokens);
                        let prev_bg: Color = remap_color_or_keep(bg, &rev_pairs.surface);
                        (
                            blend_over(prev_bg, parent_old_bg),
                            blend_over(bg, parent_new_bg),
                        )
                    } else {
                        let next_bg: Color = remap_color_or_keep(bg, &hop_pairs.surface);
                        (
                            blend_over(bg, parent_old_bg),
                            blend_over(next_bg, parent_new_bg),
                        )
                    }
                }
                _ => (parent_old_bg, parent_new_bg),
            };
            for child in tree.children_iter(nid) {
                stack.push((child, owned_old_bg, owned_new_bg));
            }
            if is_canvas {
                tree.mark_dirty(nid, DIRTY_PAINT);
            }
            continue;
        }
        let cur_text: Color = cur_style.get_text().get_color();
        let recorded: Option<(ThemeTokens, ThemeBaseline)> =
            tree.theme_baseline(nid).and_then(|base: ThemeBaseline| {
                ThemeKey::from_lut_index(base.get_origin_key() as usize)
                    .map(|key: ThemeKey| (key.resolve(), base))
            });
        let consistent: Option<(ThemeTokens, ThemeBaseline)> =
            recorded.filter(|&(origin_tok, base): &(ThemeTokens, ThemeBaseline)| {
                let to_old: ThemeRemapPairs =
                    cached_remap_pairs(&mut pair_cache, origin_tok, old_tokens);
                let expected_paint: PaintStyle = remap_theme_paint(base.get_paint(), &to_old);
                let expected_text: Color = remap_contextual_text(
                    base.get_text_color(),
                    base.get_origin_eff_bg(),
                    cur_eff_bg,
                    origin_tok,
                    old_tokens,
                    &to_old,
                    is_text_like,
                );
                theme_paint_eq(&expected_paint, &cur_paint) && expected_text == cur_text
            });
        let (origin_tok, origin_paint, origin_text, origin_eff_bg, origin_hover, needs_record): (
            ThemeTokens,
            PaintStyle,
            Color,
            Color,
            Option<PaintStyle>,
            bool,
        ) = match consistent {
            Some((tok, base)) => (
                tok,
                base.get_paint(),
                base.get_text_color(),
                base.get_origin_eff_bg(),
                base.get_hover(),
                false,
            ),
            None => (old_tokens, cur_paint, cur_text, cur_eff_bg, cur_hover, true),
        };
        let to_new: ThemeRemapPairs = cached_remap_pairs(&mut pair_cache, origin_tok, new_tokens);
        let next_paint: PaintStyle = remap_theme_paint(origin_paint, &to_new);
        let next_eff_bg: Color = effective_bg_over(next_paint.background_color(), parent_new_bg);
        let next_text: Color = remap_contextual_text(
            origin_text,
            origin_eff_bg,
            next_eff_bg,
            origin_tok,
            new_tokens,
            &to_new,
            is_text_like,
        );
        let next_hover: Option<PaintStyle> =
            remap_safe_hover(origin_hover, &to_new, np, parent_new_bg, next_eff_bg);
        for child in tree.children_iter(nid) {
            stack.push((child, cur_eff_bg, next_eff_bg));
        }
        let paint_changed: bool = !theme_paint_eq(&next_paint, &cur_paint) || next_text != cur_text;
        let hover_changed: bool = next_hover != cur_hover;
        if needs_record && (has_theme_paint(&cur_paint, cur_text) || cur_hover.is_some()) {
            tree.set_theme_baseline(
                nid,
                Some(ThemeBaseline::new(
                    old_key_idx,
                    cur_paint,
                    cur_text,
                    cur_eff_bg,
                    cur_hover,
                )),
            );
        }
        let mut paint_dirty: bool = is_canvas;
        if let Some(node) = tree.get_node_mut(nid) {
            if paint_changed {
                let mut computed_style: Style = node.get_style();
                apply_theme_paint(computed_style.get_mut_paint(), &next_paint);
                computed_style.get_mut_text().set_color(next_text);
                node.set_style(computed_style);
                paint_dirty = true;
            }
            if hover_changed {
                node.set_hover_style(next_hover);
                paint_dirty = true;
            }
        }
        if paint_dirty {
            tree.mark_dirty(nid, DIRTY_PAINT);
        }
    }
    tree.mark_dirty(root, DIRTY_PAINT);
}
