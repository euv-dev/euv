use super::*;

/// Detects the compile-time target `PlatformKind` for the current binary.
///
/// # Returns
///
/// - `PlatformKind` - Active platform kind (`iPadOS` is refined dynamically on iOS via `UIDevice`).
#[must_use]
pub(crate) fn detect_current_platform() -> PlatformKind {
    if let Some(overridden) = PlatformKind::guest_host_override() {
        return overridden;
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        PlatformKind::Web
    }
    #[cfg(target_env = "ohos")]
    {
        PlatformKind::HarmonyOs
    }
    #[cfg(target_os = "android")]
    {
        PlatformKind::Android
    }
    #[cfg(target_os = "ios")]
    {
        ios_detect_platform_kind()
    }
    #[cfg(target_os = "watchos")]
    {
        PlatformKind::Wearable
    }
    #[cfg(target_os = "macos")]
    {
        PlatformKind::MacOs
    }
    #[cfg(target_os = "windows")]
    {
        PlatformKind::Windows
    }
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    {
        PlatformKind::Linux
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        PlatformKind::Headless
    }
    #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
    {
        PlatformKind::Headless
    }
}

/// Instantiates the native `PlatformBackend` for the active compile target.
///
/// # Returns
///
/// - `Box<dyn PlatformBackend>` - Ready-to-use native OS or web platform backend.
#[must_use]
pub(crate) fn create_native_platform() -> Box<dyn PlatformBackend> {
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        Box::new(WebPlatform::default())
    }
    #[cfg(target_env = "ohos")]
    {
        Box::new(HarmonyPlatform::default())
    }
    #[cfg(target_os = "android")]
    {
        Box::new(AndroidPlatform::default())
    }
    #[cfg(target_os = "ios")]
    {
        Box::new(IosPlatform::default())
    }
    #[cfg(target_os = "watchos")]
    {
        Box::new(WearablePlatform::for_vendor(WearableVendor::WatchOs))
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(MacOsPlatform::default())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(WindowsPlatform::default())
    }
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    {
        Box::new(LinuxPlatform::default())
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        if let Some(overridden) = PlatformKind::guest_host_override()
            && overridden != PlatformKind::Headless
        {
            Box::new(HeadlessPlatform::emulating(
                overridden,
                1.0,
                SafeAreaInsets::default(),
            ))
        } else {
            Box::new(HeadlessPlatform::default())
        }
    }
    #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
    {
        Box::new(HeadlessPlatform::default())
    }
}

/// Instantiates a ready-to-use `PlatformBackend` for any explicit `PlatformKind` uniformly across all hosts.
///
/// # Arguments
///
/// - `PlatformKind` - Target execution platform kind.
///
/// # Returns
///
/// - `Box<dyn PlatformBackend>` - Concrete native, adaptive, or emulated platform backend.
#[must_use]
pub(crate) fn create_platform_for_kind(kind: PlatformKind) -> Box<dyn PlatformBackend> {
    match kind {
        PlatformKind::Terminal => Box::new(TerminalPlatform::with_mode(
            TerminalHostMode::InteractiveTui,
        )),
        PlatformKind::TerminalCli => {
            Box::new(TerminalPlatform::with_mode(TerminalHostMode::StaticCli))
        }
        PlatformKind::Wearable => Box::new(WearablePlatform::default()),
        PlatformKind::HarmonyOs => Box::new(HarmonyPlatform::default()),
        PlatformKind::MiniApp => Box::new(MiniAppPlatform::default()),
        PlatformKind::QuickApp => Box::new(QuickAppPlatform::default()),
        PlatformKind::Headless => Box::new(HeadlessPlatform::default()),
        other => {
            if other == GpuFrameSubmission::detect_current_platform() {
                create_native_platform()
            } else {
                Box::new(HeadlessPlatform::emulating(
                    other,
                    1.0,
                    SafeAreaInsets::default(),
                ))
            }
        }
    }
}

/// Installs a thread-local synchronous live-resize trampoline for the lifetime of the returned RAII guard.
///
/// # Arguments
///
/// - `fn(usize, NativeLiveResizeAction)` - Trampoline callback receiving context address and live-resize action.
/// - `usize` - Raw context address owned exclusively for the guard's lexical lifetime.
///
/// # Returns
///
/// - `LiveResizeTrampolineGuard` - Guard restoring any prior trampoline on drop.
#[must_use]
pub(crate) fn install_live_resize_trampoline(
    callback: fn(usize, NativeLiveResizeAction),
    ctx_addr: usize,
) -> LiveResizeTrampolineGuard {
    let previous: Option<LiveResizeTrampolineEntry> =
        LIVE_RESIZE_TRAMPOLINE.with(|slot: &Cell<Option<LiveResizeTrampolineEntry>>| {
            slot.replace(Some((callback, ctx_addr)))
        });
    LiveResizeTrampolineGuard { previous }
}

/// Routes a synchronous native window delegate live-resize notification into the active thread-local trampoline when installed.
///
/// # Arguments
///
/// - `NativeLiveResizeAction` - Live-resize lifecycle or geometry notification from the OS window delegate.
///
/// # Returns
///
/// - `bool` - `true` when an active trampoline handled the notification synchronously; `false` when none is installed.
#[cfg(any(target_os = "macos", target_os = "windows", test))]
pub(crate) fn notify_native_live_resize(action: NativeLiveResizeAction) -> bool {
    let entry: Option<LiveResizeTrampolineEntry> =
        LIVE_RESIZE_TRAMPOLINE.with(|slot: &Cell<Option<LiveResizeTrampolineEntry>>| slot.get());
    let Some((callback, ctx_addr)) = entry else {
        return false;
    };
    let already_active: bool = LIVE_RESIZE_IN_PROGRESS.with(|flag: &Cell<bool>| {
        if flag.get() {
            true
        } else {
            flag.set(true);
            false
        }
    });
    if already_active {
        return true;
    }
    let result: Result<(), String> = run_isolated(|| callback(ctx_addr, action));
    LIVE_RESIZE_IN_PROGRESS.with(|flag: &Cell<bool>| flag.set(false));
    if let Err(err_msg) = result {
        let _: bool = report_active_error_boundary_fault(FaultOrigin::RenderHook, err_msg);
    }
    true
}

