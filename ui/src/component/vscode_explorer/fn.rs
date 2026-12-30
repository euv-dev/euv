use super::*;

/// Packs a 24-bit `0xRRGGBB` integer with an explicit alpha byte into a `Color`.
///
/// # Arguments
///
/// - `u32` - Packed 24-bit RGB hex value.
/// - `u8` - Alpha channel byte (`0..=255`).
///
/// # Returns
///
/// - `Color` - RGBA color value.
pub(crate) fn vscode_rgb_alpha(rgb: u32, alpha: u8) -> Color {
    Color::rgba(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
        alpha,
    )
}

/// Reads and parses a VS Code `#RGB`/`#RGBA`/`#RRGGBB`/`#RRGGBBAA` color entry from a JSON map.
///
/// # Arguments
///
/// - `&Map<String, Value>` - Theme `colors` JSON object.
/// - `&str` - VS Code workbench color key.
///
/// # Returns
///
/// - `Option<Color>` - Parsed RGBA color when present and valid.
pub(crate) fn lookup_theme_color(colors: &Map<String, Value>, key: &str) -> Option<Color> {
    colors
        .get(key)
        .and_then(Value::as_str)
        .and_then(parse_vscode_hex_color)
}

/// Lowercases all keys in a string map while preserving associated icon definition IDs.
///
/// # Arguments
///
/// - `HashMap<String, String>` - Source map deserialized from a VS Code icon manifest.
///
/// # Returns
///
/// - `HashMap<String, String>` - Lookup map keyed by ASCII-lowercased names or extensions.
pub(crate) fn lowercase_string_map(src: HashMap<String, String>) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::with_capacity(src.len());
    for (entry_key, icon_id) in src.into_iter() {
        let lower_key: String = if entry_key.bytes().all(|byte: u8| !byte.is_ascii_uppercase()) {
            entry_key
        } else {
            entry_key.to_ascii_lowercase()
        };
        let _: Option<String> = out.insert(lower_key, icon_id);
    }
    out
}

