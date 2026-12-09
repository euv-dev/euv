use super::*;

fn sample_rgba(framebuffer: &Framebuffer, pos_x: u32, pos_y: u32) -> [u8; 4] {
    framebuffer
        .get_pixel(pos_x, pos_y)
        .map(|pixel_color: Color| pixel_color.to_rgba_bytes())
        .unwrap_or([0, 0, 0, 0])
}

fn build_scrolled_blur_under_navbar_display_list(scroll_clip_top: f32) -> DisplayList {
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(320.0, 240.0), 1.0);
    display_list.push(DrawCommand::Clear(Color::rgb(245, 247, 250)));
    display_list.push(DrawCommand::PushClip(Rect::new(
        0.0,
        scroll_clip_top,
        320.0,
        240.0 - scroll_clip_top,
    )));
    for stripe_index in 0u32..16u32 {
        let stripe_x: f32 = (stripe_index * 20) as f32;
        let stripe_color: Color = if stripe_index % 2 == 0 {
            Color::rgb(240, 40, 40)
        } else {
            Color::rgb(30, 120, 245)
        };
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(stripe_x, 0.0, 20.0, 240.0),
            color: stripe_color,
            radius: CornerRadius::default(),
            border: Border::default(),
        });
    }
    display_list.push(DrawCommand::BackdropBlur {
        rect: Rect::new(40.0, 20.0, 240.0, 120.0),
        radius: CornerRadius::all(12.0),
        blur_radius: 18.0,
    });
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(40.0, 20.0, 240.0, 120.0),
        color: Color::rgba(255, 255, 255, 96),
        radius: CornerRadius::all(12.0),
        border: Border::new(1.0, Color::rgba(148, 163, 184, 180)),
    });
    display_list.push(DrawCommand::PopClip);
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 320.0, 60.0),
        color: Color::rgb(18, 24, 38),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(60.0, 16.0, 200.0, 28.0),
        color: Color::rgb(250, 204, 21),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    display_list
}

