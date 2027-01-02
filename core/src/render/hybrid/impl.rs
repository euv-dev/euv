use super::*;

/// Sparse-effect hybrid partitioning, tight-tile CPU rasterization, and GPU batch compositing for `HybridRenderer`.
impl HybridRenderer {
    /// Creates a sparse-effect hybrid renderer targeting `gpu_backend` for direct GPU primitives and tight-tile compositing.
    ///
    /// # Arguments
    ///
    /// - `GraphicsBackend` - GPU backend used for direct primitive batches and sparse-tile compositing.
    /// - `u32` - Initial physical width.
    /// - `u32` - Initial physical height.
    /// - `RenderConfig` - Rendering configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sparse-effect hybrid renderer.
    #[must_use]
    pub fn with_backend(
        gpu_backend: GraphicsBackend,
        width: u32,
        height: u32,
        config: RenderConfig,
    ) -> Self {
        Self::with_backend_and_font(
            gpu_backend,
            width,
            height,
            config,
            NativeSystemFont::deterministic(),
        )
    }

    /// Creates a sparse-effect hybrid renderer targeting `gpu_backend` with an explicit font provider.
    ///
    /// # Arguments
    ///
    /// - `GraphicsBackend` - GPU backend used for direct primitive batches and sparse-tile compositing.
    /// - `u32` - Initial physical width.
    /// - `u32` - Initial physical height.
    /// - `RenderConfig` - Rendering configuration.
    /// - `NativeSystemFont` - Font provider used only when sparse CPU effect regions require rasterization.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sparse-effect hybrid renderer.
    #[must_use]
    pub fn with_backend_and_font(
        gpu_backend: GraphicsBackend,
        width: u32,
        height: u32,
        config: RenderConfig,
        font_provider: NativeSystemFont,
    ) -> Self {
        let driver: NativeGpuDriver = NativeGpuDriver::probe(gpu_backend);
        Self {
            software: SoftwareRenderer::with_font_provider(width, height, config, font_provider),
            driver,
            gpu_glyph_atlas: IncrementalGpuGlyphAtlas::default(),
            gpu_image_atlas: IncrementalGpuImageAtlas::default(),
            rgba_scratch: Vec::new(),
            clip_stack_scratch: Vec::with_capacity(16),
            partition_clip_scratch: Vec::with_capacity(16),
            blur_jobs_scratch: Vec::new(),
            line_glyphs_scratch: Vec::with_capacity(32),
            visual_clusters_scratch: Vec::new(),
            batch_pool_scratch: Vec::with_capacity(8),
            last_cpu_effect_regions: Vec::new(),
            last_gpu_native_commands: 0,
            last_cpu_tile_count: 0,
            last_cpu_upload_bytes: 0,
            last_cpu_rasterized_pixels: 0,
            last_batches: Vec::new(),
        }
    }

    /// Marks the persistent GPU glyph atlas for full re-upload on the next frame after surface or context recreation.
    pub fn invalidate_gpu_surface_resources(&mut self) {
        self.get_mut_gpu_glyph_atlas().mark_full_upload();
        self.get_mut_gpu_image_atlas().mark_full_upload();
    }