/// Dispatches deferred native modal event tokens outside any `&mut PlatformBackend` borrow so OS modal resize loops re-enter `App` safely.
///
/// # Arguments
///
/// - `Vec<NativeModalToken>` - Ordered native modal event tokens previously dequeued by `PlatformBackend::dequeue_native_events`.
pub(crate) fn dispatch_native_modal_tokens(tokens: Vec<NativeModalToken>) {
    if tokens.is_empty() {
        return;
    }
    #[cfg(target_os = "macos")]
    {
        macos_dispatch_retained_modal_events(&tokens);
    }
    #[cfg(target_os = "windows")]
    {
        win32_dispatch_modal_tokens(&tokens);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _: Vec<NativeModalToken> = tokens;
    }
}

/// Packs an RGBA8 framebuffer sub-rectangle `(x0, y0, width, height)` into tightly packed BGRA8 bytes for Linux/Win32 native blits.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `u32` - Inclusive left pixel coordinate.
/// - `u32` - Inclusive top pixel coordinate.
/// - `u32` - Sub-rectangle width in pixels.
/// - `u32` - Sub-rectangle height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Packed BGRA8 sub-rectangle bytes (`width * height * 4`).
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn pack_bgra_subrect(
    framebuffer: &Framebuffer,
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let mut bgra: Vec<u8> = Vec::new();
    pack_rgba_subrect_to_bgra_into(framebuffer, x0, y0, width, height, false, &mut bgra);
    bgra
}

/// Coalesces consecutive high-frequency window events (`PointerMove`, `Scroll`, `Resized`, `RedrawRequested`) in place with zero heap allocations.
///
/// # Arguments
///
/// - `&mut Vec<WindowEvent>` - Pending window event queue to compact in place.
pub(crate) fn coalesce_window_events(events: &mut Vec<WindowEvent>) {
    if events.len() < 2 {
        return;
    }
    let mut write_idx: usize = 0;
    for read_idx in 0..events.len() {
        let mut merged: bool = false;
        if write_idx > 0 {
            let prev_idx: usize = write_idx - 1;
            let (left, right): (&mut [WindowEvent], &mut [WindowEvent]) =
                events.split_at_mut(read_idx);
            match (&mut left[prev_idx], &right[0]) {
                (
                    WindowEvent::PointerMove(w_prev, p_prev),
                    WindowEvent::PointerMove(w_cur, p_cur),
                ) if *w_prev == *w_cur
                    && p_prev.get_pointer_id() == p_cur.get_pointer_id()
                    && p_prev.get_device() == p_cur.get_device()
                    && p_prev.get_button() == p_cur.get_button() =>
                {
                    let combined_raw: Option<Point> =
                        match (p_prev.get_raw_delta(), p_cur.get_raw_delta()) {
                            (Some(a), Some(b)) => {
                                Some(Point::new(a.get_x() + b.get_x(), a.get_y() + b.get_y()))
                            }
                            (Some(a), None) => Some(a),
                            (None, Some(b)) => Some(b),
                            (None, None) => None,
                        };
                    *p_prev = *p_cur;
                    p_prev.set_raw_delta(combined_raw);
                    merged = true;
                }
                (WindowEvent::Scroll(w_prev, d_prev), WindowEvent::Scroll(w_cur, d_cur))
                    if *w_prev == *w_cur =>
                {
                    *d_prev = Point::new(
                        d_prev.get_x() + d_cur.get_x(),
                        d_prev.get_y() + d_cur.get_y(),
                    );
                    merged = true;
                }
                (
                    WindowEvent::Resized(w_prev, pw, ph, ps),
                    WindowEvent::Resized(w_cur, cw, ch, cs),
                ) if *w_prev == *w_cur => {
                    *pw = *cw;
                    *ph = *ch;
                    *ps = *cs;
                    merged = true;
                }
                (WindowEvent::RedrawRequested(w_prev), WindowEvent::RedrawRequested(w_cur))
                    if *w_prev == *w_cur =>
                {
                    merged = true;
                }
                _ => {}
            }
        }
        if !merged {
            if write_idx != read_idx {
                events.swap(write_idx, read_idx);
            }
            write_idx += 1;
        }
    }
    events.truncate(write_idx);
}

/// Coalesces and drains `queue` into a returned `Vec<WindowEvent>` while preserving `queue`'s allocated capacity across idle ticks.
///
/// # Arguments
///
/// - `&mut Vec<WindowEvent>` - Platform-owned pending event queue.
///
/// # Returns
///
/// - `Vec<WindowEvent>` - Coalesced events ready for dispatch (zero allocations when empty).
#[must_use]
pub(crate) fn drain_events_preserving_capacity(queue: &mut Vec<WindowEvent>) -> Vec<WindowEvent> {
    if queue.is_empty() {
        return Vec::new();
    }
    coalesce_window_events(queue);
    let mut out: Vec<WindowEvent> = Vec::with_capacity(queue.len());
    out.append(queue);
    out
}

/// Determines whether a GPU glyph or image atlas requires uploading based on cached revision, dimensions, and dirty rectangles.
///
/// # Arguments
///
/// - `u64` - Previously uploaded atlas revision (`0` before first upload).
/// - `u32` - Previously uploaded atlas width in texels.
/// - `u32` - Previously uploaded atlas height in texels.
/// - `u64` - Incoming atlas revision.
/// - `u32` - Incoming atlas width in texels.
/// - `u32` - Incoming atlas height in texels.
/// - `&[PixelDirtyRect]` - Dirty sub-rectangles pending incremental upload.
///
/// # Returns
///
/// - `bool` - `true` when GPU upload is required; `false` when the resident GPU texture is already up to date.
#[cfg(all(
    any(not(target_os = "android"), test),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
#[must_use]
pub(crate) fn should_upload_atlas(
    cached_rev: u64,
    cached_w: u32,
    cached_h: u32,
    atlas_rev: u64,
    atlas_w: u32,
    atlas_h: u32,
    dirty_rects: &[PixelDirtyRect],
) -> bool {
    if atlas_w == 0 || atlas_h == 0 {
        return false;
    }
    let same_dims: bool = cached_w == atlas_w && cached_h == atlas_h;
    !(same_dims && cached_rev != 0 && cached_rev == atlas_rev && dirty_rects.is_empty())
}