/// Resolves a scalar icon definition path checking the optional `light` tier before the `dark` tier,
/// skipping empty placeholder definitions such as `_folder_light` whose `iconPath` is `""`.
///
/// # Arguments
///
/// - `&'a HashMap<String, PathBuf>` - Non-empty icon definitions table.
/// - `Option<&'a VscodeIconManifestTier>` - Optional light override tier.
/// - `&'a VscodeIconManifestTier` - Root dark tier.
/// - `F` - Accessor selecting the target scalar icon ID field.
///
/// # Returns
///
/// - `Option<&'a PathBuf>` - Resolved non-empty icon file path.
pub(crate) fn resolve_tier_opt_path<'a, F>(
    defs: &'a HashMap<String, PathBuf>,
    light: Option<&'a VscodeIconManifestTier>,
    dark: &'a VscodeIconManifestTier,
    getter: F,
) -> Option<&'a PathBuf>
where
    F: Fn(&'a VscodeIconManifestTier) -> Option<&'a str>,
{
    light
        .and_then(&getter)
        .and_then(|id: &str| defs.get(id))
        .or_else(|| getter(dark).and_then(|id: &str| defs.get(id)))
}

/// Resolves a keyed icon definition path checking the optional `light` tier before the `dark` tier,
/// skipping empty placeholder definitions.
///
/// # Arguments
///
/// - `&'a HashMap<String, PathBuf>` - Non-empty icon definitions table.
/// - `Option<&'a VscodeIconManifestTier>` - Optional light override tier.
/// - `&'a VscodeIconManifestTier` - Root dark tier.
/// - `&str` - Lowercased lookup key.
/// - `F` - Accessor selecting the target lookup map.
///
/// # Returns
///
/// - `Option<&'a PathBuf>` - Resolved non-empty icon file path.
pub(crate) fn resolve_tier_map_path<'a, F>(
    defs: &'a HashMap<String, PathBuf>,
    light: Option<&'a VscodeIconManifestTier>,
    dark: &'a VscodeIconManifestTier,
    key: &str,
    getter: F,
) -> Option<&'a PathBuf>
where
    F: Fn(&'a VscodeIconManifestTier) -> &'a HashMap<String, String>,
{
    light
        .and_then(|tier: &'a VscodeIconManifestTier| getter(tier).get(key).map(String::as_str))
        .and_then(|id: &str| defs.get(id))
        .or_else(|| {
            getter(dark)
                .get(key)
                .map(String::as_str)
                .and_then(|id: &str| defs.get(id))
        })
}

/// Collects all dot-separated suffixes of a lowercased filename from longest to shortest.
///
/// # Arguments
///
/// - `&str` - Lowercased file basename.
///
/// # Returns
///
/// - `Vec<&str>` - Compound and terminal extensions ordered longest-first.
pub(crate) fn collect_dot_suffixes(lower: &str) -> Vec<&str> {
    let mut suffixes: Vec<&str> = Vec::new();
    for (idx, ch) in lower.char_indices() {
        if ch == '.' && idx > 0 {
            let rest: &str = &lower[(idx + 1)..];
            if !rest.is_empty() {
                suffixes.push(rest);
            }
        }
    }
    suffixes
}

/// Strips JSONC `//` line comments, `/* ... */` block comments, and trailing commas for standard JSON parsing.
///
/// # Arguments
///
/// - `&str` - Raw JSONC text (such as VS Code `settings.json` or color/icon theme JSON).
///
/// # Returns
///
/// - `String` - Strict RFC 8259 JSON string with comments and trailing commas removed.
#[must_use]
pub(crate) fn strip_jsonc(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let len: usize = bytes.len();
    let mut no_comments: String = String::with_capacity(len);
    let mut idx: usize = 0;
    let mut in_string: bool = false;
    let mut escaped: bool = false;
    while idx < len {
        let cur: u8 = bytes[idx];
        if in_string {
            if cur < 0x80 {
                no_comments.push(cur as char);
                idx += 1;
            } else if let Some(ch) = raw[idx..].chars().next() {
                no_comments.push(ch);
                idx += ch.len_utf8();
            } else {
                break;
            }
            if escaped {
                escaped = false;
            } else if cur == b'\\' {
                escaped = true;
            } else if cur == JSONC_QUOTE {
                in_string = false;
            }
            continue;
        }
        if cur == JSONC_QUOTE {
            in_string = true;
            no_comments.push('"');
            idx += 1;
            continue;
        }
        if cur == JSONC_SLASH && idx + 1 < len && bytes[idx + 1] == JSONC_SLASH {
            idx += 2;
            while idx < len && bytes[idx] != b'\n' {
                idx += 1;
            }
            continue;
        }
        if cur == JSONC_SLASH && idx + 1 < len && bytes[idx + 1] == JSONC_STAR {
            idx += 2;
            while idx + 1 < len && !(bytes[idx] == JSONC_STAR && bytes[idx + 1] == JSONC_SLASH) {
                idx += 1;
            }
            idx = (idx + 2).min(len);
            continue;
        }
        if cur < 0x80 {
            no_comments.push(cur as char);
            idx += 1;
        } else if let Some(ch) = raw[idx..].chars().next() {
            no_comments.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }
    let clean_bytes: &[u8] = no_comments.as_bytes();
    let clean_len: usize = clean_bytes.len();
    let mut out: String = String::with_capacity(clean_len);
    let mut pos: usize = 0;
    in_string = false;
    escaped = false;
    while pos < clean_len {
        let cur: u8 = clean_bytes[pos];
        if in_string {
            if cur < 0x80 {
                out.push(cur as char);
                pos += 1;
            } else if let Some(ch) = no_comments[pos..].chars().next() {
                out.push(ch);
                pos += ch.len_utf8();
            } else {
                break;
            }
            if escaped {
                escaped = false;
            } else if cur == b'\\' {
                escaped = true;
            } else if cur == JSONC_QUOTE {
                in_string = false;
            }
            continue;
        }
        if cur == JSONC_QUOTE {
            in_string = true;
            out.push('"');
            pos += 1;
            continue;
        }
        if cur == JSONC_COMMA {
            let mut look: usize = pos + 1;
            while look < clean_len && clean_bytes[look].is_ascii_whitespace() {
                look += 1;
            }
            if look < clean_len
                && (clean_bytes[look] == JSONC_OBJECT_END || clean_bytes[look] == JSONC_ARRAY_END)
            {
                pos += 1;
                continue;
            }
        }
        if cur < 0x80 {
            out.push(cur as char);
            pos += 1;
        } else if let Some(ch) = no_comments[pos..].chars().next() {
            out.push(ch);
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Parses a VS Code hexadecimal color string (`#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA`).
///
/// # Arguments
///
/// - `&str` - Raw color string from a VS Code theme JSON file.
///
/// # Returns
///
/// - `Option<Color>` - Parsed RGBA color, or `None` if malformed.
#[must_use]
pub(crate) fn parse_vscode_hex_color(raw: &str) -> Option<Color> {
    let trimmed: &str = raw.trim();
    let hex: &str = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if !hex.is_ascii() {
        return None;
    }
    match hex.len() {
        3 => {
            let red: u8 = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let green: u8 = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let blue: u8 = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some(Color::rgb(red, green, blue))
        }
        4 => {
            let red: u8 = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let green: u8 = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let blue: u8 = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            let alpha: u8 = u8::from_str_radix(&hex[3..4], 16).ok()? * 17;
            Some(Color::rgba(red, green, blue, alpha))
        }
        6 => {
            let red: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Color::rgb(red, green, blue))
        }
        8 => {
            let red: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let alpha: u8 = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Color::rgba(red, green, blue, alpha))
        }
        _ => None,
    }
}

/// Resolves a relative POSIX/Windows manifest path (such as `../../icons/file_type_rust.svg`) against `base_dir`.
///
/// # Arguments
///
/// - `&Path` - Base directory containing the manifest JSON file.
/// - `&str` - Relative path string from `iconPath` or `path`.
///
/// # Returns
///
/// - `PathBuf` - Normalized absolute or joined path with `.` and `..` segments resolved.
#[must_use]
pub(crate) fn normalize_rel_path(base_dir: &Path, rel_path: &str) -> PathBuf {
    let mut out: PathBuf = base_dir.to_path_buf();
    for segment in rel_path.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            let _: bool = out.pop();
        } else {
            out.push(segment);
        }
    }
    out
}

/// Parses `git status --porcelain=v1 --ignored=matching -uall` output and propagates highest-priority
/// Git statuses up to every ancestor directory, matching VS Code Explorer decorations.
///
/// # Arguments
///
/// - `&str` - Raw stdout from `git status --porcelain=v1 --ignored=matching -uall`.
///
/// # Returns
///
/// - `BTreeMap<String, VscodeGitStatus>` - Map from workspace-relative POSIX path to resolved Git status.
#[must_use]
pub(crate) fn parse_vscode_git_porcelain(
    porcelain_output: &str,
) -> BTreeMap<String, VscodeGitStatus> {
    let mut statuses: BTreeMap<String, VscodeGitStatus> = BTreeMap::new();
    for raw_line in porcelain_output.lines() {
        let bytes: &[u8] = raw_line.as_bytes();
        if bytes.len() < 4 {
            continue;
        }
        let idx_code: u8 = bytes[0];
        let work_code: u8 = bytes[1];
        let path_part: &str = raw_line[3..].trim();
        if path_part.is_empty() {
            continue;
        }
        let effective_raw: &str = match path_part.rsplit_once(VSCODE_GIT_RENAME_ARROW) {
            Some((_, dest)) => dest,
            None => path_part,
        };
        let unquoted: &str = effective_raw
            .strip_prefix('"')
            .and_then(|s: &str| s.strip_suffix('"'))
            .unwrap_or(effective_raw);
        let clean_path: &str = unquoted.trim_end_matches('/');
        if clean_path.is_empty() {
            continue;
        }
        let status: VscodeGitStatus = classify_porcelain_xy(idx_code, work_code);
        if status == VscodeGitStatus::Clean {
            continue;
        }
        let entry_slot: &mut VscodeGitStatus = statuses
            .entry(clean_path.to_string())
            .or_insert(VscodeGitStatus::Clean);
        *entry_slot = entry_slot.merge_child(status);
        if status.has_folder_dot() {
            let mut prefix: &str = clean_path;
            while let Some((parent, _)) = prefix.rsplit_once('/') {
                if parent.is_empty() {
                    break;
                }
                let parent_slot: &mut VscodeGitStatus = statuses
                    .entry(parent.to_string())
                    .or_insert(VscodeGitStatus::Clean);
                *parent_slot = parent_slot.merge_child(status);
                prefix = parent;
            }
        }
    }
    statuses
}

/// Maps two-byte Git porcelain status (`XY`) to a `VscodeGitStatus`.
///
/// # Arguments
///
/// - `u8` - Index status byte (`X`).
/// - `u8` - Working-tree status byte (`Y`).
///
/// # Returns
///
/// - `VscodeGitStatus` - Classified Git decoration status.
pub(crate) fn classify_porcelain_xy(idx_code: u8, work_code: u8) -> VscodeGitStatus {
    match (idx_code, work_code) {
        (PORCELAIN_IGNORED, PORCELAIN_IGNORED) => VscodeGitStatus::Ignored,
        (PORCELAIN_UNTRACKED, PORCELAIN_UNTRACKED) => VscodeGitStatus::Untracked,
        (PORCELAIN_UNMERGED, _) => VscodeGitStatus::Conflicting,
        (_, PORCELAIN_UNMERGED) => VscodeGitStatus::Conflicting,
        (PORCELAIN_ADDED, PORCELAIN_ADDED) => VscodeGitStatus::Conflicting,
        (PORCELAIN_DELETED, PORCELAIN_DELETED) => VscodeGitStatus::Conflicting,
        (PORCELAIN_RENAMED, _) | (_, PORCELAIN_RENAMED) => VscodeGitStatus::Renamed,
        (PORCELAIN_DELETED, _) | (_, PORCELAIN_DELETED) => VscodeGitStatus::Deleted,
        (PORCELAIN_ADDED, _) => VscodeGitStatus::Added,
        (_, PORCELAIN_MODIFIED) => VscodeGitStatus::Modified,
        (PORCELAIN_MODIFIED, _) => VscodeGitStatus::StagedModified,
        _ => VscodeGitStatus::Clean,
    }
}

/// Reads a little-endian `u16` from `bytes` at `cursor` and advances `cursor`.
///
/// # Arguments
///
/// - `&[u8]` - Decompressed embedded bundle payload slice.
/// - `&mut usize` - Current byte cursor updated on success.
///
/// # Returns
///
/// - `Option<u16>` - Decoded `u16` value, or `None` on bounds overflow.
#[must_use]
pub(crate) fn read_bundle_u16_le(bytes: &[u8], cursor: &mut usize) -> Option<u16> {
    let end: usize = cursor.checked_add(2)?;
    let slice: &[u8] = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

/// Reads a little-endian `u32` from `bytes` at `cursor` and advances `cursor`.
///
/// # Arguments
///
/// - `&[u8]` - Decompressed embedded bundle payload slice.
/// - `&mut usize` - Current byte cursor updated on success.
///
/// # Returns
///
/// - `Option<u32>` - Decoded `u32` value, or `None` on bounds overflow.
#[must_use]
pub(crate) fn read_bundle_u32_le(bytes: &[u8], cursor: &mut usize) -> Option<u32> {
    let end: usize = cursor.checked_add(4)?;
    let slice: &[u8] = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Reads a contiguous `len`-byte slice from `bytes` at `cursor` and advances `cursor`.
///
/// # Arguments
///
/// - `&'a [u8]` - Decompressed embedded bundle payload slice.
/// - `&mut usize` - Current byte cursor updated on success.
/// - `usize` - Number of bytes to read.
///
/// # Returns
///
/// - `Option<&'a [u8]>` - Borrowed subslice, or `None` on bounds overflow.
#[must_use]
pub(crate) fn read_bundle_slice<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    len: usize,
) -> Option<&'a [u8]> {
    let end: usize = cursor.checked_add(len)?;
    let slice: &'a [u8] = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(slice)
}

/// Decodes an `EVIC` v1 zlib-compressed `vscode-icons` binary bundle rooted at `root` so every `iconPath` resolves to `<root>/icons/<name>.svg`.
///
/// # Arguments
///
/// - `&[u8]` - Raw compressed `EVIC` bundle payload bytes.
/// - `&Path` - Virtual or cache root directory where `<root>/dist/src` anchors relative `../../icons/<name>.svg` paths.
///
/// # Returns
///
/// - `Option<EmbeddedVscodeIconsBundle>` - Decoded theme, manifest JSON, and all SVG payloads, or `None` if corrupt.
#[must_use]
pub(crate) fn decode_vscode_icons_bundle_bytes_into(
    bundle_bytes: &[u8],
    root: &Path,
) -> Option<EmbeddedVscodeIconsBundle> {
    let header: &[u8] = bundle_bytes.get(..VSCODE_ICONS_BUNDLE_HEADER_LEN)?;
    if header[0..4] != VSCODE_ICONS_BUNDLE_MAGIC {
        return None;
    }
    let version: u32 = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    if version != VSCODE_ICONS_BUNDLE_VERSION {
        return None;
    }
    let compressed: &[u8] = bundle_bytes.get(VSCODE_ICONS_BUNDLE_HEADER_LEN..)?;
    let mut decoder: ZlibDecoder<&[u8]> = ZlibDecoder::new(compressed);
    let mut raw: Vec<u8> = Vec::with_capacity(compressed.len().saturating_mul(4));
    let _: usize = decoder.read_to_end(&mut raw).ok()?;
    let mut cursor: usize = 0;
    let manifest_len: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
    let manifest_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, manifest_len)?;
    let manifest_json: String = String::from_utf8(manifest_slice.to_vec()).ok()?;
    let languages_len: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
    let languages_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, languages_len)?;
    let languages_json: String = String::from_utf8(languages_slice.to_vec()).ok()?;
    let svg_count: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
    let mut svg_by_name: HashMap<String, (usize, usize)> = HashMap::with_capacity(svg_count);
    for _ in 0..svg_count {
        let name_len: usize = usize::from(read_bundle_u16_le(&raw, &mut cursor)?);
        let name_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, name_len)?;
        let name: String = String::from_utf8(name_slice.to_vec()).ok()?;
        let svg_len: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
        let svg_start: usize = cursor;
        let _: &[u8] = read_bundle_slice(&raw, &mut cursor, svg_len)?;
        let svg_end: usize = cursor;
        let _: Option<(usize, usize)> = svg_by_name.insert(name, (svg_start, svg_end));
    }
    let manifest_dir: PathBuf = root
        .join(VSCODE_ICONS_MANIFEST_DIST_DIR)
        .join(VSCODE_ICONS_MANIFEST_SRC_DIR);
    let mut theme: VscodeIconTheme = VscodeIconTheme::from_manifest_json(
        VSCODE_DEFAULT_ICON_THEME_ID,
        &manifest_dir,
        &manifest_json,
    );
    theme.ingest_package_languages_json(&languages_json);
    Some(EmbeddedVscodeIconsBundle {
        theme: Arc::new(theme),
        manifest_json,
        raw_payload: Arc::new(raw),
        svg_by_name,
        icons_dir: root.join(VSCODE_ICONS_SUBDIR_NAME),
    })
}

