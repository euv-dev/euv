use super::*;

/// Typed cross-component event emission and scoped subscription for `EventBus`.
impl EventBus {
    /// Emits a typed custom event `E` to all active cross-component listeners (frozen listeners coalesce until resumed).
    ///
    /// # Arguments
    ///
    /// - `ErrorType` - Custom event payload implementing `CustomEvent`.
    pub fn emit<ErrorType>(event: ErrorType)
    where
        ErrorType: CustomEvent,
    {
        let id: SignalId = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.ensure_event_channel::<ErrorType>(),
            SignalId::default(),
        );
        let channel: Signal<(u64, Option<ErrorType>)> = Signal::from_raw_id(id);
        let _: bool = {
            if let Some(mut updated_value) = channel.try_get_untracked() {
                {
                    let slot: &mut (u64, Option<ErrorType>) = &mut updated_value;
                    slot.0 = slot.0.wrapping_add(1);
                    slot.1 = Some(event);
                }
                channel.set(updated_value)
            } else {
                false
            }
        };
    }

    /// Subscribes a scope-owned listener invoked whenever custom event `E` is emitted across any component or page.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Event handler receiving `&E` (automatically cleaned up on unmount and paused during `PageRetention::Freeze`).
    ///
    /// # Returns
    ///
    /// - `Effect` - Scope-owned subscription effect handle.
    #[must_use]
    pub fn on<ErrorType, CallbackFn>(mut handler: CallbackFn) -> Effect
    where
        ErrorType: CustomEvent,
        CallbackFn: FnMut(&ErrorType) + 'static,
    {
        let id: SignalId = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.ensure_event_channel::<ErrorType>(),
            SignalId::default(),
        );
        let channel: Signal<(u64, Option<ErrorType>)> = Signal::from_raw_id(id);
        let seen_seq: Rc<Cell<u64>> = Rc::new(Cell::new(channel.get_untracked().0));
        Effect::new(move || {
            let (seq, payload): (u64, Option<ErrorType>) = channel.get();
            if seq != seen_seq.replace(seq)
                && let Some(ui_event) = payload.as_ref()
            {
                handler(ui_event);
            }
        })
    }
}
