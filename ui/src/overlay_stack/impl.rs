use super::*;

/// Unified overlay stack management operations for `EuvOverlayStack`.
impl EuvOverlayStack {
    /// Publishes the current active overlay depth into the reactive count signal if alive.
    fn sync_active_count_signal() {
        let count: usize = Self::active_count();
        OVERLAY_STACK_COUNT_SIG.with(|slot: &RefCell<Option<Signal<usize>>>| {
            if let Ok(guard) = slot.try_borrow()
                && let Some(sig) = *guard
                && ReactiveRuntime::untracked(|| sig.try_get().is_some())
            {
                let _: bool = sig.set_if_changed(count);
            }
        });
    }

    /// Returns a reactive signal tracking the number of currently open overlays.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Live reactive active overlay depth signal.
    #[must_use]
    pub fn active_count_signal() -> Signal<usize> {
        let reset_detected: bool =
            OVERLAY_STACK_COUNT_SIG.with(|slot: &RefCell<Option<Signal<usize>>>| {
                slot.try_borrow()
                    .ok()
                    .and_then(|guard: Ref<'_, Option<Signal<usize>>>| *guard)
                    .is_some_and(|sig: Signal<usize>| {
                        ReactiveRuntime::untracked(|| sig.try_get().is_none())
                    })
            });
        if reset_detected {
            OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
                if let Ok(mut list) = stack.try_borrow_mut() {
                    list.clear();
                }
            });
        }
        let count: usize = Self::active_count();
        OVERLAY_STACK_COUNT_SIG.with(|slot: &RefCell<Option<Signal<usize>>>| {
            if let Ok(guard) = slot.try_borrow()
                && let Some(sig) = *guard
                && ReactiveRuntime::untracked(|| sig.try_get().is_some())
            {
                let _: bool = sig.set_if_changed(count);
                return sig;
            }
            let fresh: Signal<usize> = Signal::new(count);
            if let Ok(mut guard) = slot.try_borrow_mut() {
                *guard = Some(fresh);
            }
            fresh
        })
    }

    /// Registers an open overlay onto the unified dismissal stack and returns its unique entry ID.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable overlay label.
    /// - `i32` - Layer stacking z-index (`Z_INDEX_MODAL`, `Z_INDEX_DRAWER`, etc.).
    /// - `CallbackFn` - Closure closing the overlay when dismissed by system back.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique registration ID used to remove the entry upon manual dismissal.
    pub fn push<CallbackFn>(label: &str, z_index: i32, on_dismiss: CallbackFn) -> u64
    where
        CallbackFn: FnMut() + 'static,
    {
        let id: u64 = OVERLAY_STACK_NEXT_ID.with(|seq: &Cell<u64>| {
            let cur: u64 = seq.get();
            seq.set(cur.wrapping_add(1).max(1));
            cur
        });
        let entry: OverlayStackEntry = OverlayStackEntry {
            id,
            label: label.to_string(),
            z_index,
            on_dismiss: Rc::new(RefCell::new(on_dismiss)),
        };
        OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
            if let Ok(mut list) = stack.try_borrow_mut() {
                list.push(entry);
            }
        });
        Self::sync_active_count_signal();
        id
    }

    /// Removes an overlay entry by `id` when closed outside the back-stack path (e.g. close button or scrim tap).
    ///
    /// # Arguments
    ///
    /// - `u64` - Registration ID returned by `push`.
    pub fn remove(id: u64) {
        if id == 0 {
            return;
        }
        OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
            if let Ok(mut list) = stack.try_borrow_mut() {
                list.retain(|entry: &OverlayStackEntry| entry.get_id() != id);
            }
        });
        Self::sync_active_count_signal();
    }

    /// Dismisses ONLY the highest-priority (`z_index`, then most recent `id`) active overlay in LIFO order.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if an active overlay was dismissed; `false` if the overlay stack is empty.
    pub fn dismiss_top() -> bool {
        let top_cb: Option<Rc<RefCell<dyn FnMut()>>> =
            OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
                let Ok(mut list) = stack.try_borrow_mut() else {
                    return None;
                };
                if list.is_empty() {
                    return None;
                }
                let mut best_idx: usize = 0;
                for item_index in 1..list.len() {
                    let alpha_val: &OverlayStackEntry = &list[best_idx];
                    let blue_val: &OverlayStackEntry = &list[item_index];
                    if blue_val.get_z_index() > alpha_val.get_z_index()
                        || (blue_val.get_z_index() == alpha_val.get_z_index()
                            && blue_val.get_id() > alpha_val.get_id())
                    {
                        best_idx = item_index;
                    }
                }
                let removed: OverlayStackEntry = list.remove(best_idx);
                let OverlayStackEntry { on_dismiss, .. } = removed;
                Some(on_dismiss)
            });
        if let Some(callback_fn) = top_cb {
            Self::sync_active_count_signal();
            if let Ok(mut func) = callback_fn.try_borrow_mut() {
                func();
            }
            return true;
        }
        false
    }

    /// Dismisses every active overlay currently open in top-to-bottom LIFO order.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of overlays dismissed.
    pub fn dismiss_all() -> usize {
        let mut closed: usize = 0;
        while Self::dismiss_top() {
            closed += 1;
        }
        closed
    }

    /// Dismisses all active fullscreen overlays (`z_index >= Z_INDEX_FULLSCREEN`) in top-to-bottom LIFO order.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of fullscreen overlays dismissed.
    pub fn dismiss_fullscreen() -> usize {
        let mut closed: usize = 0;
        loop {
            let top_fs_cb: Option<Rc<RefCell<dyn FnMut()>>> =
                OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
                    let Ok(mut list) = stack.try_borrow_mut() else {
                        return None;
                    };
                    let mut best_idx: Option<usize> = None;
                    for (item_index, entry) in list.iter().enumerate() {
                        if entry.get_z_index() < Z_INDEX_FULLSCREEN {
                            continue;
                        }
                        let replace_best: bool = match best_idx {
                            None => true,
                            Some(prev_i) => {
                                let prev: &OverlayStackEntry = &list[prev_i];
                                entry.get_z_index() > prev.get_z_index()
                                    || (entry.get_z_index() == prev.get_z_index()
                                        && entry.get_id() > prev.get_id())
                            }
                        };
                        if replace_best {
                            best_idx = Some(item_index);
                        }
                    }
                    let idx: usize = best_idx?;
                    let removed: OverlayStackEntry = list.remove(idx);
                    let OverlayStackEntry { on_dismiss, .. } = removed;
                    Some(on_dismiss)
                });
            if let Some(callback_fn) = top_fs_cb {
                Self::sync_active_count_signal();
                if let Ok(mut func) = callback_fn.try_borrow_mut() {
                    func();
                }
                closed += 1;
            } else {
                break;
            }
        }
        closed
    }

    /// Returns whether any fullscreen overlay (`z_index >= Z_INDEX_FULLSCREEN`) is currently registered on the stack.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one fullscreen portal is open.
    #[must_use]
    pub fn has_fullscreen() -> bool {
        OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
            stack
                .try_borrow()
                .map(|list: Ref<'_, Vec<OverlayStackEntry>>| {
                    list.iter()
                        .any(|entry: &OverlayStackEntry| entry.get_z_index() >= Z_INDEX_FULLSCREEN)
                })
                .unwrap_or(false)
        })
    }

    /// Returns the number of currently open overlays registered in the stack.
    ///
    /// # Returns
    ///
    /// - `usize` - Active overlay depth.
    #[must_use]
    pub fn active_count() -> usize {
        OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
            stack
                .try_borrow()
                .map(|list: Ref<'_, Vec<OverlayStackEntry>>| list.len())
                .unwrap_or(0)
        })
    }

    /// Returns the ordered labels of all currently open overlays (bottom to top).
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Active overlay labels.
    #[must_use]
    pub fn active_labels() -> Vec<String> {
        OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
            stack
                .try_borrow()
                .map(|list: Ref<'_, Vec<OverlayStackEntry>>| {
                    list.iter()
                        .map(|entry: &OverlayStackEntry| entry.get_label().clone())
                        .collect()
                })
                .unwrap_or_default()
        })
    }

    /// Clears all registered entries without invoking callbacks (useful for test reset).
    pub fn clear() {
        OVERLAY_STACK_ENTRIES.with(|stack: &RefCell<Vec<OverlayStackEntry>>| {
            if let Ok(mut list) = stack.try_borrow_mut() {
                list.clear();
            }
        });
        Self::sync_active_count_signal();
    }

    /// Binds a boolean open signal (`EuvModal`, `EuvDrawer`, `EuvSheet`, `EuvAlertDialog`, etc.) to the unified overlay stack.
    ///
    /// # Arguments
    ///
    /// - `Signal<bool>` - Controlled overlay visibility signal.
    /// - `&str` - Diagnostic overlay label.
    /// - `i32` - Layer z-index priority.
    ///
    /// # Returns
    ///
    /// - `Effect` - Reactive effect keeping the stack synchronized with `open`.
    pub fn bind_signal(open: Signal<bool>, label: &str, z_index: i32) -> Effect {
        let entry_id: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let cleanup_id: Rc<Cell<u64>> = Rc::clone(&entry_id);
        ReactiveRuntime::on_cleanup(move || {
            let stale_id: u64 = cleanup_id.replace(0);
            if stale_id != 0 {
                Self::remove(stale_id);
            }
        });
        let label_owned: String = label.to_string();
        Effect::new(move || {
            let is_open: bool = open.get();
            let cur_id: u64 = entry_id.get();
            if is_open && cur_id == 0 {
                let id_holder: Rc<Cell<u64>> = Rc::clone(&entry_id);
                let new_id: u64 = Self::push(&label_owned, z_index, move || {
                    id_holder.set(0);
                    let _: bool = open.set_if_changed(false);
                });
                entry_id.set(new_id);
            } else if !is_open && cur_id != 0 {
                entry_id.set(0);
                Self::remove(cur_id);
            }
        })
    }
}