#[test]
fn backdrop_blur_stays_strictly_below_higher_z_navbar_and_clips_to_scrollview() {
    let display_list: DisplayList = build_scrolled_blur_under_navbar_display_list(60.0);
    let mut software_renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 240, RenderConfig::software());
    let (_, _): (usize, usize) = software_renderer.render(&display_list, DamageRegion::full());
    let framebuffer: &Framebuffer = software_renderer.get_framebuffer();
    for pixel_y in 2u32..14u32 {
        for pixel_x in 50u32..270u32 {
            let pixel_rgba: [u8; 4] = sample_rgba(framebuffer, pixel_x, pixel_y);
            assert_eq!(pixel_rgba, [18, 24, 38, 255]);
        }
    }
    for pixel_y in 18u32..42u32 {
        for pixel_x in 64u32..256u32 {
            let pixel_rgba: [u8; 4] = sample_rgba(framebuffer, pixel_x, pixel_y);
            assert_eq!(pixel_rgba, [250, 204, 21, 255]);
        }
    }
    let mut saw_blended_blur: bool = false;
    for pixel_x in 60u32..260u32 {
        let pixel_rgba: [u8; 4] = sample_rgba(framebuffer, pixel_x, 100);
        if pixel_rgba[0] > 70 && pixel_rgba[0] < 235 && pixel_rgba[2] > 70 && pixel_rgba[2] < 235 {
            saw_blended_blur = true;
        }
    }
    assert!(saw_blended_blur);
    let near_seam_pixel: [u8; 4] = sample_rgba(framebuffer, 150, 62);
    assert!(near_seam_pixel[0] > 80 || near_seam_pixel[2] > 80);
    let mut hardware_renderer: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        320,
        240,
        RenderConfig::hardware(),
        false,
    );
    let (_, _): (usize, usize) = hardware_renderer
        .render(&display_list, DamageRegion::full())
        .expect("hardware render must succeed");
    let hardware_batches: &[GpuBatch] = hardware_renderer.active_batches_slice();
    let blur_batch_index: usize = hardware_batches
        .iter()
        .position(|batch_item: &GpuBatch| {
            batch_item
                .get_primitives()
                .iter()
                .any(|prim_item: &GpuPrimitiveInstance| {
                    prim_item.prim_kind() == PrimKind::BackdropBlur
                })
        })
        .expect("hardware renderer must emit isolated BackdropBlur batch");
    let navbar_batch_index: usize = hardware_batches
        .iter()
        .rposition(|batch_item: &GpuBatch| {
            batch_item
                .get_primitives()
                .iter()
                .any(|prim_item: &GpuPrimitiveInstance| {
                    prim_item.get_rect()[1] <= 16.0
                        && prim_item.get_rect()[3] <= 60.0
                        && prim_item.prim_kind() == PrimKind::RoundedRect
                })
        })
        .expect("hardware renderer must emit navbar batch");
    assert!(blur_batch_index < navbar_batch_index);
    let blur_batch: &GpuBatch = &hardware_batches[blur_batch_index];
    assert_eq!(blur_batch.get_primitives().len(), 1);
    assert!((blur_batch.get_scissor().get_y() - 60.0).abs() < 0.5);
    assert!(hardware_batches[navbar_batch_index].get_layer_id() > blur_batch.get_layer_id());
    let blur_primitive: GpuPrimitiveInstance = blur_batch.get_primitives()[0];
    let uv_top_down: [f32; 4] =
        blur_primitive.backdrop_blur_clip_uv((320.0, 240.0), [0.0, 0.0], false);
    assert!((uv_top_down[1] - 0.25).abs() < 0.01);
    assert!((uv_top_down[3] - 1.0).abs() < 0.01);
    let uv_gl: [f32; 4] = blur_primitive.backdrop_blur_clip_uv((320.0, 240.0), [0.0, 0.0], true);
    assert!((uv_gl[1] - 0.0).abs() < 0.01);
    assert!((uv_gl[3] - 0.75).abs() < 0.01);
    let mut hybrid_renderer: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Metal, 320, 240, RenderConfig::hybrid());
    let (_, _): (usize, usize) = hybrid_renderer
        .render(&display_list, DamageRegion::full())
        .expect("hybrid render must succeed");
    let hybrid_batches: &[GpuBatch] = hybrid_renderer.get_last_batches().as_slice();
    let hybrid_blur_index: usize = hybrid_batches
        .iter()
        .position(|batch_item: &GpuBatch| {
            batch_item
                .get_primitives()
                .iter()
                .any(|prim_item: &GpuPrimitiveInstance| {
                    prim_item.prim_kind() == PrimKind::ImageTexture && prim_item.texture_slot() == 2
                })
        })
        .expect("hybrid renderer must emit in-order blur tile batch");
    let hybrid_navbar_index: usize = hybrid_batches
        .iter()
        .rposition(|batch_item: &GpuBatch| {
            batch_item
                .get_primitives()
                .iter()
                .any(|prim_item: &GpuPrimitiveInstance| {
                    prim_item.prim_kind() == PrimKind::RoundedRect
                        && prim_item.get_rect()[1] <= 16.0
                        && prim_item.get_rect()[3] <= 60.0
                })
        })
        .expect("hybrid renderer must emit navbar batch after blur tile");
    assert!(hybrid_blur_index < hybrid_navbar_index);
    assert!((hybrid_batches[hybrid_blur_index].get_scissor().get_y() - 60.0).abs() < 0.5);
    assert!(
        hybrid_batches[hybrid_navbar_index].get_layer_id()
            > hybrid_batches[hybrid_blur_index].get_layer_id()
    );
    let mut glyph_atlas: GlyphAtlas = GlyphAtlas::default();
    let direct_batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&display_list, Some(&mut glyph_atlas), None, 0);
    let direct_blur_range_index: usize = direct_batch
        .get_draw_ranges()
        .iter()
        .position(|range_item: &DirectGpuBatchRange| {
            let start: usize = range_item.get_base_instance() as usize;
            let end: usize = start.saturating_add(range_item.get_instance_count() as usize);
            direct_batch.get_primitives()[start..end].iter().any(
                |prim_item: &GpuPrimitiveInstance| prim_item.prim_kind() == PrimKind::BackdropBlur,
            )
        })
        .expect("direct GPU batch compiler must emit in-order BackdropBlur range");
    let direct_navbar_range_index: usize = direct_batch
        .get_draw_ranges()
        .iter()
        .rposition(|range_item: &DirectGpuBatchRange| {
            let start: usize = range_item.get_base_instance() as usize;
            let end: usize = start.saturating_add(range_item.get_instance_count() as usize);
            direct_batch.get_primitives()[start..end].iter().any(
                |prim_item: &GpuPrimitiveInstance| {
                    prim_item.prim_kind() == PrimKind::RoundedRect
                        && prim_item.get_rect()[1] <= 16.0
                        && prim_item.get_rect()[3] <= 60.0
                },
            )
        })
        .expect("direct GPU batch compiler must emit navbar range after blur");
    assert!(direct_blur_range_index < direct_navbar_range_index);
    assert_eq!(direct_batch.get_backdrop_blurs().len(), 1);
    assert!(
        direct_batch.get_backdrop_blurs()[0]
            .get_input_bounds()
            .get_y()
            >= 60.0
    );
}