    /// Partitions `display_list` into GPU-native primitives versus sparse CPU-only effect regions reusing caller-owned scratch vectors.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Frame display list to inspect.
    /// - `&mut Vec<Rect>` - Reusable physical clip stack scratch buffer.
    /// - `&mut Vec<Rect>` - Destination vector populated with sparse CPU-only effect bounds.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Tuple `(gpu_native_count, gpu_covered_pixels)`.
    fn partition_commands_into(
        display_list: &DisplayList,
        clip_stack: &mut Vec<Rect>,
        cpu_effect_regions: &mut Vec<Rect>,
    ) -> (usize, usize) {
        let scale: f32 = display_list.get_scale_factor().max(0.5);
        let vp: Size = display_list.get_viewport();
        let full_clip: Rect = Rect::new(
            0.0,
            0.0,
            (vp.get_width() * scale).round().max(1.0),
            (vp.get_height() * scale).round().max(1.0),
        );
        clip_stack.clear();
        clip_stack.push(full_clip);
        cpu_effect_regions.clear();
        let mut gpu_native_count: usize = 0;
        let mut gpu_covered_pixels: usize = 0;
        for cmd in display_list.get_commands().iter() {
            let active_clip: Rect = clip_stack.last().copied().unwrap_or(full_clip);
            match cmd {
                DrawCommand::PushClip(rect) | DrawCommand::PushRoundedClip { rect, .. } => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                    let phys: Rect = Rect::new(
                        (rect.get_x() * scale).round(),
                        (rect.get_y() * scale).round(),
                        (rect.get_width() * scale).round().max(0.0),
                        (rect.get_height() * scale).round().max(0.0),
                    );
                    clip_stack.push(active_clip.intersect(phys).unwrap_or_default());
                }
                DrawCommand::PopClip => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                    if clip_stack.len() > 1 {
                        let _: Option<Rect> = clip_stack.pop();
                    }
                }
                DrawCommand::BackdropBlur { rect, .. }
                | DrawCommand::RadialGradientRect { rect, .. }
                | DrawCommand::ConicGradientRect { rect, .. } => {
                    let phys: Rect = Rect::new(
                        (rect.get_x() * scale).round(),
                        (rect.get_y() * scale).round(),
                        (rect.get_width() * scale).round().max(0.0),
                        (rect.get_height() * scale).round().max(0.0),
                    );
                    if let Some(vis) = phys.intersect(active_clip)
                        && vis.get_width() > 0.0
                        && vis.get_height() > 0.0
                    {
                        cpu_effect_regions.push(vis);
                    }
                }
                DrawCommand::FillRoundedRect { rect, .. }
                | DrawCommand::LinearGradientRect { rect, .. }
                | DrawCommand::BoxShadow { rect, .. }
                | DrawCommand::TextRun { rect, .. }
                | DrawCommand::Image { rect, .. }
                | DrawCommand::SharedImage { rect, .. }
                | DrawCommand::SpriteRegion { rect, .. }
                | DrawCommand::ExternalSurface { rect, .. } => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                    let pw: usize = ((rect.get_width() * scale).ceil() as usize).max(1);
                    let ph: usize = ((rect.get_height() * scale).ceil() as usize).max(1);
                    gpu_covered_pixels = gpu_covered_pixels.saturating_add(pw.saturating_mul(ph));
                }
                DrawCommand::Circle { radius, .. } => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                    let delta_val: usize = (((*radius) * 2.0 * scale).ceil() as usize).max(1);
                    gpu_covered_pixels =
                        gpu_covered_pixels.saturating_add(delta_val.saturating_mul(delta_val));
                }
                DrawCommand::Line {
                    from, to, width, ..
                }
                | DrawCommand::DashedLine {
                    from, to, width, ..
                } => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                    let lw: usize = (((to.get_x() - from.get_x()).abs().max(*width) * scale).ceil()
                        as usize)
                        .max(1);
                    let lh: usize = (((to.get_y() - from.get_y()).abs().max(*width) * scale).ceil()
                        as usize)
                        .max(1);
                    gpu_covered_pixels = gpu_covered_pixels.saturating_add(lw.saturating_mul(lh));
                }
                DrawCommand::Triangle { p0, p1, p2, .. } => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                    let width_val: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x())
                        - p0.get_x().min(p1.get_x()).min(p2.get_x());
                    let height_val: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y())
                        - p0.get_y().min(p1.get_y()).min(p2.get_y());
                    let pw: usize = ((width_val * scale).ceil() as usize).max(1);
                    let ph: usize = ((height_val * scale).ceil() as usize).max(1);
                    gpu_covered_pixels = gpu_covered_pixels.saturating_add(pw.saturating_mul(ph));
                }
                DrawCommand::Clear(_) | DrawCommand::TextCaret { .. } => {
                    gpu_native_count = gpu_native_count.saturating_add(1);
                }
            }
        }
        (gpu_native_count, gpu_covered_pixels)
    }

    /// Partitions `display_list` into GPU-native primitives versus sparse CPU-only effect regions without rasterizing the full frame.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Frame display list to inspect.
    ///
    /// # Returns
    ///
    /// - `HybridCommandPartition` - Partition counts and tight physical bounds of sparse CPU-only effect regions.
    #[must_use]
    pub fn partition_commands(display_list: &DisplayList) -> HybridCommandPartition {
        let mut clip_stack: Vec<Rect> = Vec::with_capacity(16);
        let mut cpu_effect_regions: Vec<Rect> = Vec::new();
        let (gpu_native_count, gpu_covered_pixels): (usize, usize) =
            Self::partition_commands_into(display_list, &mut clip_stack, &mut cpu_effect_regions);
        HybridCommandPartition {
            gpu_native_count,
            cpu_effect_regions,
            gpu_covered_pixels,
        }
    }

    /// Evaluates whether the sparse CPU-only effect regions from the most recent frame justify `Hybrid` over pure GPU or pure CPU.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hybrid renderer reference.
    /// - `f64` - Pure GPU frame time in milliseconds.
    /// - `f64` - Pure CPU frame time in milliseconds.
    /// - `f64` - Sparse CPU tile raster time in milliseconds.
    /// - `f64` - GPU composite + native primitive time in milliseconds.
    ///
    /// # Returns
    ///
    /// - `HybridNetGainEstimate` - Net gain verdict for `AdaptiveRenderRouter`.
    #[must_use]
    pub fn evaluate_last_frame_net_gain(
        &self,
        gpu_full_ms: f64,
        cpu_full_ms: f64,
        cpu_tile_ms: f64,
        gpu_composite_ms: f64,
    ) -> HybridNetGainEstimate {
        let target_framebuffer: &Framebuffer = self.get_software().get_framebuffer();
        estimate_hybrid_net_gain(
            target_framebuffer.get_width(),
            target_framebuffer.get_height(),
            self.get_last_cpu_effect_regions().as_slice(),
            gpu_full_ms,
            cpu_full_ms,
            cpu_tile_ms,
            gpu_composite_ms,
        )
    }

    /// Compiles GPU-native primitives directly into 64-byte GPU batches on `NativeGpuDriver` and rasterizes ONLY sparse CPU-only effect regions into tight tiles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hybrid renderer.
    /// - `&DisplayList` - Frame display list.
    /// - `DamageRegion` - Dirty damage bounds.
    ///
    /// # Returns
    ///
    /// - `Result<(usize, usize), PlatformError>` - Tuple of `(batches_submitted, pixels_shaded)`.
    pub fn render(
        &mut self,
        display_list: &DisplayList,
        damage: DamageRegion,
    ) -> Result<(usize, usize), PlatformError> {
        self.render_with_physical_size(display_list, damage, None)
    }

    /// Compiles GPU-native primitives directly into 64-byte batches with authoritative physical backing dimensions when provided.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hybrid renderer.
    /// - `&DisplayList` - Frame display list.
    /// - `DamageRegion` - Dirty damage bounds.
    /// - `Option<(u32, u32)>` - Authoritative `(physical_width, physical_height)` preventing `(logical * scale).round()` drift.
    ///
    /// # Returns
    ///
    /// - `Result<(usize, usize), PlatformError>` - Tuple of `(batches_submitted, pixels_shaded)`.
    pub fn render_with_physical_size(
        &mut self,
        display_list: &DisplayList,
        damage: DamageRegion,
        physical_size: Option<(u32, u32)>,
    ) -> Result<(usize, usize), PlatformError> {
        let scale: f32 = display_list.get_scale_factor().clamp(0.25, 16.0);
        let box_size: Size = display_list.get_viewport();
        let (phys_w, phys_h): (u32, u32) = match physical_size {
            Some((width_px, height_px)) if width_px > 0 && height_px > 0 => (width_px, height_px),
            _ => {
                let width_px: u32 = if box_size.get_width() > 0.0 {
                    ((box_size.get_width() * scale).round() as u32).max(1)
                } else {
                    self.get_software().get_framebuffer().get_width().max(1)
                };
                let height_px: u32 = if box_size.get_height() > 0.0 {
                    ((box_size.get_height() * scale).round() as u32).max(1)
                } else {
                    self.get_software().get_framebuffer().get_height().max(1)
                };
                (width_px, height_px)
            }
        };
        if self.get_software().get_framebuffer().get_width() != phys_w
            || self.get_software().get_framebuffer().get_height() != phys_h
        {
            let software_ref: &mut SoftwareRenderer = self.get_mut_software();
            if software_ref.framebuffer_opt().is_some() {
                let _: bool = software_ref.resize_framebuffer_and_invalidate(phys_w, phys_h);
            }
        }
        self.get_mut_gpu_image_atlas().begin_frame();
        let mut current_glyph_h: u32 = self.get_gpu_glyph_atlas().get_height();
        let mut current_img_w: u32 = self.get_gpu_image_atlas().get_width();
        let mut current_img_h: u32 = self.get_gpu_image_atlas().get_height();
        let full_rect: Rect = Rect::new(0.0, 0.0, phys_w as f32, phys_h as f32);
        let mut clip_stack: Vec<(Rect, u16)>;
        let mut blur_jobs: Vec<(usize, Rect, u32, u32, u32, u32)>;
        let mut line_glyphs: Vec<(LineGlyphSlot, f32, i16, u16)>;
        let mut visual_clusters: Vec<(usize, usize, usize, usize, bool, f32)>;
        let mut batch_pool: Vec<GpuBatch>;
        let mut batches: Vec<GpuBatch>;
        let gpu_native_count: usize;
        let gpu_covered_pixels: usize;
        {
            let Self {
                clip_stack_scratch,
                partition_clip_scratch,
                blur_jobs_scratch,
                line_glyphs_scratch,
                visual_clusters_scratch,
                batch_pool_scratch,
                last_cpu_effect_regions,
                last_batches,
                ..
            } = self;
            let (native_cnt, covered_px): (usize, usize) = Self::partition_commands_into(
                display_list,
                partition_clip_scratch,
                last_cpu_effect_regions,
            );
            let mut recycled: Vec<GpuBatch> = take(batch_pool_scratch);
            for mut old_batch in last_batches.drain(..) {
                old_batch.get_mut_primitives().clear();
                recycled.push(old_batch);
            }
            clip_stack = take(clip_stack_scratch);
            blur_jobs = take(blur_jobs_scratch);
            line_glyphs = take(line_glyphs_scratch);
            visual_clusters = take(visual_clusters_scratch);
            batch_pool = recycled;
            batches = take(last_batches);
            gpu_native_count = native_cnt;
            gpu_covered_pixels = covered_px;
        }
        clip_stack.clear();
        clip_stack.push((full_rect, 0));
        batches.clear();
        let mut clear_color: Color = COLOR_TRANSPARENT;
        let max_blur_px: f32 = (64.0 * scale).clamp(64.0, 512.0);
        let mut active_layer_id: u8 = 0;
        blur_jobs.clear();
        for (cmd_idx, cmd) in display_list.get_commands().iter().enumerate() {
            let (active_clip, active_rounded_bits): (Rect, u16) =
                clip_stack.last().copied().unwrap_or((full_rect, 0));
            let clip_arr: [f32; 4] = [
                active_clip.get_x(),
                active_clip.get_y(),
                active_clip.right(),
                active_clip.bottom(),
            ];
            match cmd {
                DrawCommand::Clear(clear_col) => {
                    clear_color = *clear_col;
                }
                DrawCommand::PushClip(rect) => {
                    let phys: Rect = Rect::new(
                        (rect.get_x() * scale).round(),
                        (rect.get_y() * scale).round(),
                        (rect.get_width() * scale).round().max(0.0),
                        (rect.get_height() * scale).round().max(0.0),
                    );
                    let next_scissor: Rect = active_clip.intersect(phys).unwrap_or_default();
                    let next_bits: u16 = GpuPrimitiveInstance::encode_rounded_clip_bits(
                        active_clip,
                        active_rounded_bits,
                        next_scissor,
                        phys,
                        None,
                    );
                    clip_stack.push((next_scissor, next_bits));
                }
                DrawCommand::PushRoundedClip { rect, radius } => {
                    let phys: Rect = Rect::new(
                        (rect.get_x() * scale).round(),
                        (rect.get_y() * scale).round(),
                        (rect.get_width() * scale).round().max(0.0),
                        (rect.get_height() * scale).round().max(0.0),
                    );
                    let next_scissor: Rect = active_clip.intersect(phys).unwrap_or_default();
                    let phys_rad: CornerRadius = CornerRadius::new(
                        radius.get_top_left() * scale,
                        radius.get_top_right() * scale,
                        radius.get_bottom_right() * scale,
                        radius.get_bottom_left() * scale,
                    );
                    let next_bits: u16 = GpuPrimitiveInstance::encode_rounded_clip_bits(
                        active_clip,
                        active_rounded_bits,
                        next_scissor,
                        phys,
                        Some(phys_rad),
                    );
                    clip_stack.push((next_scissor, next_bits));
                }
                DrawCommand::PopClip => {
                    if clip_stack.len() > 1 {
                        let _: Option<(Rect, u16)> = clip_stack.pop();
                    }
                }
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    border,
                } => {
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_rounded_rect_direct(
                            *rect,
                            *color,
                            *radius,
                            *border,
                            clip_arr,
                            scale,
                            active_layer_id,
                        ),
                    );
                }
                DrawCommand::LinearGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_linear_gradient_direct(
                            *rect,
                            *gradient,
                            *radius,
                            clip_arr,
                            scale,
                            active_layer_id,
                        ),
                    );
                }
                DrawCommand::BoxShadow {
                    rect,
                    radius,
                    shadow,
                } => {
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_box_shadow_direct(
                            *rect,
                            *radius,
                            *shadow,
                            clip_arr,
                            scale,
                            max_blur_px,
                            active_layer_id,
                        ),
                    );
                }
                DrawCommand::TextRun { rect, text, style } => {
                    let wrap_w: Option<f32> = if matches!(
                        style.get_overflow(),
                        TextOverflow::Wrap | TextOverflow::Ellipsis
                    ) {
                        Some(rect.get_width().max(1.0))
                    } else {
                        None
                    };
                    let Self {
                        software,
                        gpu_glyph_atlas,
                        gpu_image_atlas,
                        rgba_scratch,
                        ..
                    } = self;
                    let SoftwareRenderer {
                        glyph_atlas: cpu_atlas,
                        font_provider,
                        ..
                    } = software;
                    let use_native_metrics: bool = !font_provider.get_deterministic_only();
                    let (single_line_opt, layout_res_opt, space_adv_phys, tab_adv_phys): (
                        Option<(&str, f32)>,
                        Option<TextLayoutResult>,
                        f32,
                        f32,
                    ) = with_native_text_metrics(use_native_metrics, scale, || {
                        let single: Option<(&str, f32)> =
                            DeterministicTextMeasurer.try_single_line(text, *style, wrap_w);
                        let measured: Option<TextLayoutResult> = if single.is_some() {
                            None
                        } else {
                            Some(DeterministicTextMeasurer.measure(text, *style, wrap_w))
                        };
                        (
                            single,
                            measured,
                            measure_effective_glyph_advance_phys(' ', *style, scale),
                            measure_effective_glyph_advance_phys('\t', *style, scale),
                        )
                    });
                    let phys_font_px: f32 = (style.get_font_size() * scale).max(6.0);
                    let size_tenths: u16 = (phys_font_px.clamp(6.0, 6553.0) * 10.0 + 0.5) as u16;
                    let style_sig: u32 = GlyphAtlas::pack_style_sig(
                        size_tenths,
                        style.get_weight().is_bold(),
                        style.get_family(),
                        style.get_italic(),
                    );
                    let letter_sp: f32 = style.get_letter_spacing() * scale;
                    let (line_count, line_h_phys): (usize, f32) =
                        if let Some((_, single_lh)) = single_line_opt {
                            (1, single_lh * scale)
                        } else if let Some(ref layout_res) = layout_res_opt {
                            (
                                layout_res.get_lines().len(),
                                layout_res.get_line_height_px() * scale,
                            )
                        } else {
                            (0, 0.0)
                        };
                    let run_w_phys: f32 = rect.get_width() * scale;
                    let text_color_u32: u32 =
                        GpuPrimitiveInstance::pack_color_rgba8(style.get_color());
                    let color_emoji_tint_u32: u32 = GpuPrimitiveInstance::pack_color_rgba8(
                        Color::rgba(255, 255, 255, style.get_color().get_alpha()),
                    );
                    let base_x_phys: f32 = (rect.get_x() * scale).round();
                    for line_idx in 0..line_count {
                        let line_y: f32 =
                            (rect.get_y() * scale + (line_idx as f32) * line_h_phys).round();
                        line_glyphs.clear();
                        let mut actual_line_w: f32 = 0.0;
                        let line_str: &str = if let Some((s_line, _)) = single_line_opt {
                            s_line
                        } else if let Some(ref layout_res) = layout_res_opt {
                            layout_res.get_lines()[line_idx].get_text().as_str()
                        } else {
                            break;
                        };
                        let mut byte_idx: usize = 0;
                        let use_visual: bool = text_has_bidi_or_complex(line_str);
                        if use_visual {
                            with_native_text_metrics(use_native_metrics, scale, || {
                                fill_visual_line_clusters(line_str, *style, &mut visual_clusters);
                            });
                        }
                        let mut visual_idx: usize = 0;
                        while if use_visual {
                            visual_idx < visual_clusters.len()
                        } else {
                            byte_idx < line_str.len()
                        } {
                            let (cluster, is_rtl, shaped_adv_phys): (&str, bool, Option<f32>) =
                                if use_visual {
                                    let (bs, be, _, _, rtl_flag, log_adv): (
                                        usize,
                                        usize,
                                        usize,
                                        usize,
                                        bool,
                                        f32,
                                    ) = visual_clusters[visual_idx];
                                    visual_idx += 1;
                                    (&line_str[bs..be], rtl_flag, Some(log_adv * scale))
                                } else {
                                    let next_idx: usize =
                                        next_grapheme_boundary(line_str, byte_idx);
                                    let slice: &str = &line_str[byte_idx..next_idx];
                                    byte_idx = next_idx;
                                    (slice, false, None)
                                };
                            if cluster == " " || cluster == "\t" {
                                let space_adv: f32 = shaped_adv_phys.unwrap_or_else(|| {
                                    if cluster == "\t" {
                                        tab_adv_phys
                                    } else {
                                        space_adv_phys
                                    }
                                });
                                actual_line_w += space_adv;
                                line_glyphs.push((LineGlyphSlot::Space, space_adv, 0, 0));
                                continue;
                            }
                            let Some(first_ch) = cluster.chars().next() else {
                                continue;
                            };
                            let is_single_scalar: bool = cluster.len() == first_ch.len_utf8();
                            if is_single_scalar
                                && is_zero_width_or_combining(first_ch)
                                && !is_emoji_modifier(first_ch)
                            {
                                continue;
                            }
                            let draw_ch: char = if is_single_scalar && is_rtl {
                                bidi_mirror_char(first_ch)
                            } else {
                                first_ch
                            };
                            let (slot, single_key_opt): (u32, Option<GlyphKey>) =
                                if is_single_scalar {
                                    let key: GlyphKey =
                                        GlyphKey::from_text_style(draw_ch, phys_font_px, *style);
                                    let scalar_slot: u32 =
                                        cpu_atlas.get_or_rasterize_slot_with(key, font_provider);
                                    (scalar_slot, Some(key))
                                } else {
                                    let cluster_slot: u32 = cpu_atlas
                                        .get_or_rasterize_cluster_slot_with(
                                            cluster,
                                            phys_font_px,
                                            *style,
                                            font_provider,
                                        );
                                    (cluster_slot, None)
                                };
                            let raster: &RasterizedGlyph = cpu_atlas.glyph_by_slot(slot);
                            if raster.advance_px() <= 0.0 && raster.get_width() == 0 {
                                continue;
                            }
                            let adv_phys: f32 = shaped_adv_phys
                                .filter(|&val: &f32| val > 0.0)
                                .unwrap_or_else(|| raster.advance_px().max(1.0) + letter_sp);
                            let bearing_x: i16 = raster.get_bearing_x();
                            if raster.is_color_rgba() || single_key_opt.is_none() {
                                let is_color: bool = raster.is_color_rgba();
                                let img_key: (u64, u64) = glyph_image_atlas_cache_key(
                                    slot,
                                    style_sig,
                                    is_color,
                                    (raster.get_width(), raster.get_height()),
                                    cluster,
                                );
                                let img_placement_opt: Option<GpuImagePlacement> = if is_color {
                                    gpu_image_atlas.insert_or_get_with_key(
                                        img_key,
                                        raster.get_width(),
                                        raster.get_height(),
                                        raster.get_coverage().as_slice(),
                                        GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM,
                                    )
                                } else {
                                    let cov: &[u8] = raster.get_coverage().as_slice();
                                    rgba_scratch.clear();
                                    rgba_scratch.reserve(cov.len().saturating_mul(4));
                                    for &alpha_b in cov.iter() {
                                        rgba_scratch.extend_from_slice(&[255, 255, 255, alpha_b]);
                                    }
                                    gpu_image_atlas.insert_or_get_with_key(
                                        img_key,
                                        raster.get_width(),
                                        raster.get_height(),
                                        rgba_scratch.as_slice(),
                                        GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM,
                                    )
                                };
                                let next_img_w: u32 = gpu_image_atlas.get_width();
                                let next_img_h: u32 = gpu_image_atlas.get_height();
                                if (next_img_w != current_img_w || next_img_h != current_img_h)
                                    && next_img_w > 0
                                    && next_img_h > 0
                                {
                                    let batch_len: usize = batches.len();
                                    HardwareRenderer::rescale_emitted_image_uvs(
                                        batches.as_mut_slice(),
                                        batch_len,
                                        (current_img_w, current_img_h),
                                        (next_img_w, next_img_h),
                                    );
                                    HardwareRenderer::rescale_line_image_uvs(
                                        line_glyphs.as_mut_slice(),
                                        (current_img_w, current_img_h),
                                        (next_img_w, next_img_h),
                                    );
                                    current_img_w = next_img_w;
                                    current_img_h = next_img_h;
                                }
                                actual_line_w += adv_phys;
                                if let Some(img_slot) = img_placement_opt {
                                    let slot_kind: LineGlyphSlot = if is_color {
                                        LineGlyphSlot::ColorImage(img_slot)
                                    } else {
                                        LineGlyphSlot::TintedImage(img_slot)
                                    };
                                    line_glyphs.push((
                                        slot_kind,
                                        adv_phys,
                                        bearing_x,
                                        raster.get_baseline_y(),
                                    ));
                                } else {
                                    line_glyphs.push((LineGlyphSlot::Space, adv_phys, 0, 0));
                                }
                            } else if let Some(key) = single_key_opt {
                                let placement: GpuGlyphPlacement =
                                    gpu_glyph_atlas.insert_or_get(key, raster);
                                let next_glyph_h: u32 = gpu_glyph_atlas.get_height();
                                if next_glyph_h != current_glyph_h && next_glyph_h > 0 {
                                    let batch_len: usize = batches.len();
                                    HardwareRenderer::rescale_emitted_glyph_uvs(
                                        batches.as_mut_slice(),
                                        batch_len,
                                        line_glyphs.as_mut_slice(),
                                        current_glyph_h,
                                        next_glyph_h,
                                    );
                                    current_glyph_h = next_glyph_h;
                                }
                                actual_line_w += adv_phys;
                                line_glyphs.push((
                                    LineGlyphSlot::Alpha(placement),
                                    adv_phys,
                                    bearing_x,
                                    raster.get_baseline_y(),
                                ));
                            }
                        }
                        let align_x: f32 = match style.get_align() {
                            TextAlign::Left => 0.0,
                            TextAlign::Center => ((run_w_phys - actual_line_w) * 0.5).max(0.0),
                            TextAlign::Right => (run_w_phys - actual_line_w).max(0.0),
                        };
                        let mut pen_x: f32 = base_x_phys + align_x.round();
                        for &(slot_kind, adv_phys, bearing_x, baseline_y) in line_glyphs.iter() {
                            let draw_x: f32 = (pen_x + (bearing_x as f32)).round();
                            match slot_kind {
                                LineGlyphSlot::Alpha(placement)
                                    if placement.get_width() > 0 && placement.get_height() > 0 =>
                                {
                                    let gw: f32 = placement.get_width() as f32;
                                    let gh: f32 = placement.get_height() as f32;
                                    let glyph_y: f32 = line_y
                                        + glyph_baseline_v_offset(
                                            line_h_phys,
                                            style.get_font_size() * scale,
                                            gh,
                                            baseline_y,
                                        );
                                    let kind_flags: u32 = GpuPrimitiveInstance::pack_kind_flags(
                                        PrimKind::GlyphAlpha8,
                                        0,
                                        0,
                                        active_layer_id,
                                    );
                                    let prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                                        rect: [draw_x, glyph_y, gw, gh],
                                        clip_rect: clip_arr,
                                        color_rgba: text_color_u32,
                                        aux_color_rgba: 0,
                                        uv_rect: placement.get_uv_rect(),
                                        radii_border: [0; 4],
                                        kind_flags,
                                        extra_param: 0,
                                    };
                                    Self::push_hybrid_primitive(
                                        &mut batches,
                                        active_clip,
                                        active_rounded_bits,
                                        prim,
                                    );
                                }
                                LineGlyphSlot::ColorImage(img_slot)
                                | LineGlyphSlot::TintedImage(img_slot)
                                    if img_slot.get_width() > 0 && img_slot.get_height() > 0 =>
                                {
                                    let gw: f32 = img_slot.get_width() as f32;
                                    let gh: f32 = img_slot.get_height() as f32;
                                    let glyph_y: f32 = line_y
                                        + glyph_baseline_v_offset(
                                            line_h_phys,
                                            style.get_font_size() * scale,
                                            gh,
                                            baseline_y,
                                        );
                                    let prim_color: u32 = match slot_kind {
                                        LineGlyphSlot::ColorImage(_) => color_emoji_tint_u32,
                                        _ => text_color_u32,
                                    };
                                    let kind_flags: u32 = GpuPrimitiveInstance::pack_kind_flags(
                                        PrimKind::ImageTexture,
                                        1,
                                        0,
                                        active_layer_id,
                                    );
                                    let prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                                        rect: [draw_x, glyph_y, gw, gh],
                                        clip_rect: clip_arr,
                                        color_rgba: prim_color,
                                        aux_color_rgba: 0,
                                        uv_rect: img_slot.get_uv_rect(),
                                        radii_border: [0; 4],
                                        kind_flags,
                                        extra_param: 0,
                                    };
                                    Self::push_hybrid_primitive(
                                        &mut batches,
                                        active_clip,
                                        active_rounded_bits,
                                        prim,
                                    );
                                }
                                _ => {}
                            }
                            pen_x += adv_phys;
                        }
                    }
                }
                DrawCommand::TextCaret {
                    text_rect,
                    content_rect,
                    text,
                    style,
                    caret_height,
                    color,
                    multiline,
                } => {
                    let use_native_metrics: bool = !self
                        .get_software()
                        .get_font_provider()
                        .get_deterministic_only();
                    let meas: TextLayoutResult =
                        with_native_text_metrics(use_native_metrics, scale, || {
                            DeterministicTextMeasurer.measure(
                                text,
                                *style,
                                if *multiline {
                                    Some(text_rect.get_width().max(1.0))
                                } else {
                                    None
                                },
                            )
                        });
                    let layout_tail: Option<(&str, usize, f32)> =
                        meas.get_lines().last().map(|line: &TextLine| {
                            (
                                line.get_text().as_str(),
                                meas.get_lines().len(),
                                meas.get_line_height_px(),
                            )
                        });
                    let SoftwareRenderer {
                        font_provider,
                        glyph_atlas: cpu_atlas,
                        ..
                    } = self.get_mut_software();
                    let caret_quad: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
                        text,
                        layout_tail,
                        (*text_rect, *content_rect),
                        *style,
                        (*caret_height, scale, *multiline),
                        Some(cpu_atlas),
                        Some(font_provider),
                    );
                    let quad: GpuQuadInstance = GpuQuadInstance {
                        rect: caret_quad,
                        clip: clip_arr,
                        color: color.to_f32_array(),
                        secondary_color: [0.0; 4],
                        radii: [0.5 * scale; 4],
                        stroke_or_blur: 0.0,
                        angle_rad: 0.0,
                        kind: GpuPrimitiveKind::RoundedRect as u32,
                        reserved: 0,
                    };
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 0, active_layer_id),
                    );
                }
                DrawCommand::Image { rect, radius, .. }
                | DrawCommand::SharedImage { rect, radius, .. } => {
                    let quad: GpuQuadInstance = GpuQuadInstance {
                        rect: [
                            rect.get_x() * scale,
                            rect.get_y() * scale,
                            rect.get_width() * scale,
                            rect.get_height() * scale,
                        ],
                        clip: clip_arr,
                        color: [1.0, 1.0, 1.0, 1.0],
                        secondary_color: [0.0; 4],
                        radii: [
                            radius.get_top_left() * scale,
                            radius.get_top_right() * scale,
                            radius.get_bottom_right() * scale,
                            radius.get_bottom_left() * scale,
                        ],
                        stroke_or_blur: 0.0,
                        angle_rad: 0.0,
                        kind: GpuPrimitiveKind::TexturedQuad as u32,
                        reserved: 0,
                    };
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 2, active_layer_id),
                    );
                }
                DrawCommand::SpriteRegion { rect, tint, .. } => {
                    let quad: GpuQuadInstance = GpuQuadInstance {
                        rect: [
                            rect.get_x() * scale,
                            rect.get_y() * scale,
                            rect.get_width() * scale,
                            rect.get_height() * scale,
                        ],
                        clip: clip_arr,
                        color: tint.to_f32_array(),
                        secondary_color: [0.0; 4],
                        radii: [0.0; 4],
                        stroke_or_blur: 0.0,
                        angle_rad: 0.0,
                        kind: GpuPrimitiveKind::TexturedQuad as u32,
                        reserved: 1,
                    };
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 2, active_layer_id),
                    );
                }
                DrawCommand::ExternalSurface { rect, radius } => {
                    let quad: GpuQuadInstance = GpuQuadInstance {
                        rect: [
                            rect.get_x() * scale,
                            rect.get_y() * scale,
                            rect.get_width() * scale,
                            rect.get_height() * scale,
                        ],
                        clip: clip_arr,
                        color: [1.0, 1.0, 1.0, 1.0],
                        secondary_color: [0.0; 4],
                        radii: [
                            radius.get_top_left() * scale,
                            radius.get_top_right() * scale,
                            radius.get_bottom_right() * scale,
                            radius.get_bottom_left() * scale,
                        ],
                        stroke_or_blur: 0.0,
                        angle_rad: 0.0,
                        kind: GpuPrimitiveKind::ExternalSurface as u32,
                        reserved: 0,
                    };
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 3, active_layer_id),
                    );
                }
                DrawCommand::Circle {
                    center,
                    radius,
                    color,
                } => {
                    let quad: GpuQuadInstance =
                        GpuQuadInstance::from_circle(*center, *radius, *color, clip_arr, scale);
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 0, active_layer_id),
                    );
                }
                DrawCommand::Line {
                    from,
                    to,
                    color,
                    width,
                } => {
                    let quad: GpuQuadInstance =
                        GpuQuadInstance::from_line(*from, *to, *color, *width, clip_arr, scale);
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 0, active_layer_id),
                    );
                }
                DrawCommand::DashedLine {
                    from,
                    to,
                    color,
                    width,
                    dash,
                } => {
                    let _: usize =
                        dash.emit_segments(*from, *to, |seg_from: Point, seg_to: Point| {
                            let quad: GpuQuadInstance = GpuQuadInstance::from_line(
                                seg_from, seg_to, *color, *width, clip_arr, scale,
                            );
                            Self::push_hybrid_primitive(
                                &mut batches,
                                active_clip,
                                active_rounded_bits,
                                GpuPrimitiveInstance::from_quad_instance(&quad, 0, active_layer_id),
                            );
                        });
                }
                DrawCommand::Triangle { p0, p1, p2, color } => {
                    let quad: GpuQuadInstance =
                        GpuQuadInstance::from_triangle(*p0, *p1, *p2, *color, clip_arr, scale);
                    Self::push_hybrid_primitive(
                        &mut batches,
                        active_clip,
                        active_rounded_bits,
                        GpuPrimitiveInstance::from_quad_instance(&quad, 0, active_layer_id),
                    );
                }
                DrawCommand::BackdropBlur { rect, radius, .. }
                | DrawCommand::RadialGradientRect { rect, radius, .. }
                | DrawCommand::ConicGradientRect { rect, radius, .. } => {
                    let phys: Rect = Rect::new(
                        (rect.get_x() * scale).round(),
                        (rect.get_y() * scale).round(),
                        (rect.get_width() * scale).round().max(0.0),
                        (rect.get_height() * scale).round().max(0.0),
                    );
                    let Some(vis) = phys.intersect(active_clip) else {
                        continue;
                    };
                    let clipped_x: f32 = vis.get_x().clamp(0.0, phys_w as f32);
                    let clipped_y: f32 = vis.get_y().clamp(0.0, phys_h as f32);
                    let clipped_w: f32 = vis
                        .get_width()
                        .min((phys_w as f32 - clipped_x).max(0.0))
                        .max(0.0);
                    let clipped_h: f32 = vis
                        .get_height()
                        .min((phys_h as f32 - clipped_y).max(0.0))
                        .max(0.0);
                    if clipped_w <= 0.0 || clipped_h <= 0.0 {
                        continue;
                    }
                    let tight_rect: Rect = Rect::new(clipped_x, clipped_y, clipped_w, clipped_h);
                    if !damage.get_full_damage()
                        && let Some(dmg_rect) = damage.bounds_rect()
                        && tight_rect.intersect(dmg_rect).is_none()
                    {
                        continue;
                    }
                    let tx: u32 = (clipped_x.floor() as u32).min(phys_w.saturating_sub(1));
                    let ty: u32 = (clipped_y.floor() as u32).min(phys_h.saturating_sub(1));
                    let tw: u32 = (clipped_w.ceil() as u32)
                        .min(phys_w.saturating_sub(tx))
                        .max(1);
                    let th: u32 = (clipped_h.ceil() as u32)
                        .min(phys_h.saturating_sub(ty))
                        .max(1);
                    blur_jobs.push((cmd_idx, tight_rect, tx, ty, tw, th));
                    let tile_uv: [u16; 4] = encode_glyph_atlas_uv(tx, ty, tw, th, phys_w, phys_h);
                    let quad: [f32; 4] = [clipped_x, clipped_y, clipped_w, clipped_h];
                    let radius_cap: f32 = GpuPrimitiveInstance::corner_radius_cap(quad, 0, 0.0);
                    active_layer_id = active_layer_id.wrapping_add(1);
                    let tile_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                        rect: quad,
                        clip_rect: clip_arr,
                        color_rgba: GpuPrimitiveInstance::pack_color_rgba8(COLOR_WHITE),
                        aux_color_rgba: 0,
                        uv_rect: tile_uv,
                        radii_border: [
                            GpuPrimitiveInstance::pack_u16_q4(
                                (radius.get_top_left() * scale).min(radius_cap),
                            ),
                            GpuPrimitiveInstance::pack_u16_q4(
                                (radius.get_top_right() * scale).min(radius_cap),
                            ),
                            GpuPrimitiveInstance::pack_u16_q4(
                                (radius.get_bottom_right() * scale).min(radius_cap),
                            ),
                            GpuPrimitiveInstance::pack_u16_q4(
                                (radius.get_bottom_left() * scale).min(radius_cap),
                            ),
                        ],
                        kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                            PrimKind::ImageTexture,
                            0,
                            2,
                            active_layer_id,
                        ),
                        extra_param: 0,
                    };
                    let mut blur_batch: GpuBatch = batch_pool.pop().unwrap_or_default();
                    blur_batch.get_mut_primitives().clear();
                    blur_batch.set_scissor(active_clip);
                    blur_batch.set_layer_id(active_layer_id);
                    blur_batch
                        .get_mut_primitives()
                        .push(tile_prim.with_rounded_clip_bits(active_rounded_bits));
                    batches.push(blur_batch);
                    active_layer_id = active_layer_id.wrapping_add(1);
                }
            }
        }
        let mut cpu_tiles: usize = 0;
        let mut cpu_pixels: usize = 0;
        let mut cpu_upload_bytes: usize = 0;
        if !blur_jobs.is_empty() {
            let full_cmds: &[DrawCommand] = display_list.get_commands();
            let dl_vp: Size = display_list.get_viewport();
            let dl_scale: f32 = display_list.get_scale_factor();
            for &(cmd_idx, tight_rect, tx, ty, tw, th) in blur_jobs.iter() {
                let tile_bytes: usize = (tw as usize)
                    .saturating_mul(th as usize)
                    .saturating_mul(HYBRID_RGBA8_BYTES_PER_PIXEL);
                cpu_upload_bytes = cpu_upload_bytes.saturating_add(tile_bytes);
                let mut prefix_dl: DisplayList = DisplayList::default();
                prefix_dl.reset(dl_vp, dl_scale);
                for prefix_cmd in full_cmds.iter().take(cmd_idx.saturating_add(1)) {
                    prefix_dl.push(prefix_cmd.clone());
                }
                let mut sparse_damage: DamageRegion = DamageRegion::default();
                sparse_damage.add_rect(tight_rect);
                let (tiles, pixels): (usize, usize) = self
                    .get_mut_software()
                    .render_with_physical_size(&prefix_dl, sparse_damage, Some((phys_w, phys_h)));
                cpu_tiles = cpu_tiles.saturating_add(tiles);
                cpu_pixels = cpu_pixels.saturating_add(pixels);
                let Self {
                    software, driver, ..
                } = self;
                let fb_pixels: &[u8] = software.get_framebuffer().get_pixels();
                let stride: usize = (phys_w as usize).saturating_mul(HYBRID_RGBA8_BYTES_PER_PIXEL);
                let offset: usize = (ty as usize)
                    .saturating_mul(stride)
                    .saturating_add((tx as usize).saturating_mul(HYBRID_RGBA8_BYTES_PER_PIXEL));
                if offset < fb_pixels.len() {
                    let _: bool = driver.upload_texture_dirty_rect(
                        GpuAtlasPixelFormat::Rgba8Unorm,
                        2,
                        (phys_w, phys_h),
                        (tx, ty, tw, th),
                        &fb_pixels[offset..],
                        stride,
                    );
                }
            }
        }
        if batches.is_empty() {
            let mut empty_batch: GpuBatch = batch_pool.pop().unwrap_or_default();
            empty_batch.get_mut_primitives().clear();
            empty_batch.set_scissor(full_rect);
            batches.push(empty_batch);
        }
        let Self {
            driver,
            gpu_glyph_atlas,
            clip_stack_scratch,
            blur_jobs_scratch,
            line_glyphs_scratch,
            visual_clusters_scratch,
            batch_pool_scratch,
            last_gpu_native_commands,
            last_cpu_tile_count,
            last_cpu_upload_bytes,
            last_cpu_rasterized_pixels,
            last_batches,
            ..
        } = self;
        *clip_stack_scratch = clip_stack;
        *blur_jobs_scratch = blur_jobs;
        *line_glyphs_scratch = line_glyphs;
        *visual_clusters_scratch = visual_clusters;
        *batch_pool_scratch = batch_pool;
        let _: usize = gpu_glyph_atlas.flush_to_driver(driver);
        *last_gpu_native_commands = gpu_native_count;
        *last_cpu_tile_count = cpu_tiles;
        *last_cpu_upload_bytes = cpu_upload_bytes;
        *last_cpu_rasterized_pixels = cpu_pixels;
        let submitted: usize =
            driver.submit_batches(phys_w, phys_h, clear_color, batches.as_slice())?;
        *last_batches = batches;
        let total_pixels: usize = if cpu_pixels > 0 {
            gpu_covered_pixels.saturating_add(cpu_pixels)
        } else {
            gpu_covered_pixels.max(1)
        };
        Ok((submitted.max(1), total_pixels))
    }

    /// Appends `prim` with `rounded_bits` into the active `GpuBatch` tail matching `scissor`, opening a new batch when scissor or capacity changes.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuBatch>` - Output batch stream.
    /// - `Rect` - Active physical scissor rectangle.
    /// - `u16` - Packed 6-bit rounded-clip metadata bits.
    /// - `GpuPrimitiveInstance` - Compiled 64-byte GPU primitive instance.
    fn push_hybrid_primitive(
        batches: &mut Vec<GpuBatch>,
        scissor: Rect,
        rounded_bits: u16,
        prim: GpuPrimitiveInstance,
    ) {
        if scissor.get_width() <= 0.0 || scissor.get_height() <= 0.0 {
            return;
        }
        let clipped: GpuPrimitiveInstance = prim.with_rounded_clip_bits(rounded_bits);
        let prim_layer: u8 = clipped.layer_id();
        if let Some(tail) = batches.last_mut()
            && tail.get_scissor() == scissor
            && tail.get_layer_id() == prim_layer
            && tail.get_primitives().len() < MAX_QUADS_PER_BATCH
        {
            tail.get_mut_primitives().push(clipped);
            return;
        }
        let mut next_batch: GpuBatch = GpuBatch::default();
        next_batch.set_scissor(scissor);
        next_batch.set_layer_id(prim_layer);
        next_batch.get_mut_primitives().push(clipped);
        batches.push(next_batch);
    }
}