/// Decodes the compiled-in `vscode-icons` binary bundle rooted at `root` so every `iconPath` resolves to `<root>/icons/<name>.svg`.
///
/// # Arguments
///
/// - `&Path` - Virtual or cache root directory where `<root>/dist/src` anchors relative `../../icons/<name>.svg` paths.
///
/// # Returns
///
/// - `Option<EmbeddedVscodeIconsBundle>` - Decoded theme, manifest JSON, and all 1,664 SVG payloads, or `None` if corrupt.
#[must_use]
pub(crate) fn decode_embedded_vscode_icons_bundle_into(
    root: &Path,
) -> Option<EmbeddedVscodeIconsBundle> {
    decode_vscode_icons_bundle_bytes_into(VSCODE_ICONS_BUNDLE_BYTES, root)
}

/// Returns the process-wide lazily decoded embedded `vscode-icons` bundle (lock-free after initialization).
///
/// # Returns
///
/// - `&'static EmbeddedVscodeIconsBundle` - Static reference to the decoded 1,664-icon bundle and parsed icon theme.
#[must_use]
pub(crate) fn embedded_vscode_icons_bundle() -> &'static EmbeddedVscodeIconsBundle {
    EMBEDDED_VSCODE_ICONS_BUNDLE.get_or_init(|| {
        let virtual_root: PathBuf = PathBuf::from(VSCODE_ICONS_VIRTUAL_ROOT_DIR);
        decode_embedded_vscode_icons_bundle_into(&virtual_root).unwrap_or_else(|| {
            EmbeddedVscodeIconsBundle {
                theme: Arc::new(VscodeIconTheme::with_builtin_languages(
                    VSCODE_DEFAULT_ICON_THEME_ID,
                )),
                manifest_json: String::new(),
                raw_payload: Arc::new(Vec::new()),
                svg_by_name: HashMap::new(),
                icons_dir: virtual_root.join(VSCODE_ICONS_SUBDIR_NAME),
            }
        })
    })
}

/// Returns the shared compiled-in official `vscode-icons` `VscodeIconTheme` requiring zero external VS Code installation on both native and WebAssembly targets.
///
/// # Returns
///
/// - `Arc<VscodeIconTheme>` - Parsed `vscode-icons` theme with full folder, file, extension, light override, and language mappings.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn embedded_vscode_icon_theme() -> Arc<VscodeIconTheme> {
    Arc::clone(embedded_vscode_icons_bundle().get_theme())
}

/// Resolves the exact DPI-matched physical pixel dimension for a VS Code Explorer SVG icon so 1x, 2x Retina, 2.625x/3x mobile, and 4x displays render 1:1 with zero upscaling blur.
///
/// # Arguments
///
/// - `f32` - Logical square icon side length in logical pixels (e.g. `16.0`).
/// - `f32` - Active display DPI scale factor (e.g. `1.0`, `2.0`, `2.625`, `3.0`).
///
/// # Returns
///
/// - `u32` - Clamped physical square pixel dimension in `16..=128`.
#[must_use]
pub(crate) fn resolve_vscode_icon_raster_px(logical_size: f32, scale_factor: f32) -> u32 {
    let clamped_scale: f32 = scale_factor.clamp(1.0, 4.0);
    let base_side: f32 = logical_size.max(VSCODE_EXPLORER_ICON_SIZE);
    let raw_px: u32 = ((base_side * clamped_scale).round() as u32).clamp(
        VSCODE_EXPLORER_ICON_MIN_RASTER_PX,
        VSCODE_EXPLORER_ICON_MAX_RASTER_PX,
    );
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        raw_px.min(VSCODE_EXPLORER_ICON_GUEST_MAX_RASTER_PX)
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        raw_px
    }
}