#[test]
fn overlapping_floating_navbar_above_unclipped_backdrop_blur_stays_pixel_exact() {
    let display_list: DisplayList = build_scrolled_blur_under_navbar_display_list(0.0);
    let mut software_renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 240, RenderConfig::software());
    let (_, _): (usize, usize) = software_renderer.render(&display_list, DamageRegion::full());
    let framebuffer: &Framebuffer = software_renderer.get_framebuffer();
    for pixel_y in 2u32..14u32 {
        for pixel_x in 50u32..270u32 {
            assert_eq!(
                sample_rgba(framebuffer, pixel_x, pixel_y),
                [18, 24, 38, 255]
            );
        }
    }
    for pixel_y in 18u32..42u32 {
        for pixel_x in 64u32..256u32 {
            assert_eq!(
                sample_rgba(framebuffer, pixel_x, pixel_y),
                [250, 204, 21, 255]
            );
        }
    }
    let mut saw_blurred_below_navbar: bool = false;
    for pixel_x in 60u32..260u32 {
        let pixel_rgba: [u8; 4] = sample_rgba(framebuffer, pixel_x, 100);
        if pixel_rgba[0] > 70 && pixel_rgba[0] < 235 && pixel_rgba[2] > 70 && pixel_rgba[2] < 235 {
            saw_blurred_below_navbar = true;
        }
    }
    assert!(saw_blurred_below_navbar);
    let mut hybrid_renderer: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Metal, 320, 240, RenderConfig::hybrid());
    let (_, _): (usize, usize) = hybrid_renderer
        .render(&display_list, DamageRegion::full())
        .expect("hybrid render must succeed");
    let hybrid_framebuffer: &Framebuffer = hybrid_renderer.get_software().get_framebuffer();
    let blur_tile_pixel: [u8; 4] = sample_rgba(hybrid_framebuffer, 150, 30);
    assert_ne!(blur_tile_pixel, [250, 204, 21, 255]);
    assert_ne!(blur_tile_pixel, [18, 24, 38, 255]);
}

#[test]
fn all_four_gpu_blur_shaders_enforce_clip_uv_and_opaque_copy_mode() {
    assert_eq!(size_of::<GpuBlurUniforms>(), GPU_BLUR_UNIFORMS_BYTES);
    assert_eq!(GPU_BLUR_UNIFORMS_BYTES, 32);
    assert!(WGSL_BACKDROP_BLUR_SHADER.contains("clip_uv"));
    assert!(WGSL_BACKDROP_BLUR_SHADER.contains("pass_mode == 2u"));
    assert!(MSL_BACKDROP_BLUR_SHADER.contains("clip_uv"));
    assert!(MSL_BACKDROP_BLUR_SHADER.contains("pass_mode == 2u"));
    assert!(GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER.contains("u_clip_uv"));
    assert!(GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER.contains("u_blur_pass_mode == 2"));
    assert!(HLSL_BACKDROP_BLUR_SHADER.contains("clip_uv"));
    assert!(HLSL_BACKDROP_BLUR_SHADER.contains("pass_mode == 2u"));
}