/// Clamps a logical/physical scissor `Rect` into non-empty physical viewport coordinates `(x, y, width, height)`.
///
/// # Arguments
///
/// - `Rect` - Requested clip scissor rectangle.
/// - `u32` - Physical viewport width in pixels.
/// - `u32` - Physical viewport height in pixels.
///
/// # Returns
///
/// - `(u32, u32, u32, u32)` - Clamped scissor `(x, y, width, height)` inside the viewport.
#[must_use]
pub(crate) fn compute_clamped_scissor_rect(
    scissor: Rect,
    viewport_width: u32,
    viewport_height: u32,
) -> (u32, u32, u32, u32) {
    let vw: u32 = viewport_width.max(1);
    let vh: u32 = viewport_height.max(1);
    if scissor.get_width() > 0.0 && scissor.get_height() > 0.0 {
        let sx0: u32 = (scissor.get_x().max(0.0).floor() as u32).min(vw);
        let sy0: u32 = (scissor.get_y().max(0.0).floor() as u32).min(vh);
        let sx1: u32 = (scissor.right().max(0.0).ceil() as u32).min(vw);
        let sy1: u32 = (scissor.bottom().max(0.0).ceil() as u32).min(vh);
        let sx: u32 = sx0.min(vw.saturating_sub(1));
        let sy: u32 = sy0.min(vh.saturating_sub(1));
        let sw: u32 = sx1.saturating_sub(sx).max(1).min(vw.saturating_sub(sx));
        let sh: u32 = sy1.saturating_sub(sy).max(1).min(vh.saturating_sub(sy));
        (sx, sy, sw, sh)
    } else {
        (0, 0, vw, vh)
    }
}

/// Packs a sub-rectangle of an RGBA8 `Framebuffer` into tightly contiguous BGRA8 (or opaque BGRX8) bytes reusing `out`'s buffer capacity.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `u32` - Inclusive left pixel coordinate.
/// - `u32` - Inclusive top pixel coordinate.
/// - `u32` - Sub-rectangle width in pixels.
/// - `u32` - Sub-rectangle height in pixels.
/// - `bool` - When `true`, forces output alpha channel to `0xFF` (`XRGB8888`).
/// - `&mut Vec<u8>` - Reusable destination staging buffer filled in place.
pub(crate) fn pack_rgba_subrect_to_bgra_into(
    framebuffer: &Framebuffer,
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
    opaque_alpha: bool,
    out: &mut Vec<u8>,
) {
    let fb_w: usize = framebuffer.get_width() as usize;
    let src: &[u8] = framebuffer.get_pixels().as_slice();
    let row_bytes: usize = (width as usize).saturating_mul(4);
    let total_bytes: usize = row_bytes.saturating_mul(height as usize);
    out.clear();
    if row_bytes == 0 || total_bytes == 0 {
        return;
    }
    out.resize(total_bytes, 0);
    for row_idx in 0..(height as usize) {
        let src_row_y: usize = (y0 as usize).saturating_add(row_idx);
        let src_start: usize = src_row_y
            .saturating_mul(fb_w)
            .saturating_add(x0 as usize)
            .saturating_mul(4);
        let src_end: usize = src_start.saturating_add(row_bytes);
        let dst_start: usize = row_idx.saturating_mul(row_bytes);
        let dst_end: usize = dst_start.saturating_add(row_bytes);
        if src_end <= src.len() && dst_end <= out.len() {
            let src_slice: &[u8] = &src[src_start..src_end];
            let dst_slice: &mut [u8] = &mut out[dst_start..dst_end];
            if opaque_alpha {
                for (src_px, dst_px) in src_slice
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(dst_slice.as_chunks_mut::<4>().0.iter_mut())
                {
                    dst_px[0] = src_px[2];
                    dst_px[1] = src_px[1];
                    dst_px[2] = src_px[0];
                    dst_px[3] = 0xFF;
                }
            } else {
                for (src_px, dst_px) in src_slice
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(dst_slice.as_chunks_mut::<4>().0.iter_mut())
                {
                    dst_px[0] = src_px[2];
                    dst_px[1] = src_px[1];
                    dst_px[2] = src_px[0];
                    dst_px[3] = src_px[3];
                }
            }
        }
    }
}

