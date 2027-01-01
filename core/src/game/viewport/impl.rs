use super::*;

/// Viewport-local drawing primitives for `GameRenderContext`.
impl<'a> GameRenderContext<'a> {
    /// Creates a `GameRenderContext` bound to `bounds` and `display_list`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Viewport bounds in root logical coordinates.
    /// - `&'a mut DisplayList` - Target display list.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed viewport render context.
    pub fn new(bounds: Rect, display_list: &'a mut DisplayList) -> Self {
        Self {
            bounds,
            display_list,
            gpu_composite: None,
        }
    }

    /// Binds a shared same-device GPU render target texture to be composited directly beneath EUV HUD overlays in a single present without CPU readback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local destination rectangle inside the viewport.
    /// - `GpuTextureHandle` - Valid same-device GPU render target handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the handle is valid and bound for direct GPU compositing.
    pub fn composite_gpu_texture(&mut self, rect: Rect, handle: GpuTextureHandle) -> bool {
        if !handle.is_valid() {
            return false;
        }
        let Self {
            bounds,
            gpu_composite,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        *gpu_composite = Some(GpuCompositeDescriptor::new(world, handle, 0, true));
        true
    }

    /// Returns the bound GPU composite descriptor emitted during this frame, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Render context reference.
    ///
    /// # Returns
    ///
    /// - `Option<GpuCompositeDescriptor>` - Bound GPU composite target descriptor.
    #[must_use]
    pub fn gpu_composite_target(&self) -> Option<GpuCompositeDescriptor> {
        let Self { gpu_composite, .. } = self;
        *gpu_composite
    }

    /// Consumes and returns the bound GPU composite descriptor emitted during this frame for direct single-pass UI+3D compositing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    ///
    /// # Returns
    ///
    /// - `Option<GpuCompositeDescriptor>` - Bound GPU composite target descriptor if one was attached.
    #[must_use]
    pub fn take_gpu_composite_target(&mut self) -> Option<GpuCompositeDescriptor> {
        let Self { gpu_composite, .. } = self;
        gpu_composite.take()
    }

    /// Composes a `GpuSharedSurface` directly onto the shared GPU present chain with zero CPU readback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&mut GpuSharedSurface` - Shared 3D+HUD GPU presentation surface.
    /// - `u64` - Active compositor logical GPU device identifier.
    ///
    /// # Returns
    ///
    /// - `SharedGpuCompositeReceipt` - Honest receipt reporting zero-readback GPU compositing telemetry.
    pub fn compose_shared_gpu_surface(
        &mut self,
        surface: &mut GpuSharedSurface,
        compositor_device_id: u64,
    ) -> SharedGpuCompositeReceipt {
        surface.compose_frame(compositor_device_id, self)
    }

    /// Blits a pooled CPU fallback frame lease into `rect` inside this game viewport with zero per-frame pixel copy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local destination rectangle.
    /// - `&PooledFrameLease` - Rendered pooled RGBA8 frame lease.
    pub fn blit_pooled_frame(&mut self, rect: Rect, lease: &PooledFrameLease) {
        let frame_ref: PooledFrameRef = lease.to_frame_ref();
        self.blit_pooled_frame_ref(rect, &frame_ref);
    }

    /// Blits a zero-copy `PooledFrameRef` handle into `rect` inside this game viewport via `Arc` sharing without pixel copy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local destination rectangle.
    /// - `&PooledFrameRef` - Shared pooled RGBA8 frame reference.
    pub fn blit_pooled_frame_ref(&mut self, rect: Rect, frame: &PooledFrameRef) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        display_list.push(DrawCommand::SharedImage {
            rect: world,
            width: frame.get_width(),
            height: frame.get_height(),
            pixels: frame.shared_pixels(),
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
    }

    /// Returns `true` when the active compositor executes hardware GPU offscreen scene passes (`OceanFluid` / `World3d`) directly without CPU pixel rasterization.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when direct-GPU hardware scene rendering is active.
    #[must_use]
    pub fn is_direct_gpu_active(&self) -> bool {
        let Self { display_list, .. } = self;
        display_list.get_direct_gpu_scene_enabled()
    }

    /// Returns the hysteresis-stabilized offscreen 3D/water shader workload scale (`1.0` = `100%` maximum quality, never affecting UI/text/vector 1:1 physical pixels).
    ///
    /// # Returns
    ///
    /// - `f32` - Full native offscreen workload resolution multiplier (`1.0`).
    #[must_use]
    pub fn scene_workload_scale(&self) -> f32 {
        active_scene_workload_scale()
    }

    /// Submits a hardware GPU offscreen scene pass (`OceanFluid` or `World3d`) and emits a matching `DrawCommand::ExternalSurface` composite quad.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Local destination rectangle inside the viewport.
    /// - `DirectGpuScenePass` - Hardware GPU offscreen render pass descriptor.
    pub fn submit_gpu_scene_pass(&mut self, rect: Rect, pass: DirectGpuScenePass) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        display_list.set_gpu_scene_pass(Some(pass));
        display_list.push(DrawCommand::ExternalSurface {
            rect: world,
            radius: CornerRadius::default(),
        });
    }

    /// Returns the logical width and height of the game viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Render context reference.
    ///
    /// # Returns
    ///
    /// - `Size` - Viewport size in logical pixels.
    #[must_use]
    pub fn viewport_size(&self) -> Size {
        let Self { bounds, .. } = self;
        Size::new(bounds.get_width(), bounds.get_height())
    }

    /// Returns the active display DPI scale factor of the target `DisplayList` (`>= 0.5`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Render context reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display DPI scale factor.
    #[must_use]
    pub fn scale_factor(&self) -> f32 {
        let Self { display_list, .. } = self;
        let raw: f32 = display_list.get_scale_factor();
        if raw.is_finite() && raw > 0.0 {
            raw.clamp(0.5, 6.0)
        } else {
            1.0
        }
    }

    /// Fills the entire game viewport with `color`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Color` - Background clear color.
    pub fn clear(&mut self, color: Color) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        display_list.push(DrawCommand::FillRoundedRect {
            rect: *bounds,
            color,
            radius: CornerRadius::default(),
            border: Border::default(),
        });
    }

