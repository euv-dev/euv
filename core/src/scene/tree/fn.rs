use super::*;

/// Returns a monotonic wall-clock millisecond timestamp portable across Native and WebAssembly targets.
///
/// # Returns
///
/// - `u64` - Monotonic elapsed wall-clock milliseconds.
#[must_use]
pub(crate) fn context_monotonic_wall_ms() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        CONTEXT_MONOTONIC_ORIGIN
            .get_or_init(Instant::now)
            .elapsed()
            .as_millis() as u64
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        window()
            .and_then(|win: Window| win.performance())
            .map(|perf: Performance| perf.now().max(0.0) as u64)
            .unwrap_or(0)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        GuestSdkHost::host_now_monotonic_ns() / 1_000_000
    }
}

/// Runs `operation` with `ctx` bound as the active ambient `Context`, restoring any previous context on exit.
///
/// # Arguments
///
/// - `Context` - Framework context to bind during `operation`.
/// - `CallbackFn` - Closure executing declarative UI construction (`view!` or components).
///
/// # Returns
///
/// - `ReturnValue` - Value returned by `operation`.
pub(crate) fn with_context<CallbackFn, ReturnValue>(
    ctx: Context,
    operation: CallbackFn,
) -> ReturnValue
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    let previous: Option<Context> = ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
        slot.try_borrow_mut()
            .ok()
            .and_then(|mut borrowed: RefMut<'_, Option<Context>>| borrowed.replace(ctx))
    });
    let _guard: ContextGuard = ContextGuard::new(previous);
    operation()
}

/// Invokes `operation` with a reference to the active ambient `Context` without holding the thread-local `RefCell` borrow across re-entrant `with_context` calls.
///
/// # Arguments
///
/// - `CallbackFn` - Closure receiving a borrowed `&Context` reference.
///
/// # Returns
///
/// - `ReturnValue` - Value returned by `operation`.
pub(crate) fn with_current_context<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
where
    CallbackFn: FnOnce(&Context) -> ReturnValue,
{
    let active: Option<Context> = ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
        slot.try_borrow()
            .ok()
            .and_then(|borrowed: Ref<'_, Option<Context>>| borrowed.clone())
    });
    if let Some(ctx) = active {
        operation(&ctx)
    } else {
        let fallback: Context = Context::new(SceneHandle::new_tree(), PlatformKind::Headless);
        operation(&fallback)
    }
}

/// Executes `operation` against the active ambient `SceneTree` without cloning `Context` and with zero `RefCell` overhead inside `with_mount_batch`.
///
/// # Arguments
///
/// - `CallbackFn` - Scene mutation closure receiving `&mut SceneTree`.
/// - `ReturnValue` - Fallback value when the active tree is re-entrantly borrowed.
///
/// # Returns
///
/// - `ReturnValue` - Closure result or `fallback`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn with_active_scene_write<CallbackFn, ReturnValue>(
    operation: CallbackFn,
    fallback: ReturnValue,
) -> ReturnValue
where
    CallbackFn: FnOnce(&mut SceneTree) -> ReturnValue,
{
    let batch_entry: Option<(usize, NonNull<SceneTree>)> =
        ACTIVE_MOUNT_TREE.with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| slot.take());
    if let Some((inner_addr, mut tree_ptr)) = batch_entry {
        let _restore: MountBatchRestoreGuard = MountBatchRestoreGuard {
            saved: Some((inner_addr, tree_ptr)),
        };
        let tree_mut: &mut SceneTree = unsafe { tree_ptr.as_mut() };
        return operation(tree_mut);
    }
    let active_scene: Option<SceneHandle> =
        ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
            slot.try_borrow()
                .ok()
                .and_then(|borrowed: Ref<'_, Option<Context>>| {
                    borrowed
                        .as_ref()
                        .map(|ctx: &Context| ctx.get_scene().clone())
                })
        });
    if let Some(scene) = active_scene {
        scene.with_write(operation, fallback)
    } else {
        let fallback_scene: SceneHandle = SceneHandle::new_tree();
        fallback_scene.with_write(operation, fallback)
    }
}

