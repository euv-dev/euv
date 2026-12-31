use super::*;

/// Bounded non-reentrant queue operations for `WebDeferredEventQueue`.
impl WebDeferredEventQueue {
    /// Enqueues `event` at the back of the FIFO queue, evicting the oldest entry if the queue reached `WEB_DEFERRED_EVENT_CAP`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred event queue.
    /// - `WebDeferredEvent` - Browser DOM event to buffer.
    pub fn push(&mut self, event: WebDeferredEvent) {
        if self.get_events().len() >= WEB_DEFERRED_EVENT_CAP {
            let _: Option<WebDeferredEvent> = self.get_mut_events().pop_front();
            let next_dropped: u64 = self.get_dropped_overflow().saturating_add(1);
            let _: &mut Self = self.set_dropped_overflow(next_dropped);
        }
        self.get_mut_events().push_back(event);
    }

    /// Drains all currently buffered events in FIFO order into `out` so the queue borrow can be released before dispatching into `App`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred event queue.
    /// - `&mut Vec<WebDeferredEvent>` - Caller-owned destination vector.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of drained events.
    pub fn drain_into(&mut self, out: &mut Vec<WebDeferredEvent>) -> usize {
        let count: usize = self.get_events().len();
        out.extend(self.get_mut_events().drain(..));
        count
    }

    /// Returns the number of currently buffered deferred events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Buffered event count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_events().len()
    }

    /// Returns `true` when no deferred events are buffered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_events().is_empty()
    }

    /// Returns how many oldest events were evicted due to exceeding `WEB_DEFERRED_EVENT_CAP`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Total overflow evictions.
    #[must_use]
    pub fn dropped_overflow_count(&self) -> u64 {
        self.get_dropped_overflow()
    }
}

/// Bounded exponential retry backoff and recovery methods for `WebFrameErrorTracker`.
impl WebFrameErrorTracker {
    /// Resets the consecutive error counter and retry deadline after a successful frame or recovery wakeup.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame error tracker.
    pub fn reset(&mut self) {
        let _: &mut Self = self.set_consecutive_errors(0).set_next_retry_ms(0.0);
    }

    /// Returns `true` when automatic retries are paused after reaching `WEB_FRAME_ERROR_BACKOFF_CAP`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame error tracker reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when consecutive errors reached or exceeded the backoff cap.
    #[must_use]
    pub fn is_paused_at_cap(&self) -> bool {
        self.get_consecutive_errors() >= WEB_FRAME_ERROR_BACKOFF_CAP
    }

    /// Returns `true` when consecutive Web frame errors require deferring the current render attempt at `now_ms`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame error tracker reference.
    /// - `f64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while retry backoff is active or the error cap has paused automatic retries.
    #[must_use]
    pub fn is_backoff_active(&self, now_ms: f64) -> bool {
        let count: u32 = self.get_consecutive_errors();
        if count == 0 {
            return false;
        }
        if count >= WEB_FRAME_ERROR_BACKOFF_CAP {
            return true;
        }
        let next_retry: f64 = self.get_next_retry_ms();
        next_retry > 0.0 && now_ms < next_retry
    }

    /// Records a Web frame step error at `now_ms`, advancing exponential retry backoff and returning the new error count.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame error tracker.
    /// - `f64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `u32` - Updated consecutive error count.
    pub fn record_error(&mut self, now_ms: f64) -> u32 {
        let next_count: u32 = self.get_consecutive_errors().saturating_add(1);
        let shift: u32 = next_count.saturating_sub(1).min(8);
        let factor: f64 = f64::from(1u32 << shift);
        let delay_ms: f64 =
            (WEB_FRAME_ERROR_BACKOFF_BASE_MS * factor).min(WEB_FRAME_ERROR_BACKOFF_MAX_MS);
        let _: &mut Self = self
            .set_consecutive_errors(next_count)
            .set_next_retry_ms(now_ms + delay_ms);
        next_count
    }

    /// Clears a cap-paused error tracker once `now_ms` has passed the backoff deadline on an explicit recovery wakeup.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame error tracker.
    /// - `f64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the cap-paused tracker was reset for retry.
    pub fn try_recover_on_wakeup(&mut self, now_ms: f64) -> bool {
        if self.is_paused_at_cap() && now_ms >= self.get_next_retry_ms() {
            self.reset();
            return true;
        }
        false
    }