/// Converts a single normalized sRGB channel value in `[0.0, 1.0]` into linear light for gamma-correct 2x2 SSAA icon downsampling.
///
/// # Arguments
///
/// - `f32` - Normalized sRGB channel in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f32` - Linear-light intensity in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn vscode_srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts a single linear-light channel value in `[0.0, 1.0]` back to an 8-bit sRGB byte.
///
/// # Arguments
///
/// - `f32` - Normalized linear-light intensity in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `u8` - Quantized sRGB channel byte in `0..=255`.
#[must_use]
pub(crate) fn vscode_linear_to_srgb_u8(linear: f32) -> u8 {
    let clamped: f32 = linear.clamp(0.0, 1.0);
    let encoded: f32 = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Decodes and rasterizes raw UTF-8 SVG bytes into straight (unpremultiplied) RGBA8 pixels via pure-Rust `resvg` with 2x2 linear-light supersampled anti-aliasing across native and WebAssembly targets.
///
/// # Arguments
///
/// - `&[u8]` - Raw UTF-8 SVG document bytes.
/// - `u32` - Target square pixel dimension (e.g. `32` for 2x Retina, `48` for 3x Mobile, `64` for 4x HD).
/// - `bool` - `true` to multiply icon opacity by `VSCODE_EXPLORER_IGNORED_ICON_ALPHA` for `.gitignore`-d entries.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon, or `None` on decode or size error.
#[must_use]
pub(crate) fn rasterize_vscode_svg_bytes(
    svg_bytes: &[u8],
    size_px: u32,
    dimmed: bool,
) -> Option<VscodeRasterIcon> {
    if size_px == 0 || svg_bytes.is_empty() {
        return None;
    }
    let options: Options = Options::default();
    let resolvers: Resolvers = Resolvers::default();
    let tree: Tree = Tree::from_data(svg_bytes, &options, &resolvers).ok()?;
    let src_w: f32 = tree.size().width().max(1.0);
    let src_h: f32 = tree.size().height().max(1.0);
    let ss_scale: u32 = if cfg!(all(target_arch = "wasm32", feature = "guest-wasm")) {
        1
    } else if size_px.saturating_mul(2) <= VSCODE_EXPLORER_ICON_SSAA_MAX_PX {
        2
    } else {
        1
    };
    let render_px: u32 = size_px.saturating_mul(ss_scale);
    let render_f: f32 = render_px as f32;
    let scale: f32 = (render_f / src_w).min(render_f / src_h);
    let tx: f32 = (render_f - src_w * scale) * 0.5;
    let ty: f32 = (render_f - src_h * scale) * 0.5;
    let transform: Transform = Transform::from_scale(scale, scale).post_translate(tx, ty);
    let mut pixmap: Pixmap = Pixmap::new(render_px, render_px)?;
    render(&tree, transform, &mut pixmap.as_mut());
    let premul: &[u8] = pixmap.data();
    let out_pixels: usize = (size_px as usize).saturating_mul(size_px as usize);
    let mut straight: Vec<u8> = Vec::with_capacity(out_pixels.saturating_mul(4));
    if ss_scale == 2 {
        let row_stride: usize = (render_px as usize).saturating_mul(4);
        for dy in 0..(size_px as usize) {
            let sy0: usize = dy * 2;
            let row0: usize = sy0 * row_stride;
            let row1: usize = (sy0 + 1) * row_stride;
            for dx in 0..(size_px as usize) {
                let sx_off: usize = dx * 8;
                let offsets: [usize; 4] = [
                    row0 + sx_off,
                    row0 + sx_off + 4,
                    row1 + sx_off,
                    row1 + sx_off + 4,
                ];
                let mut lin_r: f32 = 0.0;
                let mut lin_g: f32 = 0.0;
                let mut lin_b: f32 = 0.0;
                let mut sum_a: f32 = 0.0;
                for off in offsets {
                    let pa_u8: u8 = premul[off + 3];
                    if pa_u8 == 0 {
                        continue;
                    }
                    let pa: f32 = f32::from(pa_u8) / 255.0;
                    let inv_a: f32 = 1.0 / pa;
                    let sr: f32 = (f32::from(premul[off]) / 255.0 * inv_a).min(1.0);
                    let sg: f32 = (f32::from(premul[off + 1]) / 255.0 * inv_a).min(1.0);
                    let sb: f32 = (f32::from(premul[off + 2]) / 255.0 * inv_a).min(1.0);
                    lin_r += vscode_srgb_to_linear(sr) * pa;
                    lin_g += vscode_srgb_to_linear(sg) * pa;
                    lin_b += vscode_srgb_to_linear(sb) * pa;
                    sum_a += pa;
                }
                if sum_a <= 1.0e-5 {
                    straight.extend_from_slice(&[0, 0, 0, 0]);
                } else {
                    let red: u8 = vscode_linear_to_srgb_u8(lin_r / sum_a);
                    let green: u8 = vscode_linear_to_srgb_u8(lin_g / sum_a);
                    let blue: u8 = vscode_linear_to_srgb_u8(lin_b / sum_a);
                    let avg_a: f32 = sum_a * 0.25;
                    let scaled_a: f32 = if dimmed {
                        avg_a * VSCODE_EXPLORER_IGNORED_ICON_ALPHA
                    } else {
                        avg_a
                    };
                    let alpha: u8 = (scaled_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    straight.extend_from_slice(&[red, green, blue, alpha]);
                }
            }
        }
    } else {
        for px in premul.as_chunks::<4>().0 {
            let pr: u8 = px[0];
            let pg: u8 = px[1];
            let pb: u8 = px[2];
            let pa: u8 = px[3];
            if pa == 0 {
                straight.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let pa_u16: u16 = u16::from(pa);
                let half: u16 = pa_u16 / 2;
                let red: u8 = ((u16::from(pr) * 255 + half) / pa_u16).min(255) as u8;
                let green: u8 = ((u16::from(pg) * 255 + half) / pa_u16).min(255) as u8;
                let blue: u8 = ((u16::from(pb) * 255 + half) / pa_u16).min(255) as u8;
                let alpha: u8 = if dimmed {
                    ((f32::from(pa) * VSCODE_EXPLORER_IGNORED_ICON_ALPHA).round() as u32).min(255)
                        as u8
                } else {
                    pa
                };
                straight.extend_from_slice(&[red, green, blue, alpha]);
            }
        }
    }
    Some(VscodeRasterIcon {
        width: size_px,
        height: size_px,
        pixels: Arc::new(straight),
    })
}

/// Resolves and rasterizes an embedded official `vscode-icons` SVG for a file basename with zero disk I/O across native and WebAssembly targets.
///
/// # Arguments
///
/// - `&str` - File basename (e.g. `"Cargo.toml"`, `"main.rs"`, `"Dockerfile"`).
/// - `ThemeMode` - Active light or dark theme polarity.
/// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`.
#[must_use]
pub(crate) fn embedded_vscode_file_raster_icon(
    filename: &str,
    mode: ThemeMode,
    dimmed: bool,
) -> Option<VscodeRasterIcon> {
    let bundle: &EmbeddedVscodeIconsBundle = embedded_vscode_icons_bundle();
    let svg_path: &PathBuf = bundle.get_theme().resolve_file_icon_path(filename, mode)?;
    VscodeIconTheme::rasterize_svg_icon_for_mode(
        svg_path,
        VSCODE_EXPLORER_ICON_RASTER_PX,
        dimmed,
        mode,
    )
}

/// Resolves and rasterizes an embedded official `vscode-icons` SVG for a directory basename with zero disk I/O across native and WebAssembly targets.
///
/// # Arguments
///
/// - `&str` - Directory basename (e.g. `"src"`, `".github"`, `"tests"`).
/// - `bool` - `true` when the folder is currently expanded.
/// - `bool` - `true` when rendering a workspace root folder icon.
/// - `ThemeMode` - Active light or dark theme polarity.
/// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`.
#[must_use]
pub(crate) fn embedded_vscode_folder_raster_icon(
    folder_name: &str,
    expanded: bool,
    is_root: bool,
    mode: ThemeMode,
    dimmed: bool,
) -> Option<VscodeRasterIcon> {
    let bundle: &EmbeddedVscodeIconsBundle = embedded_vscode_icons_bundle();
    let svg_path: &PathBuf =
        bundle
            .get_theme()
            .resolve_folder_icon_path(folder_name, expanded, is_root, mode)?;
    VscodeIconTheme::rasterize_svg_icon_for_mode(
        svg_path,
        VSCODE_EXPLORER_ICON_RASTER_PX,
        dimmed,
        mode,
    )
}

/// Rasterizes a VS Code `.svg` icon path into a cached straight-RGBA8 `VscodeRasterIcon` via pure-Rust `resvg`, checking local files on native targets and seamlessly falling back to the compiled-in 1,664-icon `vscode-icons` bundle across native and WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Local filesystem path or embedded virtual path to the `.svg` icon file.
/// - `u32` - Target square physical pixel size (e.g. `32` for Retina 2x, `48` for 3x Mobile, `64` for 4x HD).
/// - `bool` - `true` to multiply icon opacity by `VSCODE_EXPLORER_IGNORED_ICON_ALPHA` for `.gitignore`-d entries.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Cached RGBA8 icon ready for `DrawCommand::SharedImage`, or `None` if unavailable.
#[must_use]
pub(crate) fn rasterize_vscode_svg_icon(
    svg_path: &Path,
    size_px: u32,
    dimmed: bool,
) -> Option<VscodeRasterIcon> {
    VscodeIconTheme::rasterize_svg_icon_for_mode(svg_path, size_px, dimmed, ThemeMode::Dark)
}

/// Rasterizes a VS Code `.svg` icon path for a specific `ThemeMode` into a mode-isolated HD cache entry, adapting neutral un-overridden dark-mode outlines (`default_file.svg`) for crisp Light-theme legibility.
///
/// # Arguments
///
/// - `&Path` - Local filesystem path or embedded virtual path to the `.svg` icon file.
/// - `u32` - Target square physical pixel size.
/// - `bool` - `true` to multiply icon opacity by `VSCODE_EXPLORER_IGNORED_ICON_ALPHA` for `.gitignore`-d entries.
/// - `ThemeMode` - Active light or dark theme polarity.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Cached HD RGBA8 icon ready for `DrawCommand::SharedImage`, or `None` if unavailable.
#[must_use]
pub(crate) fn rasterize_vscode_svg_icon_for_mode(
    svg_path: &Path,
    size_px: u32,
    dimmed: bool,
    mode: ThemeMode,
) -> Option<VscodeRasterIcon> {
    if size_px == 0 {
        return None;
    }
    let key: VscodeRasterIconKey = (svg_path.to_path_buf(), size_px, dimmed, mode);
    let cached: Option<Option<VscodeRasterIcon>> = VSCODE_SVG_ICON_CACHE
        .try_with(
            |slot: &RefCell<VscodeRasterIconMap>| -> Option<Option<VscodeRasterIcon>> {
                slot.try_borrow()
                    .ok()
                    .and_then(|guard: Ref<'_, VscodeRasterIconMap>| guard.get(&key).cloned())
            },
        )
        .ok()
        .flatten();
    if let Some(hit) = cached {
        return hit;
    }
    let rasterized: Option<VscodeRasterIcon> =
        rasterize_svg_path_uncached(svg_path, size_px, dimmed, mode);
    let _: bool = VSCODE_SVG_ICON_CACHE
        .try_with(|slot: &RefCell<VscodeRasterIconMap>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                let _: Option<Option<VscodeRasterIcon>> = guard.insert(key, rasterized.clone());
            }
        })
        .is_ok();
    rasterized
}

/// Loads SVG bytes from the local filesystem when present on native targets, otherwise looks up the matching filename in the compiled-in 1,664-icon `vscode-icons` bundle and rasterizes it in memory.
///
/// # Arguments
///
/// - `&Path` - Local or virtual path to the `.svg` icon file.
/// - `u32` - Target square pixel dimension.
/// - `bool` - `true` to dim alpha for `.gitignore`-d entries.
/// - `ThemeMode` - Active light or dark theme polarity.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon, or `None` if neither disk nor embedded bundle contains the icon.
pub(crate) fn rasterize_svg_path_uncached(
    svg_path: &Path,
    size_px: u32,
    dimmed: bool,
    mode: ThemeMode,
) -> Option<VscodeRasterIcon> {
    let file_name: Option<&str> = svg_path.file_name().and_then(OsStr::to_str);
    let needs_light_default_adapt: bool =
        mode == ThemeMode::Light && file_name == Some(VSCODE_DEFAULT_FILE_SVG_NAME);
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(disk_bytes) = fs::read(svg_path) {
        return rasterize_vscode_svg_bytes_adapted(
            &disk_bytes,
            size_px,
            dimmed,
            needs_light_default_adapt,
        );
    }
    let bundle_name: &str = file_name?;
    let bundle: &EmbeddedVscodeIconsBundle = embedded_vscode_icons_bundle();
    let embedded_bytes: &[u8] = bundle.svg_bytes(bundle_name)?;
    rasterize_vscode_svg_bytes_adapted(embedded_bytes, size_px, dimmed, needs_light_default_adapt)
}

/// Rasterizes in-memory SVG payload bytes for a specific `ThemeMode` with zero filesystem access across native, Web, and `guest-wasm`.
///
/// # Arguments
///
/// - `&Path` - Virtual or relative `.svg` path used only to detect `default_file.svg` Light-mode adaptation.
/// - `&[u8]` - Raw UTF-8 SVG document bytes.
/// - `u32` - Target square pixel dimension.
/// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
/// - `ThemeMode` - Active light or dark theme polarity.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`.
#[must_use]
pub(crate) fn rasterize_vscode_inline_svg_for_mode(
    svg_path: &Path,
    svg_bytes: &[u8],
    size_px: u32,
    dimmed: bool,
    mode: ThemeMode,
) -> Option<VscodeRasterIcon> {
    if size_px == 0 || svg_bytes.is_empty() {
        return None;
    }
    let file_name: Option<&str> = svg_path.file_name().and_then(OsStr::to_str);
    let needs_light_default_adapt: bool =
        mode == ThemeMode::Light && file_name == Some(VSCODE_DEFAULT_FILE_SVG_NAME);
    rasterize_vscode_svg_bytes_adapted(svg_bytes, size_px, dimmed, needs_light_default_adapt)
}

/// Rasterizes raw SVG bytes with optional Light-mode neutral contrast adaptation for `default_file.svg`.
///
/// # Arguments
///
/// - `&[u8]` - Raw UTF-8 SVG document bytes.
/// - `u32` - Target square pixel dimension.
/// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
/// - `bool` - `true` to adapt `default_file.svg`'s `#c5c5c5` outline to high-contrast Light slate `#5d6673`.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon.
pub(crate) fn rasterize_vscode_svg_bytes_adapted(
    svg_bytes: &[u8],
    size_px: u32,
    dimmed: bool,
    adapt_light_default: bool,
) -> Option<VscodeRasterIcon> {
    if adapt_light_default && let Ok(svg_str) = str::from_utf8(svg_bytes) {
        let adapted: String = svg_str.replace(
            VSCODE_DEFAULT_FILE_LIGHT_HEX_SRC,
            VSCODE_DEFAULT_FILE_LIGHT_HEX_DST,
        );
        return rasterize_vscode_svg_bytes(adapted.as_bytes(), size_px, dimmed);
    }
    rasterize_vscode_svg_bytes(svg_bytes, size_px, dimmed)
}

/// Returns the user's home directory path on desktop platforms.
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved home directory path if set in environment.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn vscode_home_dir() -> Option<PathBuf> {
    env::var_os(VSCODE_ENV_HOME)
        .or_else(|| env::var_os(VSCODE_ENV_USERPROFILE))
        .map(PathBuf::from)
}

/// Locates the user's VS Code `settings.json` path across macOS, Linux, and Windows.
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing `settings.json` file path when found.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn vscode_user_settings_path() -> Option<PathBuf> {
    if let Some(home) = vscode_home_dir() {
        let mac_path: PathBuf = home.join(VSCODE_MAC_SETTINGS_REL);
        if mac_path.is_file() {
            return Some(mac_path);
        }
        let linux_path: PathBuf = home.join(VSCODE_LINUX_SETTINGS_REL);
        if linux_path.is_file() {
            return Some(linux_path);
        }
    }
    if let Some(appdata) = env::var_os(VSCODE_ENV_APPDATA) {
        let win_path: PathBuf = PathBuf::from(appdata).join(VSCODE_WIN_SETTINGS_REL);
        if win_path.is_file() {
            return Some(win_path);
        }
    }
    None
}

/// Reads a string setting from the user's VS Code `settings.json` (tolerating JSONC comments/trailing commas).
///
/// # Arguments
///
/// - `&str` - VS Code settings key (e.g. `"workbench.iconTheme"`).
///
/// # Returns
///
/// - `Option<String>` - Configured setting string if present.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_vscode_setting_str(key: &str) -> Option<String> {
    let settings_path: PathBuf = vscode_user_settings_path()?;
    let raw: String = fs::read_to_string(&settings_path).ok()?;
    let cleaned: String = strip_jsonc(&raw);
    let parsed: Value = from_str(&cleaned).ok()?;
    parsed.get(key).and_then(Value::as_str).map(str::to_string)
}