#[test]
fn canvas_node_architectural_clip_barrier_blocks_overflow_and_unbalanced_clips() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default();
    root_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(320.0))
        .set_height(Length::Number(200.0));
    root_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(255, 255, 255)));
    tree.set_style(root, root_style);
    let mut canvas_style: Style = Style::default();
    canvas_style
        .get_mut_layout()
        .set_width(Length::Number(320.0))
        .set_height(Length::Number(80.0));
    let canvas_id: NodeId = tree.create_node(
        NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
        canvas_style,
    );
    if let Some(canvas_node) = tree.get_node_mut(canvas_id) {
        let _: &mut SceneNode = canvas_node.set_canvas_painter(Some(Rc::new(RefCell::new(
            |bounds: Rect, display_list: &mut DisplayList| {
                display_list.push(DrawCommand::PopClip);
                display_list.push(DrawCommand::PopClip);
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        bounds.get_x(),
                        bounds.get_y(),
                        bounds.get_width(),
                        bounds.get_height() + 120.0,
                    ),
                    color: Color::rgb(220, 38, 38),
                    radius: CornerRadius::default(),
                    border: Border::default(),
                });
                display_list.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 4.0, 4.0)));
            },
        ))));
    }
    let mut label_style: Style = Style::default();
    label_style
        .get_mut_layout()
        .set_width(Length::Number(320.0))
        .set_height(Length::Number(80.0));
    label_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(240, 253, 244)));
    label_style
        .get_mut_text()
        .set_font_size(16.0)
        .set_color(Color::rgb(15, 23, 42));
    let label_id: NodeId = tree.create_node(
        NodeKind::Text("Protected Sibling Label".to_string()),
        label_style,
    );
    tree.append_child(root, canvas_id);
    tree.append_child(root, label_id);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    layout_engine.compute(&mut tree, Size::new(320.0, 200.0));
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(320.0, 200.0), 1.0);
    PaintPass::build(
        &tree,
        Size::new(320.0, 200.0),
        1.0,
        Color::rgb(255, 255, 255),
        &mut display_list,
    );
    let mut clip_depth: i32 = 0;
    for command in display_list.get_commands().iter() {
        match command {
            DrawCommand::PushClip(_) | DrawCommand::PushRoundedClip { .. } => {
                clip_depth += 1;
            }
            DrawCommand::PopClip => {
                clip_depth -= 1;
                assert!(clip_depth >= 0);
            }
            _ => {}
        }
    }
    assert_eq!(clip_depth, 0);
    let mut software_renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 200, RenderConfig::software());
    let (_, _): (usize, usize) = software_renderer.render(&display_list, DamageRegion::full());
    let framebuffer: &Framebuffer = software_renderer.get_framebuffer();
    assert_eq!(sample_rgba(framebuffer, 160, 40), [220, 38, 38, 255]);
    assert_eq!(sample_rgba(framebuffer, 280, 120), [240, 253, 244, 255]);
    let mut saw_dark_text_pixel: bool = false;
    for pixel_y in 80u32..160u32 {
        for pixel_x in 0u32..240u32 {
            let pixel_rgba: [u8; 4] = sample_rgba(framebuffer, pixel_x, pixel_y);
            assert_ne!(pixel_rgba, [220, 38, 38, 255]);
            if pixel_rgba[0] < 180 && pixel_rgba[1] < 180 && pixel_rgba[2] < 180 {
                saw_dark_text_pixel = true;
            }
        }
    }
    assert!(saw_dark_text_pixel);
}