    /// Returns `true` when `error_count` should emit a diagnostic log under bounded error logging limits.
    ///
    /// # Arguments
    ///
    /// - `u32` - Current consecutive error count returned by `record_error`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while within `WEB_FRAME_ERROR_LOG_LIMIT` or at exact `WEB_FRAME_ERROR_BACKOFF_CAP`.
    #[must_use]
    pub const fn should_log_error(error_count: u32) -> bool {
        error_count <= WEB_FRAME_ERROR_LOG_LIMIT || error_count == WEB_FRAME_ERROR_BACKOFF_CAP
    }
}

/// Browser continuous speech recognition helpers for `WebSpeechBridge`.
impl WebSpeechBridge {
    /// Starts continuous browser speech recognition (`SpeechRecognition` / `webkitSpeechRecognition`) with explicit `onerror` forwarding.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 recognition language tag (for example `"en-US"` or `"zh-CN"`).
    /// - `Rc<dyn Fn(String, bool)>` - Callback invoked with `(transcript, is_final)` for each recognized segment.
    /// - `Rc<dyn Fn(String)>` - Callback invoked with the error identifier whenever browser `onerror` fires or speech recognition is unavailable.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when continuous browser speech recognition started cleanly.
    pub fn web_speech_start_continuous_stt_with_error(
        lang: &str,
        on_result: Rc<dyn Fn(String, bool)>,
        on_error: Rc<dyn Fn(String)>,
    ) -> bool {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            Self::web_speech_stop();
            let Some(win) = window() else {
                on_error(WEB_SPEECH_ERR_UNAVAILABLE.to_string());
                return false;
            };
            let ctor_val: JsValue = Reflect::get(&win, &JsValue::from_str(WEB_SPEECH_CTOR_STD))
                .ok()
                .filter(|val: &JsValue| val.is_function())
                .or_else(|| {
                    Reflect::get(&win, &JsValue::from_str(WEB_SPEECH_CTOR_WEBKIT))
                        .ok()
                        .filter(|val: &JsValue| val.is_function())
                })
                .unwrap_or(JsValue::UNDEFINED);
            let Ok(ctor_fn) = ctor_val.dyn_into::<Function>() else {
                on_error(WEB_SPEECH_ERR_UNAVAILABLE.to_string());
                return false;
            };
            let Ok(rec) = Reflect::construct(&ctor_fn, &Array::new()) else {
                on_error(WEB_SPEECH_ERR_CONSTRUCT_FAILED.to_string());
                return false;
            };
            let _: Result<bool, JsValue> = Reflect::set(
                &rec,
                &JsValue::from_str(WEB_SPEECH_PROP_CONTINUOUS),
                &JsValue::TRUE,
            );
            let _: Result<bool, JsValue> = Reflect::set(
                &rec,
                &JsValue::from_str(WEB_SPEECH_PROP_INTERIM_RESULTS),
                &JsValue::TRUE,
            );
            let trimmed_lang: &str = lang.trim();
            if !trimmed_lang.is_empty() {
                let _: Result<bool, JsValue> = Reflect::set(
                    &rec,
                    &JsValue::from_str(WEB_SPEECH_PROP_LANG),
                    &JsValue::from_str(trimmed_lang),
                );
            }
            let result_cb: Rc<dyn Fn(String, bool)> = Rc::clone(&on_result);
            let on_result_closure: Closure<dyn FnMut(JsValue)> =
                Closure::wrap(Box::new(move |event: JsValue| {
                    let start_idx: u32 =
                        Reflect::get(&event, &JsValue::from_str(WEB_SPEECH_PROP_RESULT_INDEX))
                            .ok()
                            .and_then(|val: JsValue| val.as_f64())
                            .map(|num: f64| num.max(0.0) as u32)
                            .unwrap_or(0);
                    let Ok(results) =
                        Reflect::get(&event, &JsValue::from_str(WEB_SPEECH_PROP_RESULTS))
                    else {
                        return;
                    };
                    let total: u32 =
                        Reflect::get(&results, &JsValue::from_str(WEB_SPEECH_PROP_LENGTH))
                            .ok()
                            .and_then(|val: JsValue| val.as_f64())
                            .map(|num: f64| num.max(0.0) as u32)
                            .unwrap_or(0);
                    for idx in start_idx..total {
                        let Ok(item) = Reflect::get(&results, &JsValue::from(idx)) else {
                            continue;
                        };
                        let is_final: bool =
                            Reflect::get(&item, &JsValue::from_str(WEB_SPEECH_PROP_IS_FINAL))
                                .ok()
                                .and_then(|val: JsValue| val.as_bool())
                                .unwrap_or(false);
                        let Ok(alt) = Reflect::get(&item, &JsValue::from(0u32)) else {
                            continue;
                        };
                        let transcript: String =
                            Reflect::get(&alt, &JsValue::from_str(WEB_SPEECH_PROP_TRANSCRIPT))
                                .ok()
                                .and_then(|val: JsValue| val.as_string())
                                .unwrap_or_default();
                        if !transcript.is_empty() {
                            result_cb(transcript, is_final);
                        }
                    }
                }) as Box<dyn FnMut(JsValue)>);
            let error_cb: Rc<dyn Fn(String)> = Rc::clone(&on_error);
            let on_error_closure: Closure<dyn FnMut(JsValue)> =
                Closure::wrap(Box::new(move |event: JsValue| {
                    let reason: String =
                        Reflect::get(&event, &JsValue::from_str(WEB_SPEECH_PROP_ERROR))
                            .ok()
                            .and_then(|val: JsValue| val.as_string())
                            .filter(|msg: &String| !msg.is_empty())
                            .unwrap_or_else(|| WEB_SPEECH_ERR_UNKNOWN.to_string());
                    error_cb(reason);
                }) as Box<dyn FnMut(JsValue)>);
            let _: Result<bool, JsValue> = Reflect::set(
                &rec,
                &JsValue::from_str(WEB_SPEECH_PROP_ONRESULT),
                on_result_closure.as_ref(),
            );
            let _: Result<bool, JsValue> = Reflect::set(
                &rec,
                &JsValue::from_str(WEB_SPEECH_PROP_ONERROR),
                on_error_closure.as_ref(),
            );
            let start_ok: bool = Reflect::get(&rec, &JsValue::from_str(WEB_SPEECH_METHOD_START))
                .ok()
                .and_then(|val: JsValue| val.dyn_into::<Function>().ok())
                .is_some_and(|start_fn: Function| {
                    Reflect::apply(&start_fn, &rec, &Array::new()).is_ok()
                });
            if !start_ok {
                let _: Result<bool, JsValue> = Reflect::set(
                    &rec,
                    &JsValue::from_str(WEB_SPEECH_PROP_ONRESULT),
                    &JsValue::NULL,
                );
                let _: Result<bool, JsValue> = Reflect::set(
                    &rec,
                    &JsValue::from_str(WEB_SPEECH_PROP_ONERROR),
                    &JsValue::NULL,
                );
                on_error(WEB_SPEECH_ERR_START_FAILED.to_string());
                return false;
            }
            WEB_SPEECH_SESSION.with(|slot: &RefCell<Option<WebSpeechSession>>| {
                if let Ok(mut guard) = slot.try_borrow_mut() {
                    *guard = Some(WebSpeechSession {
                        recognition: rec,
                        on_result_closure,
                        on_error_closure,
                    });
                }
            });
            true
        }
        #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
        {
            let _: &str = lang;
            let _: Rc<dyn Fn(String, bool)> = on_result;
            on_error(WEB_SPEECH_ERR_UNAVAILABLE.to_string());
            false
        }
    }

    /// Stops any active browser continuous speech recognition session and releases its JS closures.
    pub fn web_speech_stop() {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let prev: Option<WebSpeechSession> =
                WEB_SPEECH_SESSION.with(|slot: &RefCell<Option<WebSpeechSession>>| {
                    slot.try_borrow_mut()
                        .ok()
                        .and_then(|mut guard: RefMut<'_, Option<WebSpeechSession>>| guard.take())
                });
            if let Some(session) = prev {
                let WebSpeechSession {
                    recognition,
                    on_result_closure,
                    on_error_closure,
                } = session;
                let _: Result<bool, JsValue> = Reflect::set(
                    &recognition,
                    &JsValue::from_str(WEB_SPEECH_PROP_ONRESULT),
                    &JsValue::NULL,
                );
                let _: Result<bool, JsValue> = Reflect::set(
                    &recognition,
                    &JsValue::from_str(WEB_SPEECH_PROP_ONERROR),
                    &JsValue::NULL,
                );
                if let Some(stop_fn) =
                    Reflect::get(&recognition, &JsValue::from_str(WEB_SPEECH_METHOD_STOP))
                        .ok()
                        .and_then(|val: JsValue| val.dyn_into::<Function>().ok())
                {
                    let _: Result<JsValue, JsValue> =
                        Reflect::apply(&stop_fn, &recognition, &Array::new());
                }
                drop(on_result_closure);
                drop(on_error_closure);
            }
        }
    }
}