/// Runs `operation` inside a single outer `SceneTree` write borrow when an ambient `Context` is active and not yet batched.
///
/// # Arguments
///
/// - `CallbackFn` - Mount closure whose nested `with_active_scene_write` calls share one outer borrow.
///
/// # Returns
///
/// - `ReturnValue` - Value produced by `operation`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn with_active_mount_batch<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    let already_batched: bool = ACTIVE_MOUNT_TREE
        .with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| slot.get().is_some());
    if already_batched {
        return operation();
    }
    let active_scene: Option<SceneHandle> =
        ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
            slot.try_borrow()
                .ok()
                .and_then(|borrowed: Ref<'_, Option<Context>>| {
                    borrowed
                        .as_ref()
                        .map(|ctx: &Context| ctx.get_scene().clone())
                })
        });
    if let Some(scene) = active_scene {
        scene.with_mount_batch(operation)
    } else {
        operation()
    }
}

/// Returns a cloned handle to the active ambient `Context`.
///
/// # Returns
///
/// - `Context` - Currently bound ambient framework context.
#[must_use]
pub(crate) fn current_context() -> Context {
    ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
        slot.try_borrow()
            .ok()
            .and_then(|borrowed: Ref<'_, Option<Context>>| borrowed.clone())
            .unwrap_or_else(|| Context::new(SceneHandle::new_tree(), PlatformKind::Headless))
    })
}