    /// Draws an axis-aligned solid rectangle in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local rectangle bounds.
    /// - `Color` - Fill color.
    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.fill_rounded_rect(rect, color, 0.0);
    }

    /// Draws a rounded solid rectangle in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local rectangle bounds.
    /// - `Color` - Fill color.
    /// - `f32` - Corner radius in logical pixels.
    pub fn fill_rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        display_list.push(DrawCommand::FillRoundedRect {
            rect: world,
            color,
            radius: CornerRadius::all(radius),
            border: Border::default(),
        });
    }

    /// Draws an outlined rectangle with uniform rounded corners in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local rectangle bounds.
    /// - `f32` - Stroke thickness in logical pixels.
    /// - `Color` - Stroke color.
    /// - `f32` - Uniform corner radius in logical pixels.
    pub fn stroke_rounded_rect(
        &mut self,
        rect: Rect,
        stroke_width: f32,
        color: Color,
        radius: f32,
    ) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        display_list.push(DrawCommand::FillRoundedRect {
            rect: world,
            color: COLOR_TRANSPARENT,
            radius: CornerRadius::all(radius.max(0.0)),
            border: Border::new(stroke_width, color),
        });
    }

    /// Draws an outlined rectangle in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local rectangle bounds.
    /// - `f32` - Stroke thickness in logical pixels.
    /// - `Color` - Stroke color.
    pub fn stroke_rect(&mut self, rect: Rect, stroke_width: f32, color: Color) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        display_list.push(DrawCommand::FillRoundedRect {
            rect: world,
            color: COLOR_TRANSPARENT,
            radius: CornerRadius::default(),
            border: Border::new(stroke_width, color),
        });
    }

    /// Draws a filled circle in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Point` - Circle center in viewport-local coordinates.
    /// - `f32` - Circle radius in logical pixels.
    /// - `Color` - Fill color.
    pub fn fill_circle(&mut self, center: Point, radius: f32, color: Color) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Point = Point::new(
            bounds.get_x() + center.get_x(),
            bounds.get_y() + center.get_y(),
        );
        display_list.push(DrawCommand::Circle {
            center: world,
            radius,
            color,
        });
    }

    /// Draws an RGBA8 `ImageBuffer` stretched into `rect` inside this game viewport (ideal for 3D render targets).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local destination rectangle inside the viewport.
    /// - `ImageBuffer` - Source RGBA8 pixel buffer.
    pub fn draw_image(&mut self, rect: Rect, buffer: ImageBuffer) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        );
        display_list.push(DrawCommand::Image {
            rect: world,
            buffer,
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
    }

    /// Draws an anti-aliased line segment in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Point` - Segment start point.
    /// - `Point` - Segment end point.
    /// - `f32` - Line width in logical pixels.
    /// - `Color` - Line color.
    pub fn draw_line(&mut self, from: Point, to: Point, width: f32, color: Color) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        display_list.push(DrawCommand::Line {
            from: Point::new(bounds.get_x() + from.get_x(), bounds.get_y() + from.get_y()),
            to: Point::new(bounds.get_x() + to.get_x(), bounds.get_y() + to.get_y()),
            color,
            width,
        });
    }

    /// Draws an anti-aliased dashed line segment inside the game viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Point` - Segment start point.
    /// - `Point` - Segment end point.
    /// - `f32` - Line width in logical pixels.
    /// - `Color` - Stroke color.
    /// - `StrokeDash` - Repeating dash pattern.
    pub fn draw_dashed_line(
        &mut self,
        from: Point,
        to: Point,
        width: f32,
        color: Color,
        dash: StrokeDash,
    ) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        display_list.push(DrawCommand::DashedLine {
            from: Point::new(bounds.get_x() + from.get_x(), bounds.get_y() + from.get_y()),
            to: Point::new(bounds.get_x() + to.get_x(), bounds.get_y() + to.get_y()),
            color,
            width,
            dash,
        });
    }

    /// Draws a radial-gradient rounded rectangle inside the game viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local bounds relative to the viewport origin.
    /// - `RadialGradient` - Radial gradient parameters.
    /// - `CornerRadius` - Corner radii in logical pixels.
    pub fn draw_radial_gradient_rect(
        &mut self,
        rect: Rect,
        gradient: RadialGradient,
        radius: CornerRadius,
    ) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        display_list.push(DrawCommand::RadialGradientRect {
            rect: Rect::new(
                bounds.get_x() + rect.get_x(),
                bounds.get_y() + rect.get_y(),
                rect.get_width(),
                rect.get_height(),
            ),
            gradient,
            radius,
        });
    }

    /// Draws an angular conic-gradient rounded rectangle inside the game viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local bounds relative to the viewport origin.
    /// - `ConicGradient` - Conic gradient parameters.
    /// - `CornerRadius` - Corner radii in logical pixels.
    pub fn draw_conic_gradient_rect(
        &mut self,
        rect: Rect,
        gradient: ConicGradient,
        radius: CornerRadius,
    ) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        display_list.push(DrawCommand::ConicGradientRect {
            rect: Rect::new(
                bounds.get_x() + rect.get_x(),
                bounds.get_y() + rect.get_y(),
                rect.get_width(),
                rect.get_height(),
            ),
            gradient,
            radius,
        });
    }

    /// Draws HUD or debug text inside the game viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Point` - Top-left local position.
    /// - `String` - Text string.
    /// - `f32` - Font size in logical pixels.
    /// - `Color` - Text color.
    pub fn draw_text(&mut self, position: Point, text: String, font_size: f32, color: Color) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let mut style: TextStyle = TextStyle::default();
        style.set_font_size(font_size);
        style.set_color(color);
        display_list.push(DrawCommand::TextRun {
            rect: Rect::new(
                bounds.get_x() + position.get_x(),
                bounds.get_y() + position.get_y(),
                (bounds.get_width() - position.get_x()).max(0.0),
                font_size * 1.6,
            ),
            text,
            style,
        });
    }

    /// Draws clipped HUD or debug text constrained strictly inside `rect` with explicit overflow policy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local text bounding and clip rectangle.
    /// - `String` - Text string.
    /// - `f32` - Font size in logical pixels.
    /// - `Color` - Foreground color.
    /// - `TextOverflow` - Wrapping or ellipsis overflow policy.
    pub fn draw_text_in_rect(
        &mut self,
        rect: Rect,
        text: String,
        font_size: f32,
        color: Color,
        overflow: TextOverflow,
    ) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let world: Rect = Rect::new(
            bounds.get_x() + rect.get_x(),
            bounds.get_y() + rect.get_y(),
            rect.get_width().max(0.0),
            rect.get_height().max(0.0),
        );
        let mut style: TextStyle = TextStyle::default();
        style.set_font_size(font_size);
        style.set_color(color);
        style.set_overflow(overflow);
        display_list.push(DrawCommand::PushClip(world));
        display_list.push(DrawCommand::TextRun {
            rect: world,
            text,
            style,
        });
        display_list.push(DrawCommand::PopClip);
    }

    /// Draws HUD or debug text from a borrowed slice using the display list's recycled string pool for zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Point` - Top-left local position.
    /// - `&str` - Borrowed UTF-8 text slice.
    /// - `f32` - Font size in logical pixels.
    /// - `Color` - Text color.
    pub fn draw_text_str(&mut self, position: Point, text: &str, font_size: f32, color: Color) {
        let pooled: String = {
            let Self { display_list, .. } = self;
            display_list.alloc_text(text)
        };
        self.draw_text(position, pooled, font_size, color);
    }

    /// Blits an external 2D/3D engine RGBA8 `ImageBuffer` directly into the viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Rect` - Local destination rectangle.
    /// - `ImageBuffer` - External engine rendered frame or sprite sheet.
    pub fn blit_framebuffer(&mut self, rect: Rect, buffer: ImageBuffer) {
        self.draw_image(rect, buffer);
    }

    /// Draws a filled triangle in viewport-local coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `Point` - First vertex.
    /// - `Point` - Second vertex.
    /// - `Point` - Third vertex.
    /// - `Color` - Fill color.
    pub fn fill_triangle(&mut self, p0: Point, p1: Point, p2: Point, color: Color) {
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        let ox: f32 = bounds.get_x();
        let oy: f32 = bounds.get_y();
        display_list.push(DrawCommand::Triangle {
            p0: Point::new(ox + p0.get_x(), oy + p0.get_y()),
            p1: Point::new(ox + p1.get_x(), oy + p1.get_y()),
            p2: Point::new(ox + p2.get_x(), oy + p2.get_y()),
            color,
        });
    }

    /// Draws a cropped frame from a `SpriteSheet` into `rect` with multiplicative `tint`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&SpriteSheet` - Source sprite sheet.
    /// - `u32` - Zero-based animation frame index.
    /// - `Rect` - Destination viewport-local rectangle.
    /// - `Color` - Multiplicative tint color.
    pub fn draw_sprite_frame(
        &mut self,
        sheet: &SpriteSheet,
        frame_index: u32,
        rect: Rect,
        tint: Color,
    ) {
        let src_rect: Rect = sheet.frame_rect(frame_index);
        let Self {
            bounds,
            display_list,
            ..
        } = self;
        display_list.push(DrawCommand::SpriteRegion {
            rect: Rect::new(
                bounds.get_x() + rect.get_x(),
                bounds.get_y() + rect.get_y(),
                rect.get_width(),
                rect.get_height(),
            ),
            buffer: sheet.get_texture().clone(),
            src_rect,
            tint,
        });
    }

    /// Renders all visible tiles of `tilemap` through `camera` using hoisted camera shake, cached static chunk batches, and horizontal run merging.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&TileMap` - Grid tilemap to draw.
    /// - `&Camera2D` - Active 2D world camera.
    pub fn render_tilemap(&mut self, tilemap: &TileMap, camera: &Camera2D) {
        let box_size: Size = self.viewport_size();
        let vis: Rect = camera.visible_world_rect(box_size);
        let timestamp_val: f32 = tilemap.get_tile_size();
        if !timestamp_val.is_finite() || timestamp_val <= 0.0 {
            return;
        }
        let (cam_x, cam_y, zoom, half_w, half_h): (f32, f32, f32, f32, f32) =
            camera.projection_params(box_size);
        let min_c: usize = (vis.get_x() / timestamp_val).floor().max(0.0) as usize;
        let max_c: usize =
            ((vis.right() / timestamp_val).ceil().max(0.0) as usize).min(tilemap.get_columns());
        let min_r: usize = (vis.get_y() / timestamp_val).floor().max(0.0) as usize;
        let max_r: usize =
            ((vis.bottom() / timestamp_val).ceil().max(0.0) as usize).min(tilemap.get_rows());
        let tile_px: f32 = (timestamp_val * zoom).max(1.0);
        if tilemap.has_fresh_chunk_cache() {
            for chunk in tilemap.cached_chunks().iter() {
                if chunk.get_max_col() <= min_c
                    || chunk.get_min_col() >= max_c
                    || chunk.get_max_row() <= min_r
                    || chunk.get_min_row() >= max_r
                {
                    continue;
                }
                for run in chunk.get_runs().iter() {
                    let red_val: usize = run.get_row();
                    if red_val < min_r || red_val >= max_r {
                        continue;
                    }
                    let c0: usize = run.get_col().max(min_c);
                    let c1: usize = (run.get_col() + run.get_span_cols()).min(max_c);
                    if c0 >= c1 {
                        continue;
                    }
                    let sx: f32 = ((c0 as f32) * timestamp_val - cam_x) * zoom + half_w;
                    let sy: f32 = ((red_val as f32) * timestamp_val - cam_y) * zoom + half_h;
                    let run_w: f32 = ((c1 - c0) as f32) * tile_px + 0.5;
                    self.fill_rect(Rect::new(sx, sy, run_w, tile_px + 0.5), run.get_color());
                }
            }
            return;
        }
        let palette: &[TilePaletteEntry] = tilemap.get_palette().as_slice();
        let cells: &[u16] = tilemap.get_cells().as_slice();
        let cols: usize = tilemap.get_columns();
        for row in min_r..max_r {
            let row_cells: &[u16] = &cells[(row * cols)..((row + 1) * cols)];
            let sy: f32 = ((row as f32) * timestamp_val - cam_y) * zoom + half_h;
            let mut col: usize = min_c;
            while col < max_c {
                let tid: u16 = row_cells[col];
                if tid == 0 {
                    col += 1;
                    continue;
                }
                let Some(entry) = palette.get(tid as usize) else {
                    col += 1;
                    continue;
                };
                let color: Color = entry.get_color();
                let start_col: usize = col;
                col += 1;
                while col < max_c {
                    let next_tid: u16 = row_cells[col];
                    if next_tid == 0 {
                        break;
                    }
                    let same_color: bool = palette
                        .get(next_tid as usize)
                        .is_some_and(|event_ref: &TilePaletteEntry| event_ref.get_color() == color);
                    if !same_color {
                        break;
                    }
                    col += 1;
                }
                let sx: f32 = ((start_col as f32) * timestamp_val - cam_x) * zoom + half_w;
                let run_w: f32 = ((col - start_col) as f32) * tile_px + 0.5;
                self.fill_rect(Rect::new(sx, sy, run_w, tile_px + 0.5), color);
            }
        }
    }

    /// Emits draw commands for a single visible 2D sprite entity using hoisted camera projection parameters.
    ///
    /// # Arguments
    ///
    /// - `Sprite2D` - Sprite appearance descriptor.
    /// - `EntityTransform` - World-space entity transform.
    /// - `(f32, f32, f32, f32, f32)` - Hoisted `(cam_x, cam_y, zoom, half_w, half_h)` camera parameters.
    fn draw_sprite_entity(
        &mut self,
        sp: Sprite2D,
        transform_val: EntityTransform,
        cam_params: (f32, f32, f32, f32, f32),
    ) {
        let (cam_x, cam_y, zoom, half_w, half_h): (f32, f32, f32, f32, f32) = cam_params;
        let pos: Point = transform_val.get_position();
        let center: Point = Point::new(
            (pos.get_x() - cam_x) * zoom + half_w,
            (pos.get_y() - cam_y) * zoom + half_h,
        );
        let width_val: f32 =
            sp.get_size().get_width() * transform_val.get_scale().get_width() * zoom;
        let height_val: f32 =
            sp.get_size().get_height() * transform_val.get_scale().get_height() * zoom;
        match sp.get_shape() {
            EntityVisualShape::Rect => {
                let rect: Rect = Rect::new(
                    center.get_x() - width_val * 0.5,
                    center.get_y() - height_val * 0.5,
                    width_val,
                    height_val,
                );
                self.fill_rounded_rect(rect, sp.get_color(), sp.get_corner_radius() * zoom);
                if sp.get_accent().get_alpha() > 0 {
                    self.stroke_rounded_rect(
                        rect,
                        1.5,
                        sp.get_accent(),
                        sp.get_corner_radius() * zoom,
                    );
                }
            }
            EntityVisualShape::Circle => {
                let red_val: f32 = (width_val.min(height_val) * 0.5).max(1.0);
                self.fill_circle(center, red_val, sp.get_color());
                if sp.get_accent().get_alpha() > 0 && red_val > 3.0 {
                    self.fill_circle(center, red_val * 0.45, sp.get_accent());
                }
            }
            EntityVisualShape::Triangle => {
                let ang: f32 = transform_val.get_rotation_rad();
                let (sin_a, cos_a): (f32, f32) = ang.sin_cos();
                let rx: f32 = width_val * 0.55;
                let ry: f32 = height_val * 0.48;
                let nose: Point =
                    Point::new(center.get_x() + cos_a * rx, center.get_y() + sin_a * rx);
                let left: Point = Point::new(
                    center.get_x() - cos_a * (rx * 0.72) - sin_a * ry,
                    center.get_y() - sin_a * (rx * 0.72) + cos_a * ry,
                );
                let right: Point = Point::new(
                    center.get_x() - cos_a * (rx * 0.72) + sin_a * ry,
                    center.get_y() - sin_a * (rx * 0.72) - cos_a * ry,
                );
                self.fill_triangle(nose, left, right, sp.get_color());
                if sp.get_accent().get_alpha() > 0 {
                    self.fill_circle(
                        center,
                        (width_val.min(height_val) * 0.16).max(2.0),
                        sp.get_accent(),
                    );
                }
            }
            EntityVisualShape::Diamond => {
                let hw: f32 = width_val * 0.5;
                let hh: f32 = height_val * 0.5;
                let top: Point = Point::new(center.get_x(), center.get_y() - hh);
                let right: Point = Point::new(center.get_x() + hw, center.get_y());
                let bottom: Point = Point::new(center.get_x(), center.get_y() + hh);
                let left: Point = Point::new(center.get_x() - hw, center.get_y());
                self.fill_triangle(top, right, bottom, sp.get_color());
                self.fill_triangle(top, bottom, left, sp.get_color());
                if sp.get_accent().get_alpha() > 0 {
                    self.fill_circle(
                        center,
                        (width_val.min(height_val) * 0.18).max(2.0),
                        sp.get_accent(),
                    );
                }
            }
        }
    }

    /// Appends one `(z_order, entity_index)` entry to the stack buffer, spilling to `heap_order` only above 128 items.
    ///
    /// # Arguments
    ///
    /// - `(i32, usize)` - Draw-order key and entity arena index.
    /// - `&mut [(i32, usize); 128]` - Inline stack-backed draw-order storage.
    /// - `&mut usize` - Active count inside `stack_order`.
    /// - `&mut Vec<(i32, usize)>` - Lazily allocated overflow vector.
    /// - `usize` - Expected upper bound used when reserving on first spill.
    #[inline]
    fn push_draw_order_item(
        item: (i32, usize),
        stack_order: &mut [(i32, usize); 128],
        stack_len: &mut usize,
        heap_order: &mut Vec<(i32, usize)>,
        hint_cap: usize,
    ) {
        if heap_order.is_empty() && *stack_len < stack_order.len() {
            stack_order[*stack_len] = item;
            *stack_len += 1;
        } else {
            if heap_order.is_empty() {
                heap_order.reserve(hint_cap.max(stack_order.len() + 1));
                heap_order.extend_from_slice(&stack_order[..*stack_len]);
            }
            heap_order.push(item);
        }
    }

    /// Renders all visible sprite entities in `world` through `camera`, sorted by `z_order` with frustum culling, hoisted camera shake, and zero heap allocation for `<= 128` visible entities.
    ///
    /// # Arguments
    ///
    /// - `&GameWorld` - Active ECS world.
    /// - `&Camera2D` - Active 2D world camera.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible entities drawn after frustum culling.
    pub fn render_world(&mut self, world: &GameWorld, camera: &Camera2D) -> usize {
        let box_size: Size = self.viewport_size();
        let vis: Rect = camera.visible_world_rect(box_size);
        let cam_params: (f32, f32, f32, f32, f32) = camera.projection_params(box_size);
        let records: &[EntityRecord] = world.get_entities().as_slice();
        let mut stack_order: [(i32, usize); 128] = [(0, 0); 128];
        let mut stack_len: usize = 0;
        let mut heap_order: Vec<(i32, usize)> = Vec::new();
        let mut prev_z: i32 = i32::MIN;
        let mut needs_sort: bool = false;
        let hint_cap: usize = world.get_live_count();
        for (idx, ent) in records.iter().enumerate() {
            if !ent.get_alive() {
                continue;
            }
            let Some(sp) = ent.sprite_component() else {
                continue;
            };
            if !sp.get_visible() || ent.world_bounds().intersect(vis).is_none() {
                continue;
            }
            let z: i32 = sp.get_z_order();
            if z < prev_z {
                needs_sort = true;
            }
            prev_z = z;
            Self::push_draw_order_item(
                (z, idx),
                &mut stack_order,
                &mut stack_len,
                &mut heap_order,
                hint_cap,
            );
        }
        let order_slice: &mut [(i32, usize)] = if heap_order.is_empty() {
            &mut stack_order[..stack_len]
        } else {
            heap_order.as_mut_slice()
        };
        if needs_sort {
            order_slice.sort_unstable();
        }
        let rendered: usize = order_slice.len();
        for &(_, idx) in order_slice.iter() {
            let ent: &EntityRecord = &records[idx];
            if let Some(sp) = ent.sprite_component() {
                self.draw_sprite_entity(sp, ent.get_transform(), cam_params);
            }
        }
        rendered
    }

    /// Renders all visible 2D entities in `world` using a pre-sampled `World2DSnapshot` with zero heap allocation for `<= 128` entities.
    ///
    /// # Arguments
    ///
    /// - `&GameWorld` - Authoritative ECS world providing sprite appearance metadata.
    /// - `&World2DSnapshot` - Pre-interpolated world snapshot.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible interpolated entities drawn.
    pub fn render_snapshot_world(
        &mut self,
        world: &GameWorld,
        snapshot: &World2DSnapshot,
    ) -> usize {
        let camera: Camera2D = snapshot.get_camera();
        let box_size: Size = self.viewport_size();
        let vis: Rect = camera.visible_world_rect(box_size);
        let cam_params: (f32, f32, f32, f32, f32) = camera.projection_params(box_size);
        let poses: &[EntityPose2D] = snapshot.get_entities().as_slice();
        let records: &[EntityRecord] = world.get_entities().as_slice();
        let mut stack_order: [(i32, usize); 128] = [(0, 0); 128];
        let mut stack_len: usize = 0;
        let mut heap_order: Vec<(i32, usize)> = Vec::new();
        let mut prev_z: i32 = i32::MIN;
        let mut needs_sort: bool = false;
        for (idx, pose) in poses.iter().enumerate() {
            if !pose.get_alive() {
                continue;
            }
            let Some(ent) = records.get(idx) else {
                continue;
            };
            if ent.get_id() != pose.get_id() {
                continue;
            }
            let Some(sp) = ent.sprite_component() else {
                continue;
            };
            if !sp.get_visible() {
                continue;
            }
            let transform_val: EntityTransform = pose.get_transform();
            let pos: Point = transform_val.get_position();
            let border_width: f32 =
                sp.get_size().get_width() * transform_val.get_scale().get_width();
            let bh: f32 = sp.get_size().get_height() * transform_val.get_scale().get_height();
            let bounds: Rect = Rect::new(
                pos.get_x() - border_width * 0.5,
                pos.get_y() - bh * 0.5,
                border_width,
                bh,
            );
            if bounds.intersect(vis).is_none() {
                continue;
            }
            let z: i32 = sp.get_z_order();
            if z < prev_z {
                needs_sort = true;
            }
            prev_z = z;
            Self::push_draw_order_item(
                (z, idx),
                &mut stack_order,
                &mut stack_len,
                &mut heap_order,
                poses.len(),
            );
        }
        let order_slice: &mut [(i32, usize)] = if heap_order.is_empty() {
            &mut stack_order[..stack_len]
        } else {
            heap_order.as_mut_slice()
        };
        if needs_sort {
            order_slice.sort_unstable();
        }
        let rendered: usize = order_slice.len();
        for &(_, idx) in order_slice.iter() {
            if let Some(sp) = records[idx].sprite_component() {
                self.draw_sprite_entity(sp, poses[idx].get_transform(), cam_params);
            }
        }
        rendered
    }

    /// Renders all visible 2D entities in `world` using discontinuity-safe render-time interpolation between `prev` and `curr` snapshots at `alpha`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&GameWorld` - Authoritative ECS world providing sprite appearance metadata.
    /// - `&World2DSnapshot` - Previous fixed-step immutable snapshot.
    /// - `&World2DSnapshot` - Current fixed-step immutable snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible interpolated entities drawn.
    pub fn render_interpolated_world(
        &mut self,
        world: &GameWorld,
        prev: &World2DSnapshot,
        curr: &World2DSnapshot,
        alpha: f32,
    ) -> usize {
        let interp: World2DSnapshot = prev.interpolate(curr, alpha);
        self.render_snapshot_world(world, &interp)
    }

    /// Renders all active pooled particles in `particles` through `camera` with frustum culling and lifetime interpolation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&ParticleSystem` - Active particle system.
    /// - `&Camera2D` - Active 2D world camera.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible particles rendered.
    pub fn render_particles(&mut self, particles: &ParticleSystem, camera: &Camera2D) -> usize {
        self.render_particles_interpolated(particles, camera, 1.0, 0.0)
    }

    /// Renders all active pooled particles in `particles` through `camera` with phase-locked sub-tick interpolation for uncapped refresh rates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&ParticleSystem` - Active particle system advanced at `fixed_dt`.
    /// - `&Camera2D` - Active 2D world camera.
    /// - `f32` - Normalized render interpolation alpha in `[0.0, 1.0]`.
    /// - `f32` - Fixed simulation timestep duration in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible particles rendered.
    pub fn render_particles_interpolated(
        &mut self,
        particles: &ParticleSystem,
        camera: &Camera2D,
        alpha: f32,
        fixed_dt: f32,
    ) -> usize {
        let item_count: usize = particles.get_active_count();
        if item_count == 0 {
            return 0;
        }
        let box_size: Size = self.viewport_size();
        let vis: Rect = camera.visible_world_rect(box_size);
        let vis_min_x: f32 = vis.get_x();
        let vis_min_y: f32 = vis.get_y();
        let vis_max_x: f32 = vis.right();
        let vis_max_y: f32 = vis.bottom();
        let (cam_x, cam_y, zoom, half_w, half_h): (f32, f32, f32, f32, f32) =
            camera.projection_params(box_size);
        let back_dt: f32 =
            (1.0 - safe_clamp_f32(alpha, 0.0, 1.0)) * safe_clamp_f32(fixed_dt, 0.0, 0.05);
        let eff_time: f32 = particles.sim_time - back_dt;
        let mut count: usize = 0;
        for item_index in 0..item_count {
            let eff_x: f32 = particles.pos_x[item_index] - particles.vel_x[item_index] * back_dt;
            let eff_y: f32 = particles.pos_y[item_index] - particles.vel_y[item_index] * back_dt;
            let s0: f32 = particles.start_size[item_index];
            let s1: f32 = particles.end_size[item_index];
            let max_r: f32 = s0.max(s1).max(0.0);
            if eff_x + max_r < vis_min_x
                || eff_x - max_r > vis_max_x
                || eff_y + max_r < vis_min_y
                || eff_y - max_r > vis_max_y
            {
                continue;
            }
            let life: f32 = particles.lifetime[item_index];
            let eff_age: f32 = (eff_time - (particles.expire_time[item_index] - life)).max(0.0);
            let blend_factor: f32 = (eff_age / life.max(0.001)).clamp(0.0, 1.0);
            let red_val: f32 = ((s0 + (s1 - s0) * blend_factor) * zoom).max(0.8);
            let col: Color = particles.start_color[item_index]
                .lerp(particles.end_color[item_index], blend_factor);
            if col.get_alpha() == 0 {
                continue;
            }
            let screen: Point = Point::new(
                (eff_x - cam_x) * zoom + half_w,
                (eff_y - cam_y) * zoom + half_h,
            );
            self.fill_circle(screen, red_val, col);
            count += 1;
        }
        count
    }

    /// Draws wireframe collider bounds for debugging physics shapes inside `world`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable render context.
    /// - `&GameWorld` - Active ECS world.
    /// - `&Camera2D` - Active 2D world camera.
    pub fn draw_debug_colliders(&mut self, world: &GameWorld, camera: &Camera2D) {
        let box_size: Size = self.viewport_size();
        let vis: Rect = camera.visible_world_rect(box_size);
        let (cam_x, cam_y, zoom, half_w, half_h): (f32, f32, f32, f32, f32) =
            camera.projection_params(box_size);
        for ent in world.get_entities().iter() {
            if !ent.get_alive() {
                continue;
            }
            let Some(col) = ent.collider_component() else {
                continue;
            };
            let bounds_rect: Rect = col.world_bounds(ent.get_transform().get_position());
            if bounds_rect.intersect(vis).is_none() {
                continue;
            }
            let tl_x: f32 = (bounds_rect.get_x() - cam_x) * zoom + half_w;
            let tl_y: f32 = (bounds_rect.get_y() - cam_y) * zoom + half_h;
            let color: Color = if col.get_is_trigger() {
                Color::rgba(250, 204, 21, 180)
            } else {
                Color::rgba(34, 197, 94, 180)
            };
            self.stroke_rect(
                Rect::new(
                    tl_x,
                    tl_y,
                    bounds_rect.get_width() * zoom,
                    bounds_rect.get_height() * zoom,
                ),
                1.0,
                color,
            );
        }
    }
}