/// Lists sorted subdirectories inside `~/.vscode/extensions`.
///
/// # Returns
///
/// - `Vec<PathBuf>` - Lexicographically sorted installed extension directory paths.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn vscode_user_extension_dirs() -> Vec<PathBuf> {
    let Some(home): Option<PathBuf> = vscode_home_dir() else {
        return Vec::new();
    };
    let ext_root: PathBuf = home.join(VSCODE_EXTENSIONS_DIR_REL);
    let Ok(entries) = fs::read_dir(&ext_root) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|entry: Result<DirEntry, _>| entry.ok().map(|e: DirEntry| e.path()))
        .filter(|path: &PathBuf| path.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// Discovers and loads the user's active VS Code file icon theme (e.g. `vscode-icons`) once per process.
///
/// # Returns
///
/// - `Arc<VscodeIconTheme>` - Cached icon theme complete with `iconDefinitions`, `light` overrides, and `languageIds`.
#[must_use]
pub(crate) fn active_vscode_icon_theme() -> Arc<VscodeIconTheme> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        VSCODE_ACTIVE_ICON_THEME
            .get_or_init(|| Arc::new(discover_active_vscode_icon_theme()))
            .clone()
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        VSCODE_ACTIVE_ICON_THEME
            .get_or_init(embedded_vscode_icon_theme)
            .clone()
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        VSCODE_ACTIVE_ICON_THEME
            .get_or_init(|| {
                Arc::new(VscodeIconTheme::with_builtin_languages(
                    VSCODE_DEFAULT_ICON_THEME_ID,
                ))
            })
            .clone()
    }
}

/// Performs one-time filesystem discovery of the active VS Code icon theme and language ID tables.
///
/// # Returns
///
/// - `VscodeIconTheme` - Loaded icon theme populated with definitions and language mappings.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn discover_active_vscode_icon_theme() -> VscodeIconTheme {
    let target_id: String = read_vscode_setting_str(VSCODE_KEY_ICON_THEME)
        .unwrap_or_else(|| VSCODE_DEFAULT_ICON_THEME_ID.to_string());
    let ext_dirs: Vec<PathBuf> = vscode_user_extension_dirs();
    let mut matched_manifest: Option<PathBuf> = None;
    for ext_dir in &ext_dirs {
        let pkg_path: PathBuf = ext_dir.join(VSCODE_PKG_JSON);
        let Ok(raw_pkg) = fs::read_to_string(&pkg_path) else {
            continue;
        };
        let Ok(parsed): Result<Value, _> = from_str(&raw_pkg) else {
            continue;
        };
        let Some(icon_themes): Option<&Vec<Value>> = parsed
            .get(VSCODE_KEY_CONTRIBUTES)
            .and_then(|val: &Value| val.get(VSCODE_KEY_ICON_THEMES))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for item in icon_themes {
            let id_matches: bool = item
                .get(VSCODE_KEY_ID)
                .and_then(Value::as_str)
                .is_some_and(|id: &str| id.eq_ignore_ascii_case(&target_id));
            if id_matches && let Some(rel) = item.get(VSCODE_KEY_PATH).and_then(Value::as_str) {
                matched_manifest = Some(normalize_rel_path(ext_dir, rel));
            }
        }
    }
    let mut theme: VscodeIconTheme = match matched_manifest {
        Some(manifest_path) => match fs::read_to_string(&manifest_path) {
            Ok(raw_manifest) => {
                let manifest_dir: &Path = manifest_path.parent().unwrap_or_else(|| Path::new("."));
                let parsed_theme: VscodeIconTheme =
                    VscodeIconTheme::from_manifest_json(&target_id, manifest_dir, &raw_manifest);
                if parsed_theme.get_icon_definitions().is_empty() {
                    (*embedded_vscode_icon_theme()).clone()
                } else {
                    parsed_theme
                }
            }
            Err(_) => (*embedded_vscode_icon_theme()).clone(),
        },
        None => (*embedded_vscode_icon_theme()).clone(),
    };
    let mac_builtin: &Path = Path::new(VSCODE_MAC_BUILTIN_EXT_DIR);
    if mac_builtin.is_dir() {
        theme.load_language_contributions_from_dir(mac_builtin);
    }
    let linux_builtin: &Path = Path::new(VSCODE_LINUX_BUILTIN_EXT_DIR);
    if linux_builtin.is_dir() {
        theme.load_language_contributions_from_dir(linux_builtin);
    }
    if let Some(home) = vscode_home_dir() {
        let user_exts: PathBuf = home.join(VSCODE_EXTENSIONS_DIR_REL);
        if user_exts.is_dir() {
            theme.load_language_contributions_from_dir(&user_exts);
        }
    }
    theme
}

/// Resolves a crisp semantic RGB color for a directory or file entry when rendering lightweight vector explorer icons.
///
/// # Arguments
///
/// - `&str` - File or folder display basename.
/// - `bool` - `true` when the entry represents a directory.
/// - `Color` - Fallback tint when no semantic folder or extension match applies.
///
/// # Returns
///
/// - `Color` - Semantic icon tint preserving crisp visual differentiation across languages and folder roles.
#[must_use]
pub(crate) fn vscode_semantic_fallback_color(
    display_name: &str,
    is_dir: bool,
    fallback: Color,
) -> Color {
    let lower: String = display_name.to_ascii_lowercase();
    if is_dir {
        for &(dir_key, rgb) in VSCODE_SEMANTIC_DIR_COLORS.iter() {
            if lower == dir_key {
                return vscode_rgb_alpha(rgb, 255);
            }
        }
        return vscode_rgb_alpha(VSCODE_SEMANTIC_DEFAULT_DIR_RGB, 255);
    }
    if let Some((_, ext)) = lower.rsplit_once('.') {
        for &(ext_key, rgb) in VSCODE_SEMANTIC_EXT_COLORS.iter() {
            if ext == ext_key {
                return vscode_rgb_alpha(rgb, 255);
            }
        }
    }
    fallback
}