/// Normalizes a `DamageRegion` into clamped non-empty physical pixel rectangles `(x, y, width, height)`, reusing `out`'s allocation.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer providing physical bounds.
/// - `DamageRegion` - Frame damage region (empty, partial multi-rect, or full-frame).
/// - `&mut Vec<(u32, u32, u32, u32)>` - Reusable output vector cleared and populated in place.
pub(crate) fn normalize_damage_rects_into(
    framebuffer: &Framebuffer,
    damage: DamageRegion,
    out: &mut Vec<(u32, u32, u32, u32)>,
) {
    out.clear();
    let fb_w: u32 = framebuffer.get_width();
    let fb_h: u32 = framebuffer.get_height();
    if fb_w == 0 || fb_h == 0 {
        return;
    }
    if damage.get_full_damage() {
        out.push((0, 0, fb_w, fb_h));
        return;
    }
    let DamageRegion {
        rects: raw_rects,
        rect_count,
        ..
    } = damage;
    let count: usize = (rect_count as usize).min(raw_rects.len());
    for rect in raw_rects[..count].iter() {
        let x0: u32 = (rect.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (rect.get_y().floor().max(0.0) as u32).min(fb_h);
        let x1: u32 = ((rect.get_x() + rect.get_width()).ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = ((rect.get_y() + rect.get_height()).ceil().max(0.0) as u32).min(fb_h);
        if x1 > x0 && y1 > y0 {
            out.push((x0, y0, x1 - x0, y1 - y0));
        }
    }
    if out.is_empty()
        && let Some(bounds) = damage.bounds_rect()
    {
        let x0: u32 = (bounds.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (bounds.get_y().floor().max(0.0) as u32).min(fb_h);
        let x1: u32 = ((bounds.get_x() + bounds.get_width()).ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = ((bounds.get_y() + bounds.get_height()).ceil().max(0.0) as u32).min(fb_h);
        if x1 > x0 && y1 > y0 {
            out.push((x0, y0, x1 - x0, y1 - y0));
        }
    }
}

/// Packs PBR morph target `[dx, dy, dz, dn]` deltas into a 256-texel-wide `RGBA32F` staging buffer for GLES3/WebGL2 data textures.
///
/// # Arguments
///
/// - `&[[f32; 4]]` - Source morph target vertex deltas.
/// - `&mut Vec<f32>` - Reusable float staging buffer resized to `rows * 256 * 4`.
///
/// # Returns
///
/// - `usize` - Number of 256-texel texture rows populated (`0` when `morph_deltas` is empty).
#[must_use]
pub(crate) fn pack_pbr_morph_deltas_into(morph_deltas: &[[f32; 4]], out: &mut Vec<f32>) -> usize {
    if morph_deltas.is_empty() {
        out.clear();
        return 0;
    }
    let rows: usize = morph_deltas.len().div_ceil(256).max(1);
    let total_floats: usize = rows.saturating_mul(256 * 4);
    out.clear();
    out.resize(total_floats, 0.0);
    for (idx, delta) in morph_deltas.iter().enumerate() {
        let dst: usize = idx.saturating_mul(4);
        out[dst..dst + 4].copy_from_slice(delta);
    }
    rows
}

/// Packs PBR skeletal skinning `4x4` bone matrices into a 256-texel-wide `RGBA32F` staging buffer (`64` bones/row) for GLES3/WebGL2 data textures.
///
/// # Arguments
///
/// - `&[[f32; 16]]` - Source column-major bone matrices.
/// - `&mut Vec<f32>` - Reusable float staging buffer resized to `rows * 256 * 4`.
///
/// # Returns
///
/// - `usize` - Number of 256-texel texture rows populated (`0` when `bones` is empty).
#[must_use]
pub(crate) fn pack_pbr_bone_matrices_into(bones: &[[f32; 16]], out: &mut Vec<f32>) -> usize {
    if bones.is_empty() {
        out.clear();
        return 0;
    }
    let rows: usize = bones.len().div_ceil(64).max(1);
    let total_floats: usize = rows.saturating_mul(256 * 4);
    out.clear();
    out.resize(total_floats, 0.0);
    for (idx, bone) in bones.iter().enumerate() {
        let dst: usize = idx.saturating_mul(16);
        out[dst..dst + 16].copy_from_slice(bone);
    }
    rows
}

/// Flattens `GpuBatch` primitive instances and per-batch scissor/scroll/blur metadata into reusable scratch vectors with zero steady-state allocations.
///
/// # Arguments
///
/// - `&[GpuBatch]` - Ordered direct-GPU draw batches.
/// - `&mut Vec<GpuPrimitiveInstance>` - Reusable flattened primitive instance buffer.
/// - `&mut Vec<(u32, u32, Rect, [f32; 2], bool)>` - Reusable `(base_instance, count, scissor, scroll_offset, has_blur)` draw-range buffer.
///
/// # Returns
///
/// - `bool` - `true` when any batch contains a `PrimKind::BackdropBlur` primitive.
#[must_use]
pub(crate) fn flatten_gpu_batches_into(
    batches: &[GpuBatch],
    out_prims: &mut Vec<GpuPrimitiveInstance>,
    out_ranges: &mut Vec<(u32, u32, Rect, [f32; 2], bool)>,
) -> bool {
    out_prims.clear();
    out_ranges.clear();
    let mut frame_has_blur: bool = false;
    for batch in batches.iter() {
        let prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
        if prims.is_empty() {
            continue;
        }
        let has_blur: bool = prims.iter().any(|prim_item: &GpuPrimitiveInstance| {
            prim_item.prim_kind() == PrimKind::BackdropBlur
        });
        frame_has_blur |= has_blur;
        let base_inst: u32 = out_prims.len() as u32;
        out_prims.extend_from_slice(prims);
        out_ranges.push((
            base_inst,
            prims.len() as u32,
            batch.get_scissor(),
            batch.get_scroll_offset(),
            has_blur,
        ));
    }
    frame_has_blur
}

/// Uploads incremental R8 glyph and RGBA8 image atlas dirty rectangles to a Metal `NativeGpuDriver`, skipping unchanged revisions for zero redundant GPU transfers.
///
/// # Arguments
///
/// - `&mut NativeGpuDriver` - Active Metal GPU driver.
/// - `&GpuFrameSubmission` - Direct-GPU frame submission carrying optional atlas payloads and dirty rectangles.
/// - `&mut (u64, u32, u32)` - Cached `(revision, width, height)` for the resident R8 glyph atlas texture.
/// - `&mut (u64, u32, u32)` - Cached `(revision, width, height)` for the resident RGBA8 image atlas texture.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn upload_metal_submission_atlases(
    drv: &mut NativeGpuDriver,
    submission: &GpuFrameSubmission,
    cached_glyph: &mut (u64, u32, u32),
    cached_image: &mut (u64, u32, u32),
) {
    if let Some(atlas) = submission.glyph_atlas_r8_ref() {
        let atlas_w: u32 = atlas.get_width();
        let atlas_h: u32 = atlas.get_height();
        let atlas_rev: u64 = atlas.get_revision();
        let dirty_rects: &[PixelDirtyRect] = submission.get_glyph_dirty_rects().as_slice();
        if should_upload_atlas(
            cached_glyph.0,
            cached_glyph.1,
            cached_glyph.2,
            atlas_rev,
            atlas_w,
            atlas_h,
            dirty_rects,
        ) {
            let stride: usize = atlas_w as usize;
            let pixels: &[u8] = atlas.get_pixels().as_slice();
            let dims_changed: bool = cached_glyph.1 != atlas_w || cached_glyph.2 != atlas_h;
            let mut upload_ok: bool = true;
            if dirty_rects.is_empty() || dims_changed {
                upload_ok = drv.upload_texture_dirty_rect(
                    GpuAtlasPixelFormat::R8Unorm,
                    0,
                    (atlas_w, atlas_h),
                    (0, 0, atlas_w, atlas_h),
                    pixels,
                    stride,
                );
            } else {
                for rect in dirty_rects.iter() {
                    if let Some(clamped) = rect.clamp_to(atlas_w, atlas_h) {
                        let off: usize = (clamped.get_y() as usize)
                            .saturating_mul(stride)
                            .saturating_add(clamped.get_x() as usize);
                        if off < pixels.len() {
                            upload_ok &= drv.upload_texture_dirty_rect(
                                GpuAtlasPixelFormat::R8Unorm,
                                0,
                                (atlas_w, atlas_h),
                                (
                                    clamped.get_x(),
                                    clamped.get_y(),
                                    clamped.get_width(),
                                    clamped.get_height(),
                                ),
                                &pixels[off..],
                                stride,
                            );
                        }
                    }
                }
            }
            if upload_ok {
                *cached_glyph = (atlas_rev, atlas_w, atlas_h);
            }
        }
    }
    if let Some(atlas) = submission.image_atlas_rgba8_ref() {
        let atlas_w: u32 = atlas.get_width();
        let atlas_h: u32 = atlas.get_height();
        let atlas_rev: u64 = atlas.get_revision();
        let dirty_rects: &[PixelDirtyRect] = submission.get_image_dirty_rects().as_slice();
        if should_upload_atlas(
            cached_image.0,
            cached_image.1,
            cached_image.2,
            atlas_rev,
            atlas_w,
            atlas_h,
            dirty_rects,
        ) {
            let stride: usize = (atlas_w as usize).saturating_mul(4);
            let pixels: &[u8] = atlas.get_pixels().as_slice();
            let dims_changed: bool = cached_image.1 != atlas_w || cached_image.2 != atlas_h;
            let mut upload_ok: bool = true;
            if dirty_rects.is_empty() || dims_changed {
                upload_ok = drv.upload_texture_dirty_rect(
                    GpuAtlasPixelFormat::Rgba8Unorm,
                    2,
                    (atlas_w, atlas_h),
                    (0, 0, atlas_w, atlas_h),
                    pixels,
                    stride,
                );
            } else {
                for rect in dirty_rects.iter() {
                    if let Some(clamped) = rect.clamp_to(atlas_w, atlas_h) {
                        let off: usize = (clamped.get_y() as usize)
                            .saturating_mul(stride)
                            .saturating_add((clamped.get_x() as usize).saturating_mul(4));
                        if off < pixels.len() {
                            upload_ok &= drv.upload_texture_dirty_rect(
                                GpuAtlasPixelFormat::Rgba8Unorm,
                                2,
                                (atlas_w, atlas_h),
                                (
                                    clamped.get_x(),
                                    clamped.get_y(),
                                    clamped.get_width(),
                                    clamped.get_height(),
                                ),
                                &pixels[off..],
                                stride,
                            );
                        }
                    }
                }
            }
            if upload_ok {
                *cached_image = (atlas_rev, atlas_w, atlas_h);
            }
        }
    }
}

/// Pushes `route` onto a host adapter navigation stack when non-empty.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Active host navigation route stack.
/// - `&str` - Target logical route path.
///
/// # Returns
///
/// - `bool` - `true` when `route` was pushed.
pub(crate) fn host_navigate_to(route_stack: &mut Vec<String>, route: &str) -> bool {
    if route.is_empty() {
        return false;
    }
    route_stack.push(route.to_string());
    true
}

/// Pops up to `delta.max(1)` entries from a host adapter navigation stack while retaining the root entry.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Active host navigation route stack.
/// - `u32` - Requested number of pages to pop.
///
/// # Returns
///
/// - `u32` - Normalized step count (`delta.max(1)`).
pub(crate) fn host_navigate_back(route_stack: &mut Vec<String>, delta: u32) -> u32 {
    let steps: u32 = delta.max(1);
    for _ in 0..steps {
        if route_stack.len() > 1 {
            let _: Option<String> = route_stack.pop();
        }
    }
    steps
}

/// Returns the active top route path from `route_stack`, falling back to `default_route` when empty.
///
/// # Arguments
///
/// - `&'a [String]` - Host navigation route stack.
/// - `&'a str` - Fallback root route string.
///
/// # Returns
///
/// - `&'a str` - Active logical route path.
#[must_use]
pub(crate) fn host_current_route<'a>(route_stack: &'a [String], default_route: &'a str) -> &'a str {
    route_stack
        .last()
        .map(String::as_str)
        .unwrap_or(default_route)
}

/// Applies common declarative `WindowCommand` state mutations (`SetTitle`, `SetSize`, `SetPosition`, `SetVisible`, `SetResizable`, `SetDecorations`, `SetAlwaysOnTop`, `SetFullscreen`, `SetRenderMode`) to a window's `(WindowConfig, WindowState)`.
///
/// # Arguments
///
/// - `&mut WindowConfig` - Window configuration record to update.
/// - `&mut WindowState` - Live window state record to update.
/// - `&WindowCommand` - Command to apply.
///
/// # Returns
///
/// - `bool` - `true` when the command was handled by this shared helper.
pub(crate) fn host_apply_common_window_state(
    config: &mut WindowConfig,
    state: &mut WindowState,
    command: &WindowCommand,
) -> bool {
    match command {
        WindowCommand::SetTitle(_, title) => {
            config.set_title(title.clone());
            true
        }
        WindowCommand::SetSize(_, width, height) => {
            let width_val: u32 = (*width).max(1);
            let height_val: u32 = (*height).max(1);
            let scale: f32 = clamp_viewport_scale(state.get_scale_factor());
            config.set_width(width_val);
            config.set_height(height_val);
            state.set_logical_width(width_val as f32);
            state.set_logical_height(height_val as f32);
            state.set_physical_width(compute_lossless_physical_dim(f64::from(width_val), scale));
            state.set_physical_height(compute_lossless_physical_dim(f64::from(height_val), scale));
            true
        }
        WindowCommand::SetPosition(_, pos_x, pos_y) => {
            config.set_position(Some((*pos_x, *pos_y)));
            true
        }
        WindowCommand::SetVisible(_, visible) => {
            config.set_visible(*visible);
            true
        }
        WindowCommand::SetResizable(_, resizable) => {
            config.set_resizable(*resizable);
            true
        }
        WindowCommand::SetDecorations(_, decorations) => {
            config.set_decorations(*decorations);
            true
        }
        WindowCommand::SetAlwaysOnTop(_, on_top) => {
            config.set_always_on_top(*on_top);
            true
        }
        WindowCommand::SetFullscreen(_, mode) => {
            config.set_fullscreen(*mode);
            state.set_fullscreen(*mode);
            true
        }
        WindowCommand::SetRenderMode(_, mode) => {
            config.get_mut_render().set_mode(*mode);
            true
        }
        WindowCommand::Close(_)
        | WindowCommand::RequestRedraw(_)
        | WindowCommand::ToggleMaximize(_)
        | WindowCommand::SetCursor(_, _)
        | WindowCommand::SetPointerLock(_, _)
        | WindowCommand::SetIme(_, _, _)
        | WindowCommand::SetStatusBarStyle(_, _) => false,
    }
}

/// Resolves the canonical OS-standard JSON preferences file path from explicit environment inputs for deterministic cross-platform testing.
///
/// # Arguments
///
/// - `Option<&str>` - Explicit `EUV_PREFS_PATH` override when set.
/// - `Option<&str>` - User home directory (`HOME` / `USERPROFILE`).
/// - `Option<&str>` - Optional `XDG_CONFIG_HOME` directory on Unix/Linux.
/// - `Option<&str>` - Optional `APPDATA` roaming directory on Windows.
/// - `bool` - `true` when targeting macOS (`~/Library/Application Support/euv/prefs.json`).
/// - `bool` - `true` when targeting Windows (`%APPDATA%\euv\prefs.json`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved preferences JSON path when a root directory is available.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_default_prefs_path_for(
    env_override: Option<&str>,
    home: Option<&str>,
    xdg_config: Option<&str>,
    appdata: Option<&str>,
    is_macos: bool,
    is_windows: bool,
) -> Option<PathBuf> {
    if let Some(raw_override) = env_override {
        let trimmed: &str = raw_override.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    if is_macos {
        let home_dir: &str = home.map(str::trim).filter(|val: &&str| !val.is_empty())?;
        return Some(
            PathBuf::from(home_dir)
                .join(PREFS_MACOS_LIBRARY_DIR)
                .join(PREFS_MACOS_APP_SUPPORT_DIR)
                .join(PREFS_APP_DIR_NAME)
                .join(PREFS_FILE_NAME),
        );
    }
    if is_windows {
        let base_dir: &str = appdata
            .map(str::trim)
            .filter(|val: &&str| !val.is_empty())
            .or_else(|| home.map(str::trim).filter(|val: &&str| !val.is_empty()))?;
        return Some(
            PathBuf::from(base_dir)
                .join(PREFS_APP_DIR_NAME)
                .join(PREFS_FILE_NAME),
        );
    }
    if let Some(xdg_dir) = xdg_config
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        return Some(
            PathBuf::from(xdg_dir)
                .join(PREFS_APP_DIR_NAME)
                .join(PREFS_FILE_NAME),
        );
    }
    let home_dir: &str = home.map(str::trim).filter(|val: &&str| !val.is_empty())?;
    Some(
        PathBuf::from(home_dir)
            .join(PREFS_UNIX_CONFIG_DIR)
            .join(PREFS_APP_DIR_NAME)
            .join(PREFS_FILE_NAME),
    )
}

/// Resolves the active process's persistent JSON preferences path, honoring `EUV_PREFS_PATH` when set.
///
/// # Returns
///
/// - `Option<PathBuf>` - Target preferences JSON file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_default_prefs_path() -> Option<PathBuf> {
    let env_override: Option<String> = env::var(ENV_EUV_PREFS_PATH).ok();
    let home: Option<String> = env::var(PREFS_ENV_HOME)
        .ok()
        .or_else(|| env::var(PREFS_ENV_USERPROFILE).ok());
    let xdg_config: Option<String> = env::var(PREFS_ENV_XDG_CONFIG_HOME).ok();
    let appdata: Option<String> = env::var(PREFS_ENV_APPDATA).ok();
    resolve_default_prefs_path_for(
        env_override.as_deref(),
        home.as_deref(),
        xdg_config.as_deref(),
        appdata.as_deref(),
        cfg!(target_os = "macos"),
        cfg!(target_os = "windows"),
    )
}

/// Loads all UTF-8 string entries from a JSON preferences file, returning an empty map cleanly when missing or corrupted.
///
/// # Arguments
///
/// - `&Path` - Source JSON preferences file path.
///
/// # Returns
///
/// - `BTreeMap<String, String>` - Loaded key-value entries.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_prefs_json_map(path: &Path) -> BTreeMap<String, String> {
    let Ok(raw_text) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let Ok(Value::Object(obj)) = from_str::<Value>(raw_text.as_str()) else {
        return BTreeMap::new();
    };
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in obj {
        if let Value::String(text) = value {
            let _: Option<String> = map.insert(key, text);
        }
    }
    map
}