/// Host construction, fixed-step execution, and scene mounting for `GameEngineHost`.
impl GameEngineHost {
    /// Creates a new `GameEngineHost` wrapping `scene` with a `fixed_dt` simulation cadence.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - User game scene implementing `GameScene`.
    /// - `f32` - Fixed physics timestep in seconds (e.g. `1.0 / 60.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed engine host.
    #[must_use]
    pub fn new<TextValue>(scene: TextValue, fixed_dt: f32) -> Self
    where
        TextValue: GameScene + 'static,
    {
        Self {
            clock: Rc::new(RefCell::new(FrameClock::new(fixed_dt, 8))),
            input: Rc::new(RefCell::new(InputState::new())),
            scene: Rc::new(RefCell::new(scene)),
            viewport_nodes: Rc::new(RefCell::new(Vec::new())),
            last_gpu_composite: Rc::new(RefCell::new(None)),
            paused: Rc::new(Cell::new(false)),
            resume_defer_policy: Rc::new(Cell::new(0)),
            pending_resume_defer: Rc::new(Cell::new(0)),
            last_step_deferred: Rc::new(Cell::new(false)),
        }
    }

    /// Configures how many simulation ticks are deferred after resuming from a frozen route so cached frames blit hitch-free.
    ///
    /// # Arguments
    ///
    /// - `Self` - Engine host instance.
    /// - `u8` - Number of deferred simulation frames on resume (`DEFAULT_DEFERRED_RESUME_FRAMES` recommended for page-embedded game viewports).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated engine host.
    #[must_use]
    pub fn with_resume_defer_frames(self, frames: u8) -> Self {
        self.set_resume_defer_frames(frames);
        self
    }