/// Returns `true` when an ambient `Context` is currently bound on this thread.
///
/// # Returns
///
/// - `bool` - Whether `with_context` or `App::mount` is active.
#[must_use]
pub(crate) fn has_context() -> bool {
    ACTIVE_CONTEXT.with(|slot: &RefCell<Option<Context>>| {
        slot.try_borrow()
            .map(|borrowed: Ref<'_, Option<Context>>| borrowed.is_some())
            .unwrap_or(false)
    })
}

/// Returns the active `PlatformKind` from the ambient `Context`.
///
/// # Returns
///
/// - `PlatformKind` - Execution platform kind.
#[must_use]
pub(crate) fn current_platform() -> PlatformKind {
    with_current_context(|ctx: &Context| ctx.get_platform())
}

/// Converts any string-like value into an owned `String` for declarative `view!` macro expansion.
///
/// # Arguments
///
/// - `ValueType` - String-like text value implementing `Into<String>`.
///
/// # Returns
///
/// - `String` - Owned UTF-8 text string.
#[must_use]
pub(crate) fn into_text<ValueType>(value: ValueType) -> String
where
    ValueType: Into<String>,
{
    value.into()
}

/// Registers a zero-allocation platform frame-wakeup callback invoked whenever reactive or scene state dirties an idle frame loop.
///
/// # Arguments
///
/// - `fn()` - Wakeup callback requesting the next host VSync or `requestAnimationFrame` presentation.
pub(crate) fn register_frame_wakeup(hook: fn()) {
    FRAME_WAKEUP_HOOK.store(hook as *mut (), Ordering::Release);
    if FRAME_NEEDED.load(Ordering::Acquire) {
        hook();
    }
}

/// Unregisters any active platform frame-wakeup callback.
pub(crate) fn clear_frame_wakeup() {
    FRAME_WAKEUP_HOOK.store(null_mut(), Ordering::Release);
}

/// Marks that pending reactive or scene updates require presentation and invokes the registered wakeup hook on idle-to-dirty edges.
#[inline(always)]
pub(crate) fn notify_frame_needed() {
    if !FRAME_NEEDED.load(Ordering::Relaxed) && !FRAME_NEEDED.swap(true, Ordering::AcqRel) {
        let raw: *mut () = FRAME_WAKEUP_HOOK.load(Ordering::Acquire);
        if !raw.is_null() {
            // SAFETY: `raw` is stored exclusively via `register_frame_wakeup` from a valid `fn()` pointer.
            let hook: fn() = unsafe { transmute::<*mut (), fn()>(raw) };
            hook();
        }
    }
}

/// Atomically consumes and clears the pending frame-wakeup flag before rendering a frame.
///
/// # Returns
///
/// - `bool` - `true` when at least one reactive or scene invalidation occurred since the previous take.
#[must_use]
#[inline(always)]
pub(crate) fn take_frame_needed() -> bool {
    FRAME_NEEDED.swap(false, Ordering::AcqRel)
}

/// Returns whether a reactive or scene invalidation has marked a new frame as needed without consuming the flag.
///
/// # Returns
///
/// - `bool` - `true` when a new frame presentation has been requested.
#[must_use]
#[inline(always)]
pub(crate) fn is_frame_needed() -> bool {
    FRAME_NEEDED.load(Ordering::Acquire)
}

/// Requests that the active application immediately cancel ongoing touch-fling inertia and smooth-scroll momentum.
pub(crate) fn request_cancel_scroll_inertia() {
    let _: bool = SCROLL_INERTIA_CANCEL_REQUESTED
        .try_with(|flag: &Cell<bool>| {
            flag.set(true);
            true
        })
        .unwrap_or(false);
}

/// Consumes and clears any pending scroll-inertia cancellation request for the current thread.
///
/// # Returns
///
/// - `bool` - `true` when active scroll inertia and smooth-scroll momentum should be halted immediately.
#[must_use]
pub(crate) fn take_cancel_scroll_inertia_request() -> bool {
    SCROLL_INERTIA_CANCEL_REQUESTED
        .try_with(|flag: &Cell<bool>| flag.replace(false))
        .unwrap_or(false)
}

/// Requests that the active desktop application toggle window maximization (zoom to screen work area or restore prior bounds, without entering fullscreen space).
pub(crate) fn request_toggle_window_maximize() {
    let _: bool = WINDOW_MAXIMIZE_TOGGLE_REQUESTED
        .try_with(|flag: &Cell<bool>| {
            flag.set(true);
            true
        })
        .unwrap_or(false);
    notify_frame_needed();
}

/// Consumes and clears any pending desktop window maximize-toggle request for the current thread.
///
/// # Returns
///
/// - `bool` - `true` when `App` should enqueue `WindowCommand::ToggleMaximize`.
#[must_use]
pub(crate) fn take_toggle_window_maximize_request() -> bool {
    WINDOW_MAXIMIZE_TOGGLE_REQUESTED
        .try_with(|flag: &Cell<bool>| flag.replace(false))
        .unwrap_or(false)
}

/// Returns `true` when any `SceneTree` borrow is currently active on the current thread.
///
/// # Returns
///
/// - `bool` - Whether a `SceneTree` read or write guard is active on this thread.
#[must_use]
#[inline(always)]
pub(crate) fn is_scene_borrowed() -> bool {
    SCENE_BORROW_DEPTH
        .try_with(|depth: &Cell<u32>| depth.get() > 0)
        .unwrap_or(false)
}

/// Records that `flush_effects` deferred effect execution until the active `SceneTree` borrow exits.
#[inline(always)]
pub(crate) fn defer_effect_flush_while_borrowed() {
    let _: Result<(), _> = DEFERRED_EFFECT_FLUSH.try_with(|flag: &Cell<bool>| {
        flag.set(true);
    });
    notify_frame_needed();
}

/// Returns `true` when a deferred reactive effect flush is queued for the current thread without clearing it.
///
/// # Returns
///
/// - `bool` - Whether deferred reactive effects are waiting for the outer scene borrow to drop.
#[must_use]
#[inline(always)]
pub(crate) fn has_deferred_effect_flush() -> bool {
    DEFERRED_EFFECT_FLUSH.try_with(Cell::get).unwrap_or(false)
}

/// Consumes and clears the thread-local deferred reactive effect flush flag.
///
/// # Returns
///
/// - `bool` - `true` when effects were deferred while a `SceneTree` borrow was active.
#[must_use]
#[inline(always)]
pub(crate) fn take_deferred_effect_flush() -> bool {
    DEFERRED_EFFECT_FLUSH
        .try_with(|flag: &Cell<bool>| flag.replace(false))
        .unwrap_or(false)
}

/// Resets thread-local scene borrow-depth tracking and deferred flush state during runtime resets.
pub(crate) fn reset_scene_borrow_state() {
    let _: Result<(), _> = SCENE_BORROW_DEPTH.try_with(|depth: &Cell<u32>| {
        depth.set(0);
    });
    let _: Result<(), _> = DEFERRED_EFFECT_FLUSH.try_with(|flag: &Cell<bool>| {
        flag.set(false);
    });
    FRAME_NEEDED.store(false, Ordering::Release);
}

/// Inserts a decoded RGBA8 `ImageBuffer` into the thread-local network image cache under `url`.
///
/// # Arguments
///
/// - `&str` - Canonical resolved image URL or asset path.
/// - `ImageBuffer` - Decoded RGBA8 image buffer.
pub(crate) fn cache_network_image(url: &str, buffer: ImageBuffer) {
    let _: Result<(), _> =
        NETWORK_IMAGE_CACHE.try_with(|slot: &RefCell<HashMap<String, ImageBuffer>>| {
            if let Ok(mut map) = slot.try_borrow_mut() {
                let _: Option<ImageBuffer> = map.insert(url.to_string(), buffer);
            }
        });
}

/// Decodes an inline `data:image/...;base64,...` URI into an `ImageBuffer` synchronously without network I/O.
///
/// # Arguments
///
/// - `&str` - Candidate image URL or data URI.
///
/// # Returns
///
/// - `Option<ImageBuffer>` - Decoded RGBA8 buffer when `url` is a valid raster image base64 data URI.
fn decode_inline_data_uri_image(url: &str) -> Option<ImageBuffer> {
    let rest: &str = url
        .strip_prefix("data:image/")
        .or_else(|| url.strip_prefix("DATA:IMAGE/"))?;
    let marker_idx: usize = rest.find(";base64,")?;
    let payload: &str = &rest[(marker_idx + 8)..];
    let raw_bytes: Vec<u8> = decode_base64(payload).ok()?;
    let decoded: DecodedRgbaImage = decode_raster_image_rgba(raw_bytes.as_slice()).ok()?;
    Some(decoded.into_image_buffer())
}

/// Looks up a previously decoded `ImageBuffer` for `url` in O(1) without triggering network I/O.
///
/// # Arguments
///
/// - `&str` - Canonical resolved image URL or asset path.
///
/// # Returns
///
/// - `Option<ImageBuffer>` - Cached RGBA8 image buffer when available.
#[must_use]
pub(crate) fn cached_network_image(url: &str) -> Option<ImageBuffer> {
    let trimmed: &str = url.trim();
    let hit: Option<ImageBuffer> = NETWORK_IMAGE_CACHE
        .try_with(|slot: &RefCell<HashMap<String, ImageBuffer>>| {
            slot.try_borrow()
                .ok()
                .and_then(|map: Ref<'_, HashMap<String, ImageBuffer>>| map.get(trimmed).cloned())
        })
        .ok()
        .flatten();
    if hit.is_some() {
        return hit;
    }
    if let Some(decoded) = decode_inline_data_uri_image(trimmed) {
        cache_network_image(trimmed, decoded.clone());
        return Some(decoded);
    }
    None
}

/// Clears all entries from the thread-local decoded network image cache and pending waiter registry.
pub(crate) fn clear_network_image_cache() {
    let _: Result<(), _> =
        NETWORK_IMAGE_CACHE.try_with(|slot: &RefCell<HashMap<String, ImageBuffer>>| {
            if let Ok(mut map) = slot.try_borrow_mut() {
                map.clear();
            }
        });
    let _: Result<(), _> = NETWORK_IMAGE_WAITERS.try_with(
        |slot: &RefCell<HashMap<String, Vec<NetworkImageCallback>>>| {
            if let Ok(mut map) = slot.try_borrow_mut() {
                map.clear();
            }
        },
    );
}

/// Finalizes an in-flight network image fetch for `url`, caching successful buffers and notifying all waiting callbacks.
///
/// # Arguments
///
/// - `&str` - Resolved image URL key.
/// - `Option<ImageBuffer>` - Decoded RGBA8 buffer on success, or `None` on load failure.
pub(crate) fn complete_network_image_load(url: &str, result: Option<ImageBuffer>) {
    if let Some(buf) = result.as_ref() {
        cache_network_image(url, buf.clone());
    }
    let waiters: Vec<NetworkImageCallback> = NETWORK_IMAGE_WAITERS
        .try_with(
            |slot: &RefCell<HashMap<String, Vec<NetworkImageCallback>>>| {
                slot.try_borrow_mut()
                    .ok()
                    .and_then(
                        |mut map: RefMut<'_, HashMap<String, Vec<NetworkImageCallback>>>| {
                            map.remove(url)
                        },
                    )
                    .unwrap_or_default()
            },
        )
        .unwrap_or_default();
    for callback_fn in waiters.into_iter() {
        callback_fn(result.clone());
    }
    notify_frame_needed();
}

/// Requests a decoded RGBA8 `ImageBuffer` for `url`, invoking `on_ready` immediately on cache hit or asynchronously once decoded on WebAssembly.
///
/// # Arguments
///
/// - `&str` - Resolved asset URL or path to load.
/// - `NetworkImageCallback` - Callback receiving `Some(ImageBuffer)` on success or `None` on failure.
pub(crate) fn request_network_image(url: &str, on_ready: NetworkImageCallback) {
    let trimmed: &str = url.trim();
    if trimmed.is_empty() {
        on_ready(None);
        return;
    }
    if let Some(hit) = cached_network_image(trimmed) {
        on_ready(Some(hit));
        return;
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        let should_fetch: bool = NETWORK_IMAGE_WAITERS
            .try_with(
                |slot: &RefCell<HashMap<String, Vec<NetworkImageCallback>>>| {
                    let Ok(mut map) = slot.try_borrow_mut() else {
                        return false;
                    };
                    if let Some(list) = map.get_mut(trimmed) {
                        list.push(on_ready.clone());
                        false
                    } else {
                        let _: Option<Vec<NetworkImageCallback>> =
                            map.insert(trimmed.to_string(), vec![on_ready.clone()]);
                        true
                    }
                },
            )
            .unwrap_or(false);
        if should_fetch {
            web_load_network_image(trimmed);
        }
    }
    #[cfg(any(not(target_arch = "wasm32"), feature = "guest-wasm"))]
    {
        on_ready(None);
    }
}

/// Canonicalizes an `f32` into deterministic `u32` bits collapsing `-0.0` and `NaN` bit patterns.
///
/// # Arguments
///
/// - `f32` - Floating-point style scalar.
///
/// # Returns
///
/// - `u32` - Canonical 32-bit bit representation.
#[inline(always)]
fn canon_f32_sig_bits(val: f32) -> u32 {
    if val.is_nan() {
        u32::MAX
    } else if val == 0.0 {
        0
    } else {
        val.to_bits()
    }
}

/// Mixes a 32-bit word into a 64-bit FNV-1a accumulator.
///
/// # Arguments
///
/// - `u64` - Running 64-bit hash state.
/// - `u32` - Next 32-bit payload word.
///
/// # Returns
///
/// - `u64` - Updated 64-bit hash state.
#[inline(always)]
fn fnv_mix_u32(acc: u64, word: u32) -> u64 {
    (acc ^ (word as u64)).wrapping_mul(0x0000_0100_0000_01B3)
}

/// Computes compact `(layout_sig, text_metric_sig)` 64-bit fingerprints for `style` in zero allocations.
///
/// Pure paint mutations (`background`, `gradient`, `color`, `border.color`, `radius`, `shadow`,
/// `opacity`, `transform`, `cursor`, `underline`, `strikethrough`) leave both signatures unchanged
/// so `DIRTY_PAINT` / `DIRTY_COMPOSITE` fast paths remain zero-layout-cost, while any mutation to
/// `LayoutStyle`, `border.width`, or glyph-measuring `TextStyle` properties changes the signature.
///
/// # Arguments
///
/// - `&Style` - Compiled node style to fingerprint.
///
/// # Returns
///
/// - `(u64, u64)` - Pair `(layout_sig, text_metric_sig)`.
#[must_use]
#[inline]
pub(crate) fn compute_style_sigs(style: &Style) -> (u64, u64) {
    let lay: &LayoutStyle = style.layout_ref();
    let vals: [f32; 7] = lay.get_length_vals();
    let margin: Edges = lay.get_margin();
    let padding: Edges = lay.get_padding();
    let mut lh: u64 = 0xCBF2_9CE4_8422_2325;
    lh = fnv_mix_u32(lh, lay.get_flags());
    lh = fnv_mix_u32(lh, lay.get_length_tags());
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[0]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[1]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[2]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[3]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[4]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[5]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(vals[6]));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_flex_grow()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_flex_shrink()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(margin.get_top()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(margin.get_right()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(margin.get_bottom()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(margin.get_left()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(padding.get_top()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(padding.get_right()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(padding.get_bottom()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(padding.get_left()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_row_gap()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_column_gap()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_top_val()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_right_val()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_bottom_val()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_left_val()));
    lh = fnv_mix_u32(lh, canon_f32_sig_bits(lay.get_aspect_ratio_val()));
    lh = fnv_mix_u32(lh, lay.get_z_index() as u32);
    lh = fnv_mix_u32(lh, u32::from(lay.get_grid_columns()));
    lh = fnv_mix_u32(
        lh,
        canon_f32_sig_bits(style.paint_ref().get_border().get_width()),
    );
    let txt: &TextStyle = style.text_ref();
    let fam_tag: u32 = match txt.get_family() {
        FontFamily::Sans => 0,
        FontFamily::Monospace => 1,
        FontFamily::Serif => 2,
    };
    let weight_tag: u32 = match txt.get_weight() {
        FontWeight::Light => 0,
        FontWeight::Normal => 1,
        FontWeight::Medium => 2,
        FontWeight::SemiBold => 3,
        FontWeight::Bold => 4,
    };
    let align_tag: u32 = match txt.get_align() {
        TextAlign::Left => 0,
        TextAlign::Center => 1,
        TextAlign::Right => 2,
    };
    let ov_tag: u32 = match txt.get_overflow() {
        TextOverflow::Wrap => 0,
        TextOverflow::Clip => 1,
        TextOverflow::Ellipsis => 2,
    };
    let packed_enums: u32 = fam_tag
        | (weight_tag << 3)
        | (align_tag << 7)
        | (ov_tag << 10)
        | (u32::from(txt.get_italic()) << 13);
    let mut th: u64 = 0xCBF2_9CE4_8422_2325;
    th = fnv_mix_u32(th, packed_enums);
    th = fnv_mix_u32(th, canon_f32_sig_bits(txt.get_font_size()));
    th = fnv_mix_u32(th, canon_f32_sig_bits(txt.get_line_height()));
    th = fnv_mix_u32(th, canon_f32_sig_bits(txt.get_letter_spacing()));
    (lh, th)
}