/// Atomically persists `entries` as deterministic JSON to `path` via sibling temporary file creation and rename.
///
/// # Arguments
///
/// - `&Path` - Destination JSON preferences file path.
/// - `&BTreeMap<String, String>` - Sorted key-value preference map to persist.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Atomic write status.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_prefs_json_map_atomic(
    path: &Path,
    entries: &BTreeMap<String, String>,
) -> Result<(), PlatformError> {
    if let Some(parent_dir) = path.parent()
        && !parent_dir.as_os_str().is_empty()
    {
        fs::create_dir_all(parent_dir)
            .map_err(|err: io::Error| PlatformError::SurfaceError(err.to_string()))?;
    }
    let payload: String = to_string_pretty(entries)
        .map_err(|err: serde_json::Error| PlatformError::SurfaceError(err.to_string()))?;
    let seq: u64 = PREFS_TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |dur: Duration| dur.as_nanos());
    let tmp_name: String = format!(".{PREFS_FILE_NAME}.{stamp}.{seq}.tmp");
    let tmp_path: PathBuf = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(tmp_name),
        _ => PathBuf::from(tmp_name),
    };
    let write_res: Result<(), io::Error> = (|| -> Result<(), io::Error> {
        let mut file: File = File::create(&tmp_path)?;
        file.write_all(payload.as_bytes())?;
        let _: Result<(), io::Error> = file.sync_all();
        Ok(())
    })();
    if let Err(err) = write_res {
        let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
        return Err(PlatformError::SurfaceError(err.to_string()));
    }
    if let Err(first_err) = fs::rename(&tmp_path, path) {
        let _: Result<(), io::Error> = fs::remove_file(path);
        if let Err(second_err) = fs::rename(&tmp_path, path) {
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(PlatformError::SurfaceError(format!(
                "{first_err}; {second_err}"
            )));
        }
    }
    Ok(())
}