/// Returns the cached VS Code Explorer color palette for `mode`, dynamically reading the user's active
/// VS Code color theme (and its paired Light/Dark variant) before falling back to Eva Light/Dark Bold.
///
/// # Arguments
///
/// - `ThemeMode` - Target light or dark polarity.
///
/// # Returns
///
/// - `VscodeExplorerPalette` - Resolved Explorer background, foreground, selection, hover, and Git colors.
#[must_use]
pub(crate) fn active_vscode_explorer_palette(mode: ThemeMode) -> VscodeExplorerPalette {
    match mode {
        ThemeMode::Light => *VSCODE_LIGHT_EXPLORER_PALETTE
            .get_or_init(|| discover_vscode_explorer_palette(ThemeMode::Light)),
        ThemeMode::Dark => *VSCODE_DARK_EXPLORER_PALETTE
            .get_or_init(|| discover_vscode_explorer_palette(ThemeMode::Dark)),
    }
}

/// Searches installed VS Code theme extensions for the active color theme (or its paired Light/Dark counterpart).
///
/// # Arguments
///
/// - `ThemeMode` - Target light or dark polarity.
///
/// # Returns
///
/// - `VscodeExplorerPalette` - Resolved Explorer color palette.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn discover_vscode_explorer_palette(mode: ThemeMode) -> VscodeExplorerPalette {
    let active_name: String =
        read_vscode_setting_str(VSCODE_KEY_COLOR_THEME).unwrap_or_else(|| match mode {
            ThemeMode::Light => VSCODE_DEFAULT_LIGHT_THEME_NAME.to_string(),
            ThemeMode::Dark => VSCODE_DEFAULT_DARK_THEME_NAME.to_string(),
        });
    let paired_name: String = match mode {
        ThemeMode::Light => active_name.replace(VSCODE_WORD_DARK, VSCODE_WORD_LIGHT),
        ThemeMode::Dark => active_name.replace(VSCODE_WORD_LIGHT, VSCODE_WORD_DARK),
    };
    let want_light: bool = matches!(mode, ThemeMode::Light);
    let mut exact_path: Option<PathBuf> = None;
    let mut paired_path: Option<PathBuf> = None;
    for ext_dir in vscode_user_extension_dirs() {
        let pkg_path: PathBuf = ext_dir.join(VSCODE_PKG_JSON);
        let Ok(raw_pkg) = fs::read_to_string(&pkg_path) else {
            continue;
        };
        let Ok(parsed): Result<Value, _> = from_str(&raw_pkg) else {
            continue;
        };
        let Some(themes): Option<&Vec<Value>> = parsed
            .get(VSCODE_KEY_CONTRIBUTES)
            .and_then(|val: &Value| val.get(VSCODE_KEY_THEMES))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for item in themes {
            let label: &str = item
                .get(VSCODE_KEY_LABEL)
                .and_then(Value::as_str)
                .unwrap_or("");
            let ui_theme: &str = item
                .get(VSCODE_KEY_UI_THEME)
                .and_then(Value::as_str)
                .unwrap_or("");
            let is_light_theme: bool = ui_theme.eq_ignore_ascii_case(VSCODE_UI_THEME_LIGHT);
            let Some(rel): Option<&str> = item.get(VSCODE_KEY_PATH).and_then(Value::as_str) else {
                continue;
            };
            if label.eq_ignore_ascii_case(&active_name) && is_light_theme == want_light {
                exact_path = Some(normalize_rel_path(&ext_dir, rel));
            } else if label.eq_ignore_ascii_case(&paired_name) && is_light_theme == want_light {
                paired_path = Some(normalize_rel_path(&ext_dir, rel));
            }
        }
    }
    let chosen_path: Option<PathBuf> = exact_path.or(paired_path);
    if let Some(theme_path) = chosen_path
        && let Ok(raw_theme) = fs::read_to_string(&theme_path)
    {
        return VscodeExplorerPalette::from_vscode_theme_json(&raw_theme, mode);
    }
    VscodeExplorerPalette::eva_defaults(mode)
}

/// WebAssembly stub returning built-in Eva Light Bold / Eva Dark Bold palettes.
///
/// # Arguments
///
/// - `ThemeMode` - Target light or dark polarity.
///
/// # Returns
///
/// - `VscodeExplorerPalette` - Built-in Eva Light Bold or Eva Dark Bold palette.
#[cfg(target_arch = "wasm32")]
pub(crate) fn discover_vscode_explorer_palette(mode: ThemeMode) -> VscodeExplorerPalette {
    VscodeExplorerPalette::eva_defaults(mode)
}

/// Paints crisp `1px` vertical VS Code tree indent guides aligned beneath each ancestor chevron.
///
/// # Arguments
///
/// - `usize` - Visual indentation depth of the row.
/// - `Rect` - Bounding box of the row's leading indent canvas.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Indent guide stroke color (`tree.indentGuidesStroke`).
pub(crate) fn draw_vscode_indent_guides(
    depth: usize,
    bounds: Rect,
    display_list: &mut DisplayList,
    guide_color: Color,
) {
    let clamped: usize = depth.min(VSCODE_EXPLORER_MAX_INDENT_DEPTH);
    for level in 0..clamped {
        let guide_x: f32 = bounds.get_x()
            + VSCODE_EXPLORER_BASE_PAD_LEFT
            + (level as f32) * VSCODE_EXPLORER_INDENT_STEP
            + 7.5;
        display_list.push(DrawCommand::Line {
            from: Point::new(guide_x, bounds.get_y()),
            to: Point::new(guide_x, bounds.get_y() + bounds.get_height()),
            color: guide_color,
            width: 1.0,
        });
    }
}

/// Paints a minimal vector fallback folder/file glyph when no local VS Code SVG icon is available.
///
/// # Arguments
///
/// - `bool` - `true` for a directory glyph, `false` for a file glyph.
/// - `bool` - `true` when the directory is expanded.
/// - `Rect` - Target logical icon bounds.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Fallback fill color.
pub(crate) fn draw_vscode_fallback_icon(
    is_dir: bool,
    is_expanded: bool,
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    let bx: f32 = bounds.get_x();
    let by: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width();
    let bh: f32 = bounds.get_height();
    if is_dir {
        let tab_h: f32 = 2.6;
        let body_y: f32 = by + 4.0;
        let body_h: f32 = (bh - 6.0).max(6.0);
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(bx + 1.5, by + 2.4, (bw * 0.42).max(4.0), tab_h),
            color,
            radius: CornerRadius::all(1.0),
            border: Border::default(),
        });
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                bx + 1.5,
                if is_expanded { body_y + 1.0 } else { body_y },
                (bw - 3.0).max(8.0),
                if is_expanded {
                    (body_h - 1.0).max(5.0)
                } else {
                    body_h
                },
            ),
            color,
            radius: CornerRadius::all(1.5),
            border: Border::default(),
        });
    } else {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(bx + 3.0, by + 2.0, (bw - 6.0).max(6.0), (bh - 4.0).max(8.0)),
            color,
            radius: CornerRadius::all(1.5),
            border: Border::default(),
        });
    }
}