    /// Updates the route-resume simulation deferral frame count on this host.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `u8` - Number of deferred simulation frames armed upon unpausing.
    pub fn set_resume_defer_frames(&self, frames: u8) {
        self.get_resume_defer_policy().set(frames);
    }

    /// Returns the number of remaining deferred simulation frames armed by the latest route resume.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    ///
    /// # Returns
    ///
    /// - `u8` - Remaining deferred simulation frames.
    #[must_use]
    pub fn pending_resume_defer_frames(&self) -> u8 {
        self.get_pending_resume_defer().get()
    }

    /// Returns `true` while a route-resume deferral frame is either armed or was just consumed on the current frame's step pass.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when companion 3D viewports should reuse their cached frame instead of running a full software raster pass on frame 0.
    #[must_use]
    pub fn is_resume_defer_active(&self) -> bool {
        self.get_last_step_deferred().get() || self.get_pending_resume_defer().get() > 0
    }

    /// Suspends simulation stepping cleanly when an owning page is frozen or backgrounded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    pub fn freeze(&self) {
        self.set_paused(true);
    }

    /// Resumes a paused host cleanly by discarding stale latched input edges, resetting `FrameClock`, and arming configured resume deferral frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    pub fn resume_clean(&self) {
        if self.is_paused() {
            if let Ok(mut input) = self.get_input().try_borrow_mut() {
                *input = InputState::default();
            }
            self.set_paused(false);
        }
    }

    /// Consumes one armed resume-deferral frame if present, resetting `FrameClock` and marking viewports dirty for a zero-hitch cached blit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when this frame was deferred and simulation stepping should be skipped.
    fn consume_resume_defer_frame(&self) -> bool {
        let remaining: u8 = self.get_pending_resume_defer().get();
        if remaining == 0 {
            self.get_last_step_deferred().set(false);
            return false;
        }
        self.get_last_step_deferred().set(true);
        self.get_pending_resume_defer()
            .set(remaining.saturating_sub(1));
        if let Ok(mut clock) = self.get_clock().try_borrow_mut() {
            let _: &mut FrameClock = clock.set_accumulator_ns(0).set_accumulator(0.0);
        }
        self.mark_viewports_dirty();
        true
    }

    /// Returns the most recent `GpuCompositeDescriptor` submitted by `GameScene::render` during `mount_viewport` painting, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    ///
    /// # Returns
    ///
    /// - `Option<GpuCompositeDescriptor>` - Bound same-device GPU composite descriptor.
    #[must_use]
    pub fn last_gpu_composite(&self) -> Option<GpuCompositeDescriptor> {
        self.get_last_gpu_composite()
            .try_borrow()
            .ok()
            .and_then(|green_val: Ref<'_, Option<GpuCompositeDescriptor>>| *green_val)
    }

    /// Takes and clears the most recent `GpuCompositeDescriptor` submitted during `mount_viewport` painting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    ///
    /// # Returns
    ///
    /// - `Option<GpuCompositeDescriptor>` - Bound same-device GPU composite descriptor.
    #[must_use]
    pub fn take_last_gpu_composite(&self) -> Option<GpuCompositeDescriptor> {
        self.get_last_gpu_composite()
            .try_borrow_mut()
            .ok()
            .and_then(|mut green_val: RefMut<'_, Option<GpuCompositeDescriptor>>| green_val.take())
    }

    /// Pauses or resumes simulation stepping for this game engine host (driven by `Lifecycle::on_freeze`/`on_resume`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `bool` - `true` to pause simulation; `false` to resume.
    pub fn set_paused(&self, paused: bool) {
        let was_paused: bool = self.get_paused().replace(paused);
        if was_paused && !paused {
            self.get_pending_resume_defer()
                .set(self.get_resume_defer_policy().get());
            if let Ok(mut clock) = self.get_clock().try_borrow_mut() {
                let _: &mut FrameClock = clock.set_accumulator_ns(0).set_accumulator(0.0);
            }
        } else if paused {
            self.get_pending_resume_defer().set(0);
            self.get_last_step_deferred().set(false);
            if let Ok(mut input) = self.get_input().try_borrow_mut() {
                input.get_mut_buttons_down().clear();
                input.clear_virtual_stick();
            }
        }
    }

    /// Returns `true` when this game engine host is currently paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Pause state.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.get_paused().get()
    }

    /// Returns screen-space bounds of all mounted, currently visible viewports backed by this host.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `&SceneTree` - Active scene tree.
    ///
    /// # Returns
    ///
    /// - `Vec<Rect>` - Visible viewport rectangles (empty when paused or not on screen).
    #[must_use]
    pub fn active_viewport_bounds(&self, tree: &SceneTree) -> Vec<Rect> {
        let mut rects: Vec<Rect> = Vec::new();
        let _: bool = self.collect_active_viewport_bounds(tree, &mut rects);
        rects
    }

    /// Appends screen-space bounds of all currently mounted, visible game viewports into `out` without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `&SceneTree` - Active scene tree.
    /// - `&mut Vec<Rect>` - Reusable caller-owned output vector receiving visible viewport rectangles.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one active visible viewport rectangle was appended.
    pub fn collect_active_viewport_bounds(&self, tree: &SceneTree, out: &mut Vec<Rect>) -> bool {
        if self.is_paused() {
            return false;
        }
        let start_len: usize = out.len();
        if let Ok(mut nodes) = self.get_viewport_nodes().try_borrow_mut() {
            nodes.retain(|(_, id): &(SceneHandle, NodeId)| tree.get_node(*id).is_some());
            for (_, id) in nodes.iter() {
                if tree.is_node_visible(*id)
                    && let Some(bounds) = tree.node_screen_bounds(*id)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    out.push(bounds);
                }
            }
        }
        out.len() > start_len
    }

    /// Feeds a `WindowEvent` into the hosted game `InputState`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `&WindowEvent` - Event received from the OS window.
    pub fn ingest_event(&self, event: &WindowEvent) {
        if self.is_paused() {
            return;
        }
        if let Ok(mut input) = self.get_input().try_borrow_mut() {
            input.ingest(event);
        }
    }

    /// Advances the hosted game scene by `dt_ns` nanoseconds using integer-nanosecond fixed-timestep accumulation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `u64` - Elapsed wall nanoseconds since the previous tick.
    ///
    /// # Returns
    ///
    /// - `u32` - Number of fixed physics steps executed.
    pub fn step_ns(&self, dt_ns: u64) -> u32 {
        if self.is_paused() || self.consume_resume_defer_frame() {
            return 0;
        }
        let (steps, fixed_dt, dt_secs): (u32, f32, f32) = match self.get_clock().try_borrow_mut() {
            Ok(mut clock) => {
                let source_val: u32 = clock.tick_ns(dt_ns);
                (source_val, clock.get_fixed_dt(), clock.get_delta_secs())
            }
            Err(_) => (0, 1.0 / 60.0, ((dt_ns as f64) / 1_000_000_000.0) as f32),
        };
        self.dispatch_step_with_counts(steps, fixed_dt, dt_secs);
        self.mark_viewports_dirty();
        steps
    }

    /// Advances the hosted game scene by `present_dt_ns` nanoseconds decoupled from presentation cadence, returning exact step counts and render interpolation `alpha`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `u64` - Elapsed presentation nanoseconds since the previous present tick.
    ///
    /// # Returns
    ///
    /// - `SimPresentFrame` - Per-present step count, interpolation `alpha`, and substep clamp telemetry.
    pub fn step_decoupled_ns(&self, present_dt_ns: u64) -> SimPresentFrame {
        if self.is_paused() || self.consume_resume_defer_frame() {
            let alpha: f32 = self
                .get_clock()
                .try_borrow()
                .map(|char_item: Ref<'_, FrameClock>| char_item.get_alpha())
                .unwrap_or(0.0);
            let fixed_dt: f32 = self
                .get_clock()
                .try_borrow()
                .map(|color_item: Ref<'_, FrameClock>| color_item.get_fixed_dt())
                .unwrap_or(1.0 / 60.0);
            return SimPresentFrame::new(0, alpha, fixed_dt, 0.0, true, false);
        }
        let (steps, fixed_dt, dt_secs, alpha, hit_clamp): (u32, f32, f32, f32, bool) =
            match self.get_clock().try_borrow_mut() {
                Ok(mut clock) => {
                    let fixed_ns: u64 = clock.get_fixed_step_ns().max(CLOCK_MIN_FIXED_STEP_NS);
                    let max_sub: u32 = clock.get_max_substeps().max(1);
                    let pre_acc: u64 = clock.get_accumulator_ns();
                    let clamped_ns: u64 = present_dt_ns.min(CLOCK_MAX_FRAME_DT_NS);
                    let uncapped: u64 = pre_acc.saturating_add(clamped_ns) / fixed_ns;
                    let clamped: bool =
                        present_dt_ns > CLOCK_MAX_FRAME_DT_NS || uncapped > (max_sub as u64);
                    let source_val: u32 = clock.tick_ns(present_dt_ns);
                    (
                        source_val,
                        clock.get_fixed_dt(),
                        clock.get_delta_secs(),
                        clock.get_alpha(),
                        clamped,
                    )
                }
                Err(_) => (
                    0,
                    1.0 / 60.0,
                    ((present_dt_ns as f64) / CLOCK_NS_PER_SEC_F64) as f32,
                    0.0,
                    false,
                ),
            };
        self.dispatch_step_with_counts(steps, fixed_dt, dt_secs);
        self.mark_viewports_dirty();
        SimPresentFrame::new(steps, alpha, fixed_dt, dt_secs, steps == 0, hit_clamp)
    }

    /// Advances the hosted game scene by `dt_secs` using fixed-timestep accumulation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `f32` - Elapsed wall seconds since the previous tick.
    ///
    /// # Returns
    ///
    /// - `u32` - Number of fixed physics steps executed.
    pub fn step(&self, dt_secs: f32) -> u32 {
        if self.is_paused() || self.consume_resume_defer_frame() {
            return 0;
        }
        let (steps, fixed_dt): (u32, f32) = match self.get_clock().try_borrow_mut() {
            Ok(mut clock) => (clock.tick(dt_secs), clock.get_fixed_dt()),
            Err(_) => (0, 1.0 / 60.0),
        };
        self.dispatch_step_with_counts(steps, fixed_dt, dt_secs);
        self.mark_viewports_dirty();
        steps
    }

    /// Executes `steps` fixed updates and one variable update while skipping edge clearing when `steps == 0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `u32` - Number of fixed steps to execute.
    /// - `f32` - Fixed timestep duration in seconds.
    /// - `f32` - Variable frame delta in seconds.
    fn dispatch_step_with_counts(&self, steps: u32, fixed_dt: f32, dt_secs: f32) {
        let Self { scene, .. } = self;
        if let Ok(mut game) = scene.try_borrow_mut() {
            let input_copy: InputState = self
                .get_input()
                .try_borrow()
                .map(|red_val: Ref<'_, InputState>| *red_val)
                .unwrap_or_default();
            if steps == 0 {
                game.update(dt_secs, &input_copy);
            } else {
                game.fixed_update(fixed_dt, &input_copy);
                if let Ok(mut input_mut) = self.get_input().try_borrow_mut() {
                    input_mut.begin_frame();
                }
                let cleared: InputState = input_copy.without_edges();
                for _ in 1..steps {
                    game.fixed_update(fixed_dt, &cleared);
                }
                game.update(dt_secs, &cleared);
            }
        } else if steps > 0
            && let Ok(mut input) = self.get_input().try_borrow_mut()
        {
            input.begin_frame();
        }
    }

    /// Marks all mounted live visible game viewport nodes paint-dirty and prunes disposed `NodeId`s automatically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    pub fn mark_viewports_dirty(&self) {
        if let Ok(mut nodes) = self.get_viewport_nodes().try_borrow_mut() {
            nodes.retain(|(scene_handle, node_id): &(SceneHandle, NodeId)| {
                let (alive, visible): (bool, bool) = scene_handle.with_read(
                    |tree: &SceneTree| -> (bool, bool) {
                        let exists: bool = tree.get_node(*node_id).is_some();
                        let vis: bool = exists
                            && tree.is_node_visible(*node_id)
                            && tree.node_screen_bounds(*node_id).is_some_and(
                                |rect_bounds: Rect| {
                                    rect_bounds.get_width() > 0.0 && rect_bounds.get_height() > 0.0
                                },
                            );
                        (exists, vis)
                    },
                    (false, false),
                );
                if visible {
                    scene_handle.mark_dirty(*node_id, DIRTY_PAINT);
                }
                alive
            });
        }
    }

    /// Executes a `PacingDecision` from `FramePacingController`, advancing simulation strictly on VSync decisions using integer nanoseconds and never on deferred non-VSync triggers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `&PacingDecision` - Authoritative pacing decision for the current trigger.
    ///
    /// # Returns
    ///
    /// - `u32` - Number of fixed simulation steps executed (`0` when deferred, capped, or lifecycle-first-frame).
    pub fn step_paced(&self, decision: &PacingDecision) -> u32 {
        match decision.get_action() {
            PacingAction::StepAndRender => self.step_ns(decision.get_sim_dt_ns()),
            PacingAction::RenderWithoutSimAdvance => {
                self.mark_viewports_dirty();
                0
            }
            PacingAction::DeferToNextVsync
            | PacingAction::WaitInFlight
            | PacingAction::SkipUserCap => 0,
        }
    }

    /// Sets the virtual analog joystick vector `(dx, dy)` in `[-1.0, 1.0]` for mobile/tablet/gamepad play.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `f32` - Horizontal axis.
    /// - `f32` - Vertical axis.
    pub fn set_virtual_stick(&self, dx: f32, dy: f32) {
        if let Ok(mut input) = self.get_input().try_borrow_mut() {
            input.set_virtual_stick(dx, dy);
        }
    }

    /// Presses a virtual game key (ideal for holdable mobile touch D-pad buttons).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `KeyCode` - Virtual key code to hold down.
    pub fn press_key(&self, code: KeyCode) {
        self.ingest_event(&WindowEvent::KeyDown(
            WindowId::new(1),
            KeyEvent::new(code, Modifiers::default(), false),
        ));
    }

    /// Releases a previously pressed virtual game key.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `KeyCode` - Virtual key code to release.
    pub fn release_key(&self, code: KeyCode) {
        self.ingest_event(&WindowEvent::KeyUp(
            WindowId::new(1),
            KeyEvent::new(code, Modifiers::default(), false),
        ));
    }

    /// Mounts a live `Canvas` viewport into the active ambient `Context` backed by this `GameScene`.
    ///
    /// Supports multi-platform interaction automatically: keyboard/mouse on Desktop & Web plus
    /// direct drag-to-steer virtual analog joystick on touch/mobile/tablet screens.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Engine host reference.
    /// - `Style` - Layout and visual style of the game viewport.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted game viewport scene node.
    #[must_use]
    pub fn mount_viewport(&self, mut style: Style) -> NodeId {
        let Self {
            clock,
            scene,
            last_gpu_composite,
            ..
        } = self;
        let is_interactive: bool = style.get_paint().get_pointer_events() != PointerEvents::None;
        if is_interactive {
            let _: &mut PaintStyle = style.get_mut_paint().set_stop_scroll_propagation(true);
        }
        let clock_c: Rc<RefCell<FrameClock>> = clock.clone();
        let scene_c: Rc<RefCell<dyn GameScene>> = scene.clone();
        let gpu_out_c: Rc<RefCell<Option<GpuCompositeDescriptor>>> = last_gpu_composite.clone();
        let mut ctx: Context = current_context();
        let node: NodeId = ctx.canvas(
            style,
            move |bounds: Rect, display_list: &mut DisplayList| {
                let alpha: f32 = clock_c
                    .try_borrow()
                    .map(|char_item: Ref<'_, FrameClock>| char_item.get_alpha())
                    .unwrap_or(1.0);
                if let Ok(mut game) = scene_c.try_borrow_mut() {
                    let mut render_ctx: GameRenderContext<'_> =
                        GameRenderContext::new(bounds, display_list);
                    game.render(alpha, &mut render_ctx);
                    let gpu_target: Option<GpuCompositeDescriptor> =
                        render_ctx.take_gpu_composite_target();
                    if let Ok(mut slot) = gpu_out_c.try_borrow_mut() {
                        *slot = gpu_target;
                    }
                }
            },
        );
        if is_interactive {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(scene_node) = tree.get_node_mut(node) {
                        let _: &mut InteractionState =
                            scene_node.get_mut_interaction().set_focusable(true);
                    }
                },
                (),
            );
        }
        if let Ok(mut nodes) = self.get_viewport_nodes().try_borrow_mut() {
            nodes.retain(|(sh, nid): &(SceneHandle, NodeId)| {
                sh.with_read(|tree: &SceneTree| tree.get_node(*nid).is_some(), false)
            });
            nodes.push((ctx.get_scene().clone(), node));
        }
        let drag_origin: Rc<RefCell<Option<(Point, bool)>>> = Rc::new(RefCell::new(None));
        let origin_down: Rc<RefCell<Option<(Point, bool)>>> = drag_origin.clone();
        let origin_move: Rc<RefCell<Option<(Point, bool)>>> = drag_origin.clone();
        let origin_up: Rc<RefCell<Option<(Point, bool)>>> = drag_origin.clone();
        let origin_cancel: Rc<RefCell<Option<(Point, bool)>>> = drag_origin.clone();
        let origin_leave: Rc<RefCell<Option<(Point, bool)>>> = drag_origin;
        let scene_down: SceneHandle = ctx.get_scene().clone();
        let host_down: Self = self.clone();
        let host_move: Self = self.clone();
        let host_up: Self = self.clone();
        let host_cancel: Self = self.clone();
        let host_leave: Self = self.clone();
        ctx.on_pointer_down(node, move |ui_event: &Event| {
            if is_interactive {
                let focus_cbs: Vec<(EventHandler, Event)> = scene_down.with_write(
                    |tree: &mut SceneTree| tree.update_focus(Some(node)),
                    Vec::new(),
                );
                for (cb, ev) in focus_cbs.into_iter() {
                    if let Ok(mut handler_fn) = cb.try_borrow_mut() {
                        handler_fn(&ev);
                    }
                }
            }
            if let EventKind::PointerDown(sample_point) = ui_event.get_kind()
                && let Ok(mut guard) = origin_down.try_borrow_mut()
            {
                let track_button_release: bool = host_down
                    .get_input()
                    .try_borrow()
                    .is_ok_and(|inp: Ref<'_, InputState>| !inp.get_buttons_down().is_empty());
                *guard = Some((*sample_point, track_button_release));
            }
        });
        ctx.on_pointer_move(node, move |interaction_event: &Event| {
            if let EventKind::PointerMove(target_point) = interaction_event.get_kind() {
                let active_drag: Option<(Point, bool)> = origin_move
                    .try_borrow()
                    .ok()
                    .and_then(|guard: Ref<'_, Option<(Point, bool)>>| *guard);
                let Some((orig, track_button_release)) = active_drag else {
                    return;
                };
                let buttons_released: bool = host_move.is_paused()
                    || (track_button_release
                        && host_move.get_input().try_borrow().is_ok_and(
                            |inp: Ref<'_, InputState>| inp.get_buttons_down().is_empty(),
                        ));
                if buttons_released {
                    if let Ok(mut guard) = origin_move.try_borrow_mut() {
                        *guard = None;
                    }
                    host_move.set_virtual_stick(0.0, 0.0);
                    return;
                }
                let dx: f32 = ((target_point.get_x() - orig.get_x()) / 48.0).clamp(-1.0, 1.0);
                let dy: f32 = ((target_point.get_y() - orig.get_y()) / 48.0).clamp(-1.0, 1.0);
                host_move.set_virtual_stick(dx, dy);
            }
        });
        ctx.on_pointer_up(node, move |_: &Event| {
            if let Ok(mut guard) = origin_up.try_borrow_mut() {
                *guard = None;
            }
            host_up.set_virtual_stick(0.0, 0.0);
        });
        ctx.on_pointer_cancel(node, move |_: &Event| {
            if let Ok(mut guard) = origin_cancel.try_borrow_mut() {
                *guard = None;
            }
            host_cancel.set_virtual_stick(0.0, 0.0);
        });
        ctx.on_pointer_leave(node, move |_: &Event| {
            if let Ok(mut guard) = origin_leave.try_borrow_mut() {
                *guard = None;
            }
            host_leave.set_virtual_stick(0.0, 0.0);
        });
        node
    }
}

/// Static associated API wrappers on `GameRenderContext`.
impl GameRenderContext<'_> {
    /// Pops a recycled `Box<GpuWorld3dScenePass>` (preserving its `instances` and `draw_batches` capacities) or allocates a fresh default pass on first frame.
    ///
    /// # Returns
    ///
    /// - `Box<GpuWorld3dScenePass>` - Ready 3D scene pass container for zero-allocation population.
    #[must_use]
    pub fn take_recycled_world3d_scene_pass() -> Box<GpuWorld3dScenePass> {
        take_recycled_world3d_scene_pass()
    }

    /// Pops a recycled `Box<GpuPbrScenePass>` (preserving its vector capacities) or allocates a fresh default pass on first frame.
    ///
    /// # Returns
    ///
    /// - `Box<GpuPbrScenePass>` - Ready PBR 3D scene pass container for zero-allocation population.
    #[must_use]
    pub fn take_recycled_pbr_scene_pass() -> Box<GpuPbrScenePass> {
        take_recycled_pbr_scene_pass()
    }
}