/// Reads a single key from the atomic JSON preferences store under the process-wide file lock.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit file path overriding OS default resolution.
/// - `&str` - Preference key.
///
/// # Returns
///
/// - `Option<String>` - Stored value when present.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn disk_prefs_get(custom_path: Option<&Path>, key: &str) -> Option<String> {
    let resolved: PathBuf = match custom_path {
        Some(path) => path.to_path_buf(),
        None => resolve_default_prefs_path()?,
    };
    let _guard: RwLockWriteGuard<'_, ()> = safe_rwlock_write(&PREFS_FILE_LOCK)?;
    load_prefs_json_map(&resolved).remove(key)
}

/// Inserts or updates a single key in the atomic JSON preferences store under the process-wide file lock.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit file path overriding OS default resolution.
/// - `&str` - Preference key.
/// - `&str` - Preference value.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Persistence status.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn disk_prefs_set(
    custom_path: Option<&Path>,
    key: &str,
    value: &str,
) -> Result<(), PlatformError> {
    let resolved: PathBuf = match custom_path {
        Some(path) => path.to_path_buf(),
        None => resolve_default_prefs_path()
            .ok_or_else(|| PlatformError::SurfaceError(ERR_PREFS_PATH_UNAVAILABLE.to_string()))?,
    };
    let Some(_guard): Option<RwLockWriteGuard<'_, ()>> = safe_rwlock_write(&PREFS_FILE_LOCK) else {
        return Err(PlatformError::SurfaceError(
            ERR_PREFS_LOCK_CONTENDED.to_string(),
        ));
    };
    let mut map: BTreeMap<String, String> = load_prefs_json_map(&resolved);
    let _: Option<String> = map.insert(key.to_string(), value.to_string());
    save_prefs_json_map_atomic(&resolved, &map)
}