/// Mounts VS Code Explorer tree rows with real rasterized `vscode-icons` SVG icons, Eva Light/Dark Bold
/// colors, vertical indent guides, hover washes, rounded selection bars, and right-aligned Git badges/dots.
///
/// # Arguments
///
/// - `&[EuvVscodeExplorerRow]` - Flattened visible Explorer rows in display order.
/// - `Option<&str>` - Workspace-relative path of the currently selected file or folder.
/// - `ThemeMode` - Active light or dark mode (selects `light.*` icon overrides and palette polarity).
/// - `VscodeExplorerPalette` - Resolved Explorer color palette (e.g. from `active_vscode_explorer_palette`).
/// - `&VscodeIconTheme` - Loaded VS Code icon theme (e.g. from `active_vscode_icon_theme`).
/// - `OnClick` - Callback invoked with `(rel_path, is_dir)` when the user clicks a row.
///
/// # Returns
///
/// - `Vec<NodeId>` - Mounted `euv` row nodes ready to attach to a scrollable column container.
pub(crate) fn mount_vscode_explorer_rows<OnClick>(
    rows: &[EuvVscodeExplorerRow],
    selected_path: Option<&str>,
    mode: ThemeMode,
    palette: VscodeExplorerPalette,
    icon_theme: &VscodeIconTheme,
    on_row_click: OnClick,
) -> Vec<NodeId>
where
    OnClick: Fn(&str, bool) + Clone + 'static,
{
    let scene_handle: SceneHandle = Context::current().get_scene().clone();
    let mut out: Vec<NodeId> = Vec::with_capacity(rows.len());
    for row_data in rows {
        let rel_path: String = row_data.get_rel_path().clone();
        let display_name: String = row_data.get_display_name().clone();
        let parent_dir: String = row_data.get_parent_dir().clone();
        let depth: usize = row_data.get_depth();
        let is_dir: bool = row_data.get_is_dir();
        let is_expanded: bool = row_data.get_is_expanded();
        let git_status: VscodeGitStatus = row_data.get_git_status();
        let is_selected: bool = selected_path == Some(rel_path.as_str());
        let clamped_depth: usize = depth.min(VSCODE_EXPLORER_MAX_INDENT_DEPTH);
        let indent_w: f32 =
            VSCODE_EXPLORER_BASE_PAD_LEFT + (clamped_depth as f32) * VSCODE_EXPLORER_INDENT_STEP;
        let row_bg: Color = if is_selected {
            palette.get_inactive_sel_bg()
        } else {
            COLOR_TRANSPARENT
        };
        let effective_row_bg: Color = if is_selected {
            palette.get_inactive_sel_bg()
        } else {
            palette.get_sidebar_bg()
        };
        let label_fg: Color = if git_status != VscodeGitStatus::Clean {
            let git_col: Color = palette.color_for_git_status(git_status);
            if is_selected && contrast_ratio(git_col, effective_row_bg) < CONTRAST_MIN_TEXT {
                palette.get_active_fg()
            } else {
                git_col
            }
        } else if is_selected {
            palette.get_active_fg()
        } else {
            palette.get_row_fg()
        };
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Start)
            Space::Padding(Edges::new(0.0, 6.0, 0.0, 0.0))
            Paint::Radius(Length::Number(VSCODE_EXPLORER_ROW_RADIUS))
            Paint::Background(row_bg)
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Text::SelectMode(TextSelectMode::None)
            Flex::Shrink(FlexFactor::None)
        };
        let indent_style: Style = style! {
            Width::Size(Length::Number(indent_w))
            Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT))
            Flex::Shrink(FlexFactor::None)
        };
        let guide_color: Color = palette.get_indent_guide();
        let paint_guides = move |bounds: Rect, dl: &mut DisplayList| {
            draw_vscode_indent_guides(depth, bounds, dl, guide_color);
        };
        let chevron_style: Style = style! {
            Width::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Height::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Space::Margin(Edges::new(0.0, VSCODE_EXPLORER_CHEVRON_GAP, 0.0, 0.0))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
        };
        let chevron_color: Color = if git_status.is_dimmed() {
            palette.get_git_ignored()
        } else {
            palette.get_chevron_fg()
        };
        let chevron_node: NodeId = if is_dir {
            let paint_chevron = move |bounds: Rect, dl: &mut DisplayList| {
                EuvIcon::draw_disclosure_chevron(is_expanded, bounds, dl, chevron_color);
            };
            view! {
                canvas {
                    style: chevron_style
                    painter: paint_chevron
                }
            }
        } else {
            view! {
                view {
                    style: chevron_style
                }
            }
        };
        let icon_svg_path: Option<PathBuf> = if is_dir {
            icon_theme
                .resolve_folder_icon_path(&display_name, is_expanded, false, mode)
                .cloned()
        } else {
            icon_theme
                .resolve_file_icon_path(&display_name, mode)
                .cloned()
        };
        let inline_svg_bytes: Option<Arc<Vec<u8>>> = icon_svg_path
            .as_deref()
            .and_then(|path: &Path| icon_theme.lookup_inline_svg(path).cloned());
        let dimmed_icon: bool = git_status.is_dimmed();
        let row_icon_cache: RefCell<Option<(u32, Option<VscodeRasterIcon>)>> = RefCell::new(None);
        let icon_style: Style = style! {
            Width::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Height::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Space::Margin(Edges::new(0.0, VSCODE_EXPLORER_ICON_GAP, 0.0, 0.0))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
        };
        let fallback_icon_fg: Color = if dimmed_icon {
            palette.get_git_ignored()
        } else {
            vscode_semantic_fallback_color(&display_name, is_dir, palette.get_chevron_fg())
        };
        let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
            let target_px: u32 = resolve_vscode_icon_raster_px(
                bounds.get_width().min(bounds.get_height()),
                dl.get_scale_factor(),
            );
            let cached_icon: Option<VscodeRasterIcon> = {
                let mut hit: Option<Option<VscodeRasterIcon>> = None;
                if let Ok(guard) = row_icon_cache.try_borrow()
                    && let Some((cached_px, ref icon_opt)) = *guard
                    && cached_px == target_px
                {
                    hit = Some(icon_opt.clone());
                }
                if let Some(found) = hit {
                    found
                } else {
                    let built: Option<VscodeRasterIcon> = if let Some(ref bytes) = inline_svg_bytes
                    {
                        let hint_path: &Path =
                            icon_svg_path.as_deref().unwrap_or_else(|| Path::new(""));
                        rasterize_vscode_inline_svg_for_mode(
                            hint_path,
                            bytes.as_slice(),
                            target_px,
                            dimmed_icon,
                            mode,
                        )
                    } else {
                        icon_svg_path.as_deref().and_then(|path: &Path| {
                            VscodeIconTheme::rasterize_svg_icon_for_mode(
                                path,
                                target_px,
                                dimmed_icon,
                                mode,
                            )
                        })
                    };
                    if let Ok(mut guard) = row_icon_cache.try_borrow_mut() {
                        *guard = Some((target_px, built.clone()));
                    }
                    built
                }
            };
            if let Some(icon) = cached_icon {
                dl.push(DrawCommand::SharedImage {
                    rect: bounds,
                    width: icon.get_width(),
                    height: icon.get_height(),
                    pixels: icon.get_pixels().clone(),
                    radius: CornerRadius::all(0.0),
                    opacity: 1.0,
                });
            } else {
                draw_vscode_fallback_icon(is_dir, is_expanded, bounds, dl, fallback_icon_fg);
            }
        };
        let label_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(VSCODE_EXPLORER_FONT_SIZE))
            Text::Weight(FontWeight::Normal)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::None)
            Text::Color(label_fg)
        };
        let a11y_item_label: String = display_name.clone();
        let label_node: NodeId = view! {
            text {
                style: label_style
                { display_name }
            }
        };
        let parent_node_opt: Option<NodeId> = if parent_dir.is_empty() {
            None
        } else {
            let parent_style: Style = style! {
                Text::Size(Length::Number(VSCODE_EXPLORER_HEADER_FONT_SIZE))
                Text::Weight(FontWeight::Normal)
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::SelectMode(TextSelectMode::None)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Margin(Edges::new(0.0, 4.0, 0.0, 6.0))
                Text::Color(palette.get_muted_fg())
            };
            Some(view! {
                text {
                    style: parent_style
                    { parent_dir }
                }
            })
        };
        let git_trailing_opt: Option<NodeId> = if is_dir && git_status.has_folder_dot() {
            let raw_git_col: Color = palette.color_for_git_status(git_status);
            let dot_col: Color = blend_over(
                Color::rgba(
                    raw_git_col.get_red(),
                    raw_git_col.get_green(),
                    raw_git_col.get_blue(),
                    VSCODE_EXPLORER_DOT_ALPHA,
                ),
                effective_row_bg,
            );
            let dot_style: Style = style! {
                Width::Size(Length::Number(VSCODE_EXPLORER_BADGE_SLOT_W))
                Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT))
                Flex::Shrink(FlexFactor::None)
            };
            let paint_dot = move |bounds: Rect, dl: &mut DisplayList| {
                dl.push(DrawCommand::Circle {
                    center: Point::new(
                        bounds.get_x() + bounds.get_width() - 5.0,
                        bounds.get_y() + bounds.get_height() * 0.5,
                    ),
                    radius: VSCODE_EXPLORER_DOT_SIZE * 0.5,
                    color: dot_col,
                });
            };
            Some(view! {
                canvas {
                    style: dot_style
                    painter: paint_dot
                }
            })
        } else if !is_dir {
            git_status.badge_label().map(|badge_str: &'static str| {
                let badge_col: Color = palette.color_for_git_status(git_status);
                let badge_style: Style = style! {
                    Width::Min(Length::Number(VSCODE_EXPLORER_BADGE_SLOT_W))
                    Text::Size(Length::Number(VSCODE_EXPLORER_BADGE_FONT_SIZE))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Align(TextAlign::Right)
                    Text::SelectMode(TextSelectMode::None)
                    Flex::Shrink(FlexFactor::None)
                    Text::Color(badge_col)
                };
                view! {
                    text {
                        style: badge_style
                        { badge_str }
                    }
                }
            })
        } else {
            None
        };
        let click_cb: OnClick = on_row_click.clone();
        let click_path: String = rel_path;
        let on_click = move |_event: &Event| {
            click_cb(&click_path, is_dir);
        };
        let row_id: NodeId = match (parent_node_opt, git_trailing_opt) {
            (Some(parent_node), Some(git_node)) => view! {
                row {
                    style: row_style
                    on_click: on_click
                    canvas {
                        style: indent_style
                        painter: paint_guides
                    }
                    { chevron_node }
                    canvas {
                        style: icon_style
                        painter: paint_icon
                    }
                    { label_node }
                    { parent_node }
                    { git_node }
                }
            },
            (Some(parent_node), None) => view! {
                row {
                    style: row_style
                    on_click: on_click
                    canvas {
                        style: indent_style
                        painter: paint_guides
                    }
                    { chevron_node }
                    canvas {
                        style: icon_style
                        painter: paint_icon
                    }
                    { label_node }
                    { parent_node }
                }
            },
            (None, Some(git_node)) => view! {
                row {
                    style: row_style
                    on_click: on_click
                    canvas {
                        style: indent_style
                        painter: paint_guides
                    }
                    { chevron_node }
                    canvas {
                        style: icon_style
                        painter: paint_icon
                    }
                    { label_node }
                    { git_node }
                }
            },
            (None, None) => view! {
                row {
                    style: row_style
                    on_click: on_click
                    canvas {
                        style: indent_style
                        painter: paint_guides
                    }
                    { chevron_node }
                    canvas {
                        style: icon_style
                        painter: paint_icon
                    }
                    { label_node }
                }
            },
        };
        let mut row_a11y: A11yProps = A11yProps::new(A11yRole::TreeItem, a11y_item_label);
        let _: &mut A11yProps = row_a11y.set_selected(Some(is_selected));
        if is_dir {
            let _: &mut A11yProps = row_a11y.set_expanded(Some(is_expanded));
        }
        let mut hov_paint: PaintStyle = row_style.get_paint();
        let _: &mut PaintStyle = hov_paint.set_background(Some(palette.get_hover_bg()));
        scene_handle.with_write(
            |tree: &mut SceneTree| {
                if let Some(scene_node) = tree.get_node_mut(row_id) {
                    let _: &mut SceneNode = scene_node.set_hover_style(Some(hov_paint));
                    let _: &mut SceneNode = scene_node.set_a11y(Some(row_a11y));
                    let _: &mut InteractionState =
                        scene_node.get_mut_interaction().set_focusable(true);
                }
            },
            (),
        );
        out.push(row_id);
    }
    out
}

