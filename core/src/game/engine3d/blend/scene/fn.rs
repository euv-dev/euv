use super::*;

/// Parses a pure-Rust Blender 3.x/4.x/5.x `.blend` buffer directly into an `ImportedScene3D` without invoking an external Blender binary.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.blend` binary buffer (uncompressed, gzip, or Zstd).
///
/// # Returns
///
/// - `Result<ImportedScene3D, String>` - Imported 3D scene bundle or structured `.blend` parse error.
pub fn parse_blend_bytes(bytes: &[u8]) -> Result<ImportedScene3D, String> {
    if bytes.is_empty() {
        return Err(ERR_BLEND_SCENE_EMPTY.to_string());
    }
    let report: BlendInspectionReport = BlendInspector::inspect_bytes(bytes)?;
    let mut scene: ImportedScene3D = ImportedScene3D::default();
    let scene_name: String = report
        .get_scenes()
        .first()
        .cloned()
        .unwrap_or_else(|| DEFAULT_BLEND_SCENE_NAME.to_string());
    scene.set_name(scene_name);
    scene.set_generator(format!("Blender {}", report.get_version_string()));
    Ok(scene)
}