/// Removes a single key from the atomic JSON preferences store under the process-wide file lock.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit file path overriding OS default resolution.
/// - `&str` - Preference key to remove.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Removal status.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn disk_prefs_remove(
    custom_path: Option<&Path>,
    key: &str,
) -> Result<(), PlatformError> {
    let resolved: PathBuf = match custom_path {
        Some(path) => path.to_path_buf(),
        None => resolve_default_prefs_path()
            .ok_or_else(|| PlatformError::SurfaceError(ERR_PREFS_PATH_UNAVAILABLE.to_string()))?,
    };
    let Some(_guard): Option<RwLockWriteGuard<'_, ()>> = safe_rwlock_write(&PREFS_FILE_LOCK) else {
        return Err(PlatformError::SurfaceError(
            ERR_PREFS_LOCK_CONTENDED.to_string(),
        ));
    };
    let mut map: BTreeMap<String, String> = load_prefs_json_map(&resolved);
    if map.remove(key).is_some() {
        save_prefs_json_map_atomic(&resolved, &map)?;
    }
    Ok(())
}

/// Clears all keys from the atomic JSON preferences store under the process-wide file lock.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit file path overriding OS default resolution.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Clear status.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn disk_prefs_clear(custom_path: Option<&Path>) -> Result<(), PlatformError> {
    let resolved: PathBuf = match custom_path {
        Some(path) => path.to_path_buf(),
        None => resolve_default_prefs_path()
            .ok_or_else(|| PlatformError::SurfaceError(ERR_PREFS_PATH_UNAVAILABLE.to_string()))?,
    };
    let Some(_guard): Option<RwLockWriteGuard<'_, ()>> = safe_rwlock_write(&PREFS_FILE_LOCK) else {
        return Err(PlatformError::SurfaceError(
            ERR_PREFS_LOCK_CONTENDED.to_string(),
        ));
    };
    save_prefs_json_map_atomic(&resolved, &BTreeMap::new())
}

/// Parses a normalized theme token (`dark`/`light`/`prefer-dark`/`prefer-light`/`1`/`0`) into `ThemeMode`.
///
/// # Arguments
///
/// - `&str` - Raw token text.
///
/// # Returns
///
/// - `Option<ThemeMode>` - Parsed theme mode when recognized.
#[must_use]
pub(crate) fn parse_theme_mode_token(raw: &str) -> Option<ThemeMode> {
    let lower: String = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        THEME_TOKEN_DARK | "prefer-dark" | "night" | "darkaqua" | "1" | THEME_TOKEN_TRUE => {
            Some(ThemeMode::Dark)
        }
        THEME_TOKEN_LIGHT | "prefer-light" | "day" | "aqua" | "0" | THEME_TOKEN_FALSE => {
            Some(ThemeMode::Light)
        }
        _ => None,
    }
}

/// Parses standard terminal `COLORFGBG` (`fg;bg` or `fg;extra;bg`) into `ThemeMode`.
///
/// # Arguments
///
/// - `&str` - `COLORFGBG` environment variable string.
///
/// # Returns
///
/// - `Option<ThemeMode>` - Detected dark or light background theme when parseable.
#[must_use]
pub(crate) fn parse_colorfgbg_theme(raw: &str) -> Option<ThemeMode> {
    let bg_str: &str = raw
        .split(';')
        .map(str::trim)
        .rfind(|part: &&str| !part.is_empty())?;
    let bg: u16 = bg_str.parse::<u16>().ok()?;
    if bg < 7 || bg == 8 {
        return Some(ThemeMode::Dark);
    }
    if bg <= 15 {
        return Some(ThemeMode::Light);
    }
    if (232..=243).contains(&bg) {
        return Some(ThemeMode::Dark);
    }
    if (244..=255).contains(&bg) {
        return Some(ThemeMode::Light);
    }
    if (16..=231).contains(&bg) {
        let idx: u16 = bg - 16;
        let r_level: u16 = idx / 36;
        let g_level: u16 = (idx % 36) / 6;
        let b_level: u16 = idx % 6;
        let luma_weighted: u16 = r_level * 21 + g_level * 72 + b_level * 7;
        return Some(if luma_weighted < 250 {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        });
    }
    None
}

/// Parses GTK `settings.ini` contents for `gtk-application-prefer-dark-theme`.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 contents of `settings.ini`.
///
/// # Returns
///
/// - `Option<ThemeMode>` - Parsed dark or light preference when declared.
#[must_use]
pub(crate) fn parse_gtk_settings_ini_theme(contents: &str) -> Option<ThemeMode> {
    for raw_line in contents.lines() {
        let trimmed: &str = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let Some((key, val)) = trimmed.split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case(GTK_PREFER_DARK_KEY) {
            let lower_val: String = val.trim().to_ascii_lowercase();
            let raw: &str = lower_val.as_str();
            if raw == "1" || raw == THEME_TOKEN_TRUE || raw == "yes" {
                return Some(ThemeMode::Dark);
            }
            if raw == "0" || raw == THEME_TOKEN_FALSE || raw == "no" {
                return Some(ThemeMode::Light);
            }
            return None;
        }
    }
    None
}

/// Resolves Linux desktop appearance from fast non-blocking environment and GTK config hints.
///
/// # Arguments
///
/// - `Option<&str>` - `EUV_SYSTEM_THEME` override value.
/// - `Option<&str>` - `GTK_THEME` environment value.
/// - `Option<&str>` - Secondary desktop hint (`ADW_DEBUG_COLOR_SCHEME` / `QT_STYLE_OVERRIDE` / `KDE_COLOR_SCHEME`).
/// - `Option<&str>` - Optional contents of `gtk-3.0/settings.ini` or `gtk-4.0/settings.ini`.
/// - `Option<&str>` - Optional `COLORFGBG` environment value.
///
/// # Returns
///
/// - `ThemeMode` - Resolved Linux appearance mode (`ThemeMode::Light` fallback).
#[must_use]
pub(crate) fn parse_linux_theme_hints(
    euv_theme: Option<&str>,
    gtk_theme: Option<&str>,
    desktop_hint: Option<&str>,
    gtk_ini: Option<&str>,
    colorfgbg: Option<&str>,
) -> ThemeMode {
    if let Some(mode) = euv_theme.and_then(parse_theme_mode_token) {
        return mode;
    }
    if let Some(raw_gtk) = gtk_theme {
        let lower: String = raw_gtk.trim().to_ascii_lowercase();
        if lower == THEME_TOKEN_DARK
            || lower.contains(GTK_THEME_COLON_DARK)
            || lower.ends_with(GTK_THEME_DASH_DARK)
        {
            return ThemeMode::Dark;
        }
        if lower == THEME_TOKEN_LIGHT
            || lower.contains(GTK_THEME_COLON_LIGHT)
            || lower.ends_with(GTK_THEME_DASH_LIGHT)
        {
            return ThemeMode::Light;
        }
    }
    if let Some(raw_hint) = desktop_hint {
        let lower: String = raw_hint.trim().to_ascii_lowercase();
        if lower.contains(THEME_TOKEN_DARK) {
            return ThemeMode::Dark;
        }
        if lower.contains(THEME_TOKEN_LIGHT) {
            return ThemeMode::Light;
        }
    }
    if let Some(mode) = gtk_ini.and_then(parse_gtk_settings_ini_theme) {
        return mode;
    }
    if let Some(mode) = colorfgbg.and_then(parse_colorfgbg_theme) {
        return mode;
    }
    ThemeMode::Light
}

