use super::*;

#[test]
fn software_renderer_preallocates_portal_backdrop_with_framebuffer() {
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(8, 8, RenderConfig::software());
    let resized: bool = renderer.resize_framebuffer_and_invalidate(16, 16);
    assert!(resized);
    assert_eq!(renderer.get_base_cache_pixels().len(), 16 * 16 * 4);
}

#[test]
fn effect_damage_without_backdrop_blur_keeps_dirty_rect_semantics() {
    let tree: SceneTree = SceneTree::default();
    let mut dirty: DirtyRectSet = DirtyRectSet::default();
    dirty.add_rect(Rect::new(4.0, 4.0, 8.0, 8.0));
    let portals: [PortalBackdropRegion; 1] = [PortalBackdropRegion::new(
        Rect::new(0.0, 0.0, 16.0, 16.0),
        0.0,
        false,
    )];
    let report: EffectDamageReport =
        tree.effect_dependency_damage(&mut dirty, &portals, 32, 32, 1.0, 0.75);
    assert_eq!(report.get_expanded_regions(), 1);
    assert_eq!(report.get_skipped_regions(), 0);
    assert!(!report.get_escalated_full_frame());
    assert!(!dirty.is_empty());
}