/// Recursively collects every directory path inside a hierarchical `EuvFileTreeNode` slice.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Hierarchical file tree nodes.
///
/// # Returns
///
/// - `BTreeSet<String>` - Sorted set of all directory relative paths.
#[must_use]
pub(crate) fn collect_file_tree_dir_paths(nodes: &[EuvFileTreeNode]) -> BTreeSet<String> {
    let mut dirs: BTreeSet<String> = BTreeSet::new();
    collect_file_tree_dir_paths_rec(nodes, &mut dirs);
    dirs
}

/// Recursive helper accumulating directory relative paths into `out`.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Sibling tree nodes.
/// - `&mut BTreeSet<String>` - Destination directory path set.
pub(crate) fn collect_file_tree_dir_paths_rec(
    nodes: &[EuvFileTreeNode],
    out: &mut BTreeSet<String>,
) {
    for node in nodes {
        if node.get_is_dir() {
            let _: bool = out.insert(node.get_path().clone());
            collect_file_tree_dir_paths_rec(node.get_children(), out);
        }
    }
}

/// Collects only the top-level directory paths used as the default initial expanded state for `EuvFileExplorer`.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Top-level tree nodes.
///
/// # Returns
///
/// - `BTreeSet<String>` - Set containing top-level directory paths.
#[must_use]
pub(crate) fn collect_top_level_dir_paths(nodes: &[EuvFileTreeNode]) -> BTreeSet<String> {
    let mut dirs: BTreeSet<String> = BTreeSet::new();
    for node in nodes {
        if node.get_is_dir() {
            let _: bool = dirs.insert(node.get_path().clone());
        }
    }
    dirs
}

/// Computes the aggregate directory/file entry counts `(dirs, files)` across a hierarchical file tree.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Hierarchical file tree nodes.
///
/// # Returns
///
/// - `(usize, usize)` - Tuple `(directory_count, file_count)`.
#[must_use]
pub(crate) fn count_file_tree_entries(nodes: &[EuvFileTreeNode]) -> (usize, usize) {
    let mut dir_count: usize = 0;
    let mut file_count: usize = 0;
    for node in nodes {
        if node.get_is_dir() {
            dir_count += 1;
            let (child_dirs, child_files): (usize, usize) =
                count_file_tree_entries(node.get_children());
            dir_count += child_dirs;
            file_count += child_files;
        } else {
            file_count += 1;
        }
    }
    (dir_count, file_count)
}

/// Computes the effective Git decoration status of a node by propagating highest-priority active child statuses upward.
///
/// # Arguments
///
/// - `&EuvFileTreeNode` - File or directory node to evaluate.
///
/// # Returns
///
/// - `VscodeGitStatus` - Effective Git status including propagated descendant changes.
#[must_use]
pub(crate) fn compute_effective_tree_git_status(node: &EuvFileTreeNode) -> VscodeGitStatus {
    let mut status: VscodeGitStatus = node.get_git_status();
    if node.get_is_dir() {
        for child in node.get_children() {
            let child_status: VscodeGitStatus = compute_effective_tree_git_status(child);
            if child_status.has_folder_dot() {
                status = status.merge_child(child_status);
            }
        }
    }
    status
}

/// Extracts the parent directory portion of a POSIX relative path for filtered search results.
///
/// # Arguments
///
/// - `&str` - Workspace-relative POSIX path.
///
/// # Returns
///
/// - `String` - Parent directory path, or empty string for top-level entries.
#[must_use]
pub(crate) fn extract_parent_dir_posix(rel_path: &str) -> String {
    match rel_path.rsplit_once('/') {
        Some((parent, _)) => parent.to_string(),
        None => String::new(),
    }
}

/// Flattens a hierarchical `EuvFileTreeNode` slice into visible `EuvVscodeExplorerRow` items respecting `expanded_dirs` and optional case-insensitive `filter_query`.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Hierarchical root file tree nodes.
/// - `&BTreeSet<String>` - Set of currently expanded directory relative paths.
/// - `&str` - Live filename/path filter query (empty displays the full collapsible tree).
///
/// # Returns
///
/// - `Vec<EuvVscodeExplorerRow>` - Ordered visible rows ready for `mount_vscode_explorer_rows`.
#[must_use]
pub(crate) fn flatten_file_tree_nodes(
    nodes: &[EuvFileTreeNode],
    expanded_dirs: &BTreeSet<String>,
    filter_query: &str,
) -> Vec<EuvVscodeExplorerRow> {
    let trimmed_query: &str = filter_query.trim();
    let mut out: Vec<EuvVscodeExplorerRow> = Vec::new();
    if trimmed_query.is_empty() {
        flatten_tree_unfiltered_rec(nodes, 0, expanded_dirs, &mut out);
    } else {
        flatten_tree_filtered_rec(nodes, trimmed_query, &mut out);
    }
    out
}

/// Recursive helper flattening visible nodes when no filter query is active.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Sibling tree nodes at `depth`.
/// - `usize` - Current visual indentation depth.
/// - `&BTreeSet<String>` - Set of expanded directory paths.
/// - `&mut Vec<EuvVscodeExplorerRow>` - Destination row list.
pub(crate) fn flatten_tree_unfiltered_rec(
    nodes: &[EuvFileTreeNode],
    depth: usize,
    expanded_dirs: &BTreeSet<String>,
    out: &mut Vec<EuvVscodeExplorerRow>,
) {
    for node in nodes {
        let is_dir: bool = node.get_is_dir();
        let is_expanded: bool = is_dir && expanded_dirs.contains(node.get_path().as_str());
        let git_status: VscodeGitStatus = compute_effective_tree_git_status(node);
        out.push(EuvVscodeExplorerRow::new(
            node.get_path().clone(),
            node.get_name().clone(),
            String::new(),
            depth,
            is_dir,
            is_expanded,
            git_status,
        ));
        if is_expanded {
            flatten_tree_unfiltered_rec(node.get_children(), depth + 1, expanded_dirs, out);
        }
    }
}

/// Recursive helper flattening matching entries across all nesting depths when a live filter query is active.
///
/// # Arguments
///
/// - `&[EuvFileTreeNode]` - Sibling tree nodes.
/// - `&str` - Trimmed non-empty search query.
/// - `&mut Vec<EuvVscodeExplorerRow>` - Destination flat match list with muted parent paths.
pub(crate) fn flatten_tree_filtered_rec(
    nodes: &[EuvFileTreeNode],
    query: &str,
    out: &mut Vec<EuvVscodeExplorerRow>,
) {
    for node in nodes {
        let is_dir: bool = node.get_is_dir();
        let name_matches: bool = contains_ascii_ignore_case(node.get_name(), query)
            || contains_ascii_ignore_case(node.get_path(), query);
        if !is_dir && name_matches {
            out.push(EuvVscodeExplorerRow::new(
                node.get_path().clone(),
                node.get_name().clone(),
                extract_parent_dir_posix(node.get_path()),
                0,
                false,
                false,
                node.get_git_status(),
            ));
        }
        if is_dir {
            if name_matches && node.get_children().is_empty() {
                out.push(EuvVscodeExplorerRow::new(
                    node.get_path().clone(),
                    node.get_name().clone(),
                    extract_parent_dir_posix(node.get_path()),
                    0,
                    true,
                    false,
                    compute_effective_tree_git_status(node),
                ));
            }
            flatten_tree_filtered_rec(node.get_children(), query, out);
        }
    }
}