/// Converts an optional Windows `AppsUseLightTheme` `REG_DWORD` registry value into `ThemeMode` (`Some(0) => Dark`, otherwise `=> Light`).
///
/// # Arguments
///
/// - `Option<u32>` - Registry value read from `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`.
///
/// # Returns
///
/// - `ThemeMode` - Resolved Windows appearance mode.
#[must_use]
pub(crate) fn parse_windows_light_theme_registry(reg_value: Option<u32>) -> ThemeMode {
    match reg_value {
        Some(dword) => parse_windows_apps_use_light_theme(dword),
        None => ThemeMode::Light,
    }
}

/// Resolves macOS appearance from `NSAppearance.name` with `NSUserDefaults AppleInterfaceStyle` fallback.
///
/// # Arguments
///
/// - `Option<&str>` - `NSApp.effectiveAppearance.name` UTF-8 string when available.
/// - `Option<&str>` - `NSUserDefaults.standardUserDefaults.stringForKey:@"AppleInterfaceStyle"` fallback value.
///
/// # Returns
///
/// - `ThemeMode` - Resolved macOS appearance mode.
#[cfg(any(target_os = "macos", test))]
#[must_use]
pub(crate) fn parse_macos_appearance_name(
    appearance_name: Option<&str>,
    apple_interface_style: Option<&str>,
) -> ThemeMode {
    if let Some(name) = appearance_name
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        return if name.to_ascii_lowercase().contains(THEME_TOKEN_DARK) {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
    }
    if let Some(style) = apple_interface_style
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
        && style.to_ascii_lowercase().contains(THEME_TOKEN_DARK)
    {
        return ThemeMode::Dark;
    }
    ThemeMode::Light
}

/// Detects active Linux desktop light/dark appearance via fast non-blocking environment and GTK config inspection.
///
/// # Returns
///
/// - `ThemeMode` - Detected Linux appearance mode.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn detect_linux_system_theme() -> ThemeMode {
    let euv_theme: Option<String> = env::var(ENV_EUV_SYSTEM_THEME).ok();
    let gtk_theme: Option<String> = env::var(PREFS_ENV_GTK_THEME).ok();
    let desktop_hint: Option<String> = env::var(PREFS_ENV_ADW_DEBUG_COLOR_SCHEME)
        .ok()
        .or_else(|| env::var(PREFS_ENV_QT_STYLE_OVERRIDE).ok())
        .or_else(|| env::var(PREFS_ENV_KDE_COLOR_SCHEME).ok());
    let config_root: Option<PathBuf> = env::var(PREFS_ENV_XDG_CONFIG_HOME)
        .ok()
        .filter(|val: &String| !val.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var(PREFS_ENV_HOME)
                .ok()
                .filter(|val: &String| !val.trim().is_empty())
                .map(|home: String| PathBuf::from(home).join(PREFS_UNIX_CONFIG_DIR))
        });
    let gtk_ini: Option<String> = config_root.and_then(|root: PathBuf| {
        fs::read_to_string(root.join(GTK4_CONFIG_DIR).join(GTK_SETTINGS_INI_FILE))
            .ok()
            .or_else(|| {
                fs::read_to_string(root.join(GTK3_CONFIG_DIR).join(GTK_SETTINGS_INI_FILE)).ok()
            })
    });
    let colorfgbg: Option<String> = env::var(PREFS_ENV_COLORFGBG).ok();
    parse_linux_theme_hints(
        euv_theme.as_deref(),
        gtk_theme.as_deref(),
        desktop_hint.as_deref(),
        gtk_ini.as_deref(),
        colorfgbg.as_deref(),
    )
}

/// Detects active terminal light/dark appearance via `EUV_SYSTEM_THEME` and `COLORFGBG`, falling back to `default_mode`.
///
/// # Arguments
///
/// - `ThemeMode` - Fallback theme mode when neither environment variable is set.
///
/// # Returns
///
/// - `ThemeMode` - Resolved terminal appearance mode.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn detect_terminal_system_theme(default_mode: ThemeMode) -> ThemeMode {
    if let Ok(raw_override) = env::var(ENV_EUV_SYSTEM_THEME)
        && let Some(mode) = parse_theme_mode_token(raw_override.as_str())
    {
        return mode;
    }
    if let Ok(raw_cfgbg) = env::var(PREFS_ENV_COLORFGBG)
        && let Some(mode) = parse_colorfgbg_theme(raw_cfgbg.as_str())
    {
        return mode;
    }
    default_mode
}

/// Decodes one Win32 `WM_CHAR` UTF-16 code unit into a Unicode scalar, buffering high surrogates (`0xD800..=0xDBFF`) until the matching low surrogate (`0xDC00..=0xDFFF`) arrives.
///
/// # Arguments
///
/// - `&mut Option<u16>` - Pending high surrogate slot carried across consecutive `WM_CHAR` messages.
/// - `u16` - Incoming UTF-16 code unit from Win32 `WM_CHAR` `wParam`.
///
/// # Returns
///
/// - `Option<char>` - Decoded non-control Unicode scalar (including supplementary-plane emoji), or `None` when awaiting a trailing surrogate or filtering control codes.
#[must_use]
pub(crate) fn decode_utf16_wm_char(pending_high: &mut Option<u16>, code_unit: u16) -> Option<char> {
    if (0xD800..=0xDBFF).contains(&code_unit) {
        *pending_high = Some(code_unit);
        return None;
    }
    if (0xDC00..=0xDFFF).contains(&code_unit) {
        let high: u16 = pending_high.take()?;
        let combined: u32 =
            0x10000 + (((u32::from(high) - 0xD800) << 10) | (u32::from(code_unit) - 0xDC00));
        return char::from_u32(combined).filter(|ch: &char| !ch.is_control());
    }
    *pending_high = None;
    char::from_u32(u32::from(code_unit)).filter(|ch: &char| !ch.is_control())
}
