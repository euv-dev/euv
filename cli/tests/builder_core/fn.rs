use super::*;

fn make_temp_test_dir(tag: &str) -> PathBuf {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|dur: Duration| dur.as_nanos())
        .unwrap_or(0);
    let pid: u32 = process::id();
    let dir: PathBuf = env::temp_dir().join(format!("euv-builder-core-{tag}-{pid}-{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn codecs_round_trip_crc32_adler32_deflate_zlib_and_gzip() {
    assert_eq!(crc32_bytes(b"123456789"), 0xCBF4_3926);
    assert_eq!(adler32_bytes(b"Wikipedia"), 0x11E6_0398);
    let empty_deflated: Vec<u8> = deflate_compress(&[]);
    assert_eq!(
        deflate_decompress(&empty_deflated).unwrap(),
        Vec::<u8>::new()
    );
    let repetitive: Vec<u8> = b"euv-native-cross-platform-rust-ui-zero-vdom-".repeat(256);
    let deflated: Vec<u8> = deflate_compress(&repetitive);
    assert!(deflated.len() < repetitive.len() / 4);
    assert_eq!(deflate_decompress(&deflated).unwrap(), repetitive);
    let zlib_bytes: Vec<u8> = zlib_compress(&repetitive);
    assert_eq!(zlib_decompress(&zlib_bytes).unwrap(), repetitive);
    let gzip_bytes: Vec<u8> = gzip_compress(&repetitive);
    assert_eq!(&gzip_bytes[0..3], &[0x1F, 0x8B, 0x08]);
    assert_eq!(Cli::gzip_decompress(&gzip_bytes).unwrap(), repetitive);
    let mut pseudo_random: Vec<u8> = Vec::with_capacity(2048);
    let mut seed: u32 = 0x1234_5678;
    let mut idx: usize = 0;
    while idx < 2048 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        pseudo_random.push((seed >> 24) as u8);
        idx += 1;
    }
    let zlib_rand: Vec<u8> = zlib_compress(&pseudo_random);
    assert_eq!(zlib_decompress(&zlib_rand).unwrap(), pseudo_random);
    let gzip_rand: Vec<u8> = gzip_compress(&pseudo_random);
    assert_eq!(Cli::gzip_decompress(&gzip_rand).unwrap(), pseudo_random);
}

fn compute_laplacian_sharpness(image: &RgbaImage) -> f64 {
    let w: usize = image.get_width() as usize;
    let h: usize = image.get_height() as usize;
    let px: &[u8] = image.get_pixels();
    let mut luma: Vec<f64> = vec![0.0; w * h];
    let mut idx: usize = 0;
    while idx < w * h {
        let off: usize = idx * 4;
        let a: f64 = f64::from(px[off + 3]) / 255.0;
        luma[idx] = (0.299 * f64::from(px[off])
            + 0.587 * f64::from(px[off + 1])
            + 0.114 * f64::from(px[off + 2]))
            * a;
        idx += 1;
    }
    let mut acc: f64 = 0.0;
    let mut count: usize = 0;
    let mut y: usize = 1;
    while y + 1 < h {
        let mut x: usize = 1;
        while x + 1 < w {
            let center: f64 = luma[y * w + x];
            let lap: f64 = 4.0 * center
                - luma[(y - 1) * w + x]
                - luma[(y + 1) * w + x]
                - luma[y * w + x - 1]
                - luma[y * w + x + 1];
            acc += lap.abs();
            count += 1;
            x += 1;
        }
        y += 1;
    }
    if count == 0 {
        0.0
    } else {
        acc / (count as f64)
    }
}

#[test]
fn icon_brand_png_ico_and_icns_round_trip_and_headers() {
    let brand_png: Vec<u8> = default_brand_logo_png_bytes().unwrap();
    assert_eq!(
        &brand_png[0..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );
    let decoded: RgbaImage = decode_png_rgba(&brand_png).unwrap();
    assert_eq!(decoded.get_width(), 1024);
    assert_eq!(decoded.get_height(), 1024);
    assert_eq!(decoded.get_pixels().len(), 1024 * 1024 * 4);
    assert!(
        decoded
            .get_pixels()
            .iter()
            .any(|byte_val: &u8| *byte_val > 0)
    );
    let hd_256: RgbaImage = resize_rgba(&decoded, 256, 256);
    let blurry_96: RgbaImage = resize_rgba(&decoded, 96, 96);
    let upscaled_blur_256: RgbaImage = resize_rgba(&blurry_96, 256, 256);
    let hd_sharpness: f64 = compute_laplacian_sharpness(&hd_256);
    let blur_sharpness: f64 = compute_laplacian_sharpness(&upscaled_blur_256);
    assert!(hd_sharpness > blur_sharpness * 1.45);
    let uri_payload: &str = DEFAULT_BRAND_LOGO_DATA_URI
        .strip_prefix(PNG_DATA_URI_PREFIX)
        .unwrap();
    let uri_png: Vec<u8> = Cli::decode_base64(uri_payload).unwrap();
    let uri_img: RgbaImage = decode_png_rgba(&uri_png).unwrap();
    assert_eq!(uri_img.get_width(), 192);
    assert_eq!(uri_img.get_height(), 192);
    let small: RgbaImage = resize_rgba(&decoded, 48, 48);
    assert_eq!(small.get_width(), 48);
    assert_eq!(small.get_height(), 48);
    let small_png: Vec<u8> = encode_png_rgba(&small);
    let small_back: RgbaImage = decode_png_rgba(&small_png).unwrap();
    assert_eq!(small_back.get_width(), 48);
    assert_eq!(small_back.get_height(), 48);
    assert_eq!(small_back.get_pixels(), small.get_pixels());
    let large: RgbaImage = resize_rgba(&decoded, 180, 180);
    let large_png: Vec<u8> = encode_png_rgba(&large);
    let large_back: RgbaImage = decode_png_rgba(&large_png).unwrap();
    assert_eq!(large_back.get_width(), 180);
    assert_eq!(large_back.get_height(), 180);
    let ico_bytes: Vec<u8> = encode_ico_from_rgba(&decoded);
    assert_eq!(&ico_bytes[0..6], &[0, 0, 1, 0, 7, 0]);
    let expected_dims: [u8; 7] = [16, 24, 32, 48, 64, 128, 0];
    let expected_sizes: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
    let mut frame_idx: usize = 0;
    while frame_idx < 7 {
        let dir_off: usize = 6 + frame_idx * 16;
        assert_eq!(ico_bytes[dir_off], expected_dims[frame_idx]);
        assert_eq!(ico_bytes[dir_off + 1], expected_dims[frame_idx]);
        let frame_len: usize = u32::from_le_bytes([
            ico_bytes[dir_off + 8],
            ico_bytes[dir_off + 9],
            ico_bytes[dir_off + 10],
            ico_bytes[dir_off + 11],
        ]) as usize;
        let frame_off: usize = u32::from_le_bytes([
            ico_bytes[dir_off + 12],
            ico_bytes[dir_off + 13],
            ico_bytes[dir_off + 14],
            ico_bytes[dir_off + 15],
        ]) as usize;
        let frame_slice: &[u8] = &ico_bytes[frame_off..frame_off + frame_len];
        let frame_img: RgbaImage = decode_png_rgba(frame_slice).unwrap();
        assert_eq!(frame_img.get_width(), expected_sizes[frame_idx]);
        assert_eq!(frame_img.get_height(), expected_sizes[frame_idx]);
        frame_idx += 1;
    }
    let icns_bytes: Vec<u8> = encode_icns_from_rgba(&decoded);
    assert_eq!(&icns_bytes[0..4], b"icns");
    let total_len: usize =
        u32::from_be_bytes([icns_bytes[4], icns_bytes[5], icns_bytes[6], icns_bytes[7]]) as usize;
    assert_eq!(total_len, icns_bytes.len());
    let mut cursor: usize = 8;
    let mut found_chunks: Vec<([u8; 4], u32)> = Vec::new();
    while cursor < icns_bytes.len() {
        let tag: [u8; 4] = [
            icns_bytes[cursor],
            icns_bytes[cursor + 1],
            icns_bytes[cursor + 2],
            icns_bytes[cursor + 3],
        ];
        let chunk_len: usize = u32::from_be_bytes([
            icns_bytes[cursor + 4],
            icns_bytes[cursor + 5],
            icns_bytes[cursor + 6],
            icns_bytes[cursor + 7],
        ]) as usize;
        let payload: &[u8] = &icns_bytes[cursor + 8..cursor + chunk_len];
        assert_eq!(
            &payload[0..8],
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
        );
        let chunk_img: RgbaImage = decode_png_rgba(payload).unwrap();
        assert_eq!(chunk_img.get_width(), chunk_img.get_height());
        found_chunks.push((tag, chunk_img.get_width()));
        cursor += chunk_len;
    }
    assert_eq!(found_chunks.as_slice(), &ICNS_ICON_SPECS);
    let temp_dir: PathBuf = make_temp_test_dir("icons");
    let android_res: PathBuf = temp_dir.join("res");
    let android_icons: Vec<PathBuf> = Cli::write_android_mipmap_icons(&android_res, None).unwrap();
    assert_eq!(android_icons.len(), 18);
    let fg_xxx: RgbaImage = decode_png_rgba(
        &fs::read(android_res.join("mipmap-xxxhdpi/ic_launcher_foreground.png")).unwrap(),
    )
    .unwrap();
    assert_eq!(fg_xxx.get_width(), 432);
    assert_eq!(fg_xxx.get_height(), 432);
    assert_eq!(fg_xxx.get_pixels()[3], 0);
    let round_xxx: RgbaImage = decode_png_rgba(
        &fs::read(android_res.join("mipmap-xxxhdpi/ic_launcher_round.png")).unwrap(),
    )
    .unwrap();
    assert_eq!(round_xxx.get_width(), 192);
    assert_eq!(round_xxx.get_height(), 192);
    assert_eq!(round_xxx.get_pixels()[3], 0);
    let adaptive_xml: String =
        fs::read_to_string(android_res.join("mipmap-anydpi-v26/ic_launcher.xml")).unwrap();
    assert!(adaptive_xml.contains("<adaptive-icon"));
    assert!(adaptive_xml.contains("@color/euv_ic_launcher_bg"));
    assert!(adaptive_xml.contains("@mipmap/ic_launcher_foreground"));
    assert!(
        android_res
            .join("mipmap-anydpi-v26/ic_launcher_round.xml")
            .is_file()
    );
    let bg_xml: String =
        fs::read_to_string(android_res.join("values/ic_launcher_background.xml")).unwrap();
    assert!(bg_xml.contains("#FFFFFF"));
    assert!(!bg_xml.contains("#09090B"));
    let ios_dir: PathBuf = temp_dir.join("ios");
    let ios_icons: Vec<PathBuf> = Cli::write_ios_bundle_icons(&ios_dir, None).unwrap();
    assert_eq!(ios_icons.len(), 5);
    for &(name, expected_dim) in IOS_BUNDLE_ICON_SPECS.iter() {
        let raw_ios: Vec<u8> = fs::read(ios_dir.join(name)).unwrap();
        assert_eq!(raw_ios[25], 2);
        let ios_img: RgbaImage = decode_png_rgba(&raw_ios).unwrap();
        assert_eq!(ios_img.get_width(), expected_dim);
        assert_eq!(ios_img.get_height(), expected_dim);
        assert_eq!(ios_img.get_pixels()[3], 255);
    }
    let web_dir: PathBuf = temp_dir.join("web");
    let web_icons: Vec<PathBuf> = write_web_icons(&web_dir, None).unwrap();
    assert_eq!(web_icons.len(), 7);
    let web_192: RgbaImage =
        decode_png_rgba(&fs::read(web_dir.join("icon-192.png")).unwrap()).unwrap();
    assert_eq!(web_192.get_width(), 192);
    let web_512: RgbaImage =
        decode_png_rgba(&fs::read(web_dir.join("icon-512.png")).unwrap()).unwrap();
    assert_eq!(web_512.get_width(), 512);
    let linux_dir: PathBuf = temp_dir.join("linux");
    let linux_icons: Vec<PathBuf> = write_linux_desktop_icons(&linux_dir, None).unwrap();
    assert_eq!(linux_icons.len(), 8);
    for &size in LINUX_HICOLOR_ICON_SIZES.iter() {
        let hicolor_path: PathBuf =
            linux_dir.join(format!("share/icons/hicolor/{size}x{size}/apps/euv.png"));
        let hicolor_img: RgbaImage = decode_png_rgba(&fs::read(&hicolor_path).unwrap()).unwrap();
        assert_eq!(hicolor_img.get_width(), size);
        assert_eq!(hicolor_img.get_height(), size);
    }
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn zip_stored_and_deflate_append_and_tar_gz_structure() {
    let temp_dir: PathBuf = make_temp_test_dir("archives");
    let zip_path: PathBuf = temp_dir.join("sample.apk");
    let dex_bytes: Vec<u8> = b"dex\n035\0".repeat(32);
    let text_bytes: Vec<u8> = b"euv-compressible-manifest-line\n".repeat(64);
    let entries: Vec<ZipEntryInput> = vec![
        ZipEntryInput::new(
            "classes.dex".to_string(),
            dex_bytes.clone(),
            true,
            ARCHIVE_DEFAULT_FILE_MODE,
        ),
        ZipEntryInput::new(
            "assets/notes.txt".to_string(),
            text_bytes.clone(),
            false,
            ARCHIVE_DEFAULT_FILE_MODE,
        ),
    ];
    let zip_size: u64 = write_zip_entries(&zip_path, &entries).unwrap();
    assert!(zip_size > 64);
    let raw_zip: Vec<u8> = fs::read(&zip_path).unwrap();
    assert_eq!(&raw_zip[0..4], b"PK\x03\x04");
    let first_method: u16 = u16::from_le_bytes([raw_zip[8], raw_zip[9]]);
    assert_eq!(first_method, 0);
    let so_bytes: Vec<u8> = b"\x7fELF-arm64-so-payload".repeat(16);
    let appended: Vec<ZipEntryInput> = vec![ZipEntryInput::new(
        "lib/arm64-v8a/libeuv_android_host.so".to_string(),
        so_bytes.clone(),
        true,
        ARCHIVE_EXECUTABLE_FILE_MODE,
    )];
    let updated_size: u64 = Cli::append_entries_to_zip(&zip_path, &appended).unwrap();
    assert!(updated_size > zip_size);
    let updated_raw: Vec<u8> = fs::read(&zip_path).unwrap();
    let eocd_start: usize = updated_raw.len() - 22;
    assert_eq!(&updated_raw[eocd_start..eocd_start + 4], b"PK\x05\x06");
    let total_entries: u16 =
        u16::from_le_bytes([updated_raw[eocd_start + 10], updated_raw[eocd_start + 11]]);
    assert_eq!(total_entries, 3);
    let stage_dir: PathBuf = temp_dir.join("bundle");
    fs::create_dir_all(stage_dir.join("nested")).unwrap();
    fs::write(stage_dir.join("Info.plist"), b"<plist/>").unwrap();
    fs::write(stage_dir.join("nested/data.txt"), b"hello-tar-gz").unwrap();
    let tgz_path: PathBuf = temp_dir.join("EuvShowcase.tar.gz");
    let tgz_size: u64 =
        archive_directory_to_tar_gz(&stage_dir, &tgz_path, Some("EuvShowcase.app")).unwrap();
    assert!(tgz_size > 32);
    let gz_raw: Vec<u8> = fs::read(&tgz_path).unwrap();
    let tar_raw: Vec<u8> = Cli::gzip_decompress(&gz_raw).unwrap();
    assert_eq!(tar_raw.len() % 512, 0);
    assert_eq!(&tar_raw[257..263], b"ustar\0");
    let first_name_end: usize = tar_raw[..100]
        .iter()
        .position(|byte_val: &u8| *byte_val == 0)
        .unwrap_or(100);
    let first_name: &str = from_utf8(&tar_raw[..first_name_end]).unwrap();
    assert_eq!(first_name, "EuvShowcase.app/Info.plist");
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn release_manifest_writes_verifies_and_detects_tampering() {
    assert!(is_valid_numeric_semver("0.49.4"));
    assert!(is_valid_numeric_semver("1.0.0"));
    assert!(!is_valid_numeric_semver("01.0.0"));
    assert!(!is_valid_numeric_semver("0.49.4-rc1"));
    assert!(!is_valid_numeric_semver("1.2"));
    assert!(is_safe_release_relative_path("index.html"));
    assert!(is_safe_release_relative_path("assets/logo.png"));
    assert!(!is_safe_release_relative_path(""));
    assert!(!is_safe_release_relative_path("../escape.txt"));
    assert!(!is_safe_release_relative_path("euv-release.json"));
    assert!(!is_safe_release_relative_path(".nojekyll"));
    assert!(!is_safe_release_relative_path("bad\\path"));
    let temp_dir: PathBuf = make_temp_test_dir("manifest");
    fs::write(temp_dir.join("index.html"), b"<html>ok</html>").unwrap();
    fs::write(temp_dir.join("app.wasm"), b"\0asm\x01\0\0\0").unwrap();
    fs::write(temp_dir.join(".nojekyll"), b"").unwrap();
    let written: ReleaseAssetManifest = write_release_manifest(&temp_dir, "0.49.4").unwrap();
    assert_eq!(written.get_format(), 1);
    assert_eq!(written.get_version(), "0.49.4");
    assert_eq!(written.get_files().len(), 2);
    assert_eq!(written.get_files()[0].get_path(), "app.wasm");
    assert_eq!(written.get_files()[1].get_path(), "index.html");
    let verified: ReleaseAssetManifest =
        verify_release_manifest(&temp_dir, Some("0.49.4"), &["index.html", "app.wasm"]).unwrap();
    assert_eq!(verified, written);
    assert!(verify_release_manifest(&temp_dir, Some("0.50.0"), &["index.html"]).is_err());
    assert!(verify_release_manifest(&temp_dir, Some("0.49.4"), &["missing.png"]).is_err());
    fs::write(temp_dir.join("index.html"), b"<html>tampered!</html>").unwrap();
    assert!(verify_release_manifest(&temp_dir, Some("0.49.4"), &["index.html"]).is_err());
    fs::write(temp_dir.join("index.html"), b"<html>XX</html>").unwrap();
    assert!(verify_release_manifest(&temp_dir, Some("0.49.4"), &["index.html"]).is_err());
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn ai_schema_scanner_detects_v1_v2_and_passes_clean_artifacts() {
    let clean_bytes: &[u8] = b"\0asm\x01\0\0\0release-production-payload";
    assert_eq!(scan_bytes_for_ai_schema(clean_bytes), (0, 0));
    let dirty_bytes: &[u8] =
        b"header euv.ai.schema.v1 middle euv.ai.schema.v2 tail euv.ai.schema.v1";
    assert_eq!(scan_bytes_for_ai_schema(dirty_bytes), (2, 1));
    let temp_dir: PathBuf = make_temp_test_dir("ai-scan");
    let clean_path: PathBuf = temp_dir.join("clean.wasm");
    let dirty_path: PathBuf = temp_dir.join("dirty.wasm");
    fs::write(&clean_path, clean_bytes).unwrap();
    fs::write(&dirty_path, dirty_bytes).unwrap();
    let clean_report: AiSchemaScanReport = verify_no_ai_schema_leak(&clean_path).unwrap();
    assert_eq!(clean_report.get_total_matches(), 0);
    let dirty_report: AiSchemaScanReport = scan_file_for_ai_schema(&dirty_path).unwrap();
    assert_eq!(dirty_report.get_v1_matches(), 2);
    assert_eq!(dirty_report.get_v2_matches(), 1);
    assert_eq!(dirty_report.get_total_matches(), 3);
    assert!(verify_no_ai_schema_leak(&dirty_path).is_err());
    let extra_markers: [&[u8]; 6] = [
        b"euv-verify-protocol",
        b"euv-display-snapshot",
        b"euv-event-trace",
        b"euv-runtime-telemetry",
        b"__euvAiProtocol",
        b"euv_ai_protocol_dispatch",
    ];
    for (idx, marker) in extra_markers.iter().enumerate() {
        let marker_path: PathBuf = temp_dir.join(format!("extra-{idx}.wasm"));
        fs::write(&marker_path, marker).unwrap();
        let report: AiSchemaScanReport = scan_file_for_ai_schema(&marker_path).unwrap();
        assert_eq!(report.get_v1_matches(), 0);
        assert_eq!(report.get_v2_matches(), 0);
        assert_eq!(report.get_total_matches(), 1);
        assert!(verify_no_ai_schema_leak(&marker_path).is_err());
    }
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn web_zero_js_packaging_preserves_css_preload_export_stripping_and_404_parity() {
    assert_eq!(normalize_web_asset_base(""), "./");
    assert_eq!(normalize_web_asset_base("."), "./");
    assert_eq!(normalize_web_asset_base("./"), "./");
    assert_eq!(normalize_web_asset_base("/"), "/");
    assert_eq!(normalize_web_asset_base("/euv"), "/euv/");
    assert_eq!(normalize_web_asset_base("demo/sub/"), "./demo/sub/");
    let flags: String = build_web_rustflags(Some("-C opt-level=3"), false);
    assert!(flags.contains("-C opt-level=3"));
    assert!(flags.contains("target-feature=+bulk-memory"));
    assert!(flags.contains("getrandom_backend=\"wasm_js\""));
    assert!(!flags.contains("target-feature=+simd128"));
    let simd_opt_in: String = build_web_rustflags(Some("-C opt-level=3"), true);
    assert!(simd_opt_in.contains("target-feature=+simd128"));
    let simd_existing: String = build_web_rustflags(Some("-C target-feature=+simd128"), false);
    assert!(simd_existing.contains("target-feature=+simd128"));
    assert!(!WebBuildConfig::default().get_simd128());
    assert!(WEB_SHELL_BOOT_BODY.contains("WebAssembly.compileStreaming"));
    assert!(WEB_SHELL_BOOT_BODY.contains("WebAssembly.compile(ab)"));
    let temp_dir: PathBuf = make_temp_test_dir("web-pack");
    let missing_wasm: PathBuf = temp_dir.join("missing.wasm");
    let opt_tmp: PathBuf = temp_dir.join("missing.opt.wasm");
    assert!(!run_optional_wasm_opt(&missing_wasm, &opt_tmp, true));
    assert!(!run_optional_wasm_opt(&missing_wasm, &opt_tmp, false));
    fs::write(
        temp_dir.join("euv_showcase_bg.wasm"),
        b"\0asm\x01\0\0\0clean",
    )
    .unwrap();
    let sample_glue: &str = "export async function __wbg_init(module_or_path) {\n  if (typeof module_or_path === 'undefined') {\n    module_or_path = new URL('euv_showcase_bg.wasm', import.meta.url);\n  }\n}\nexport { initSync };\nexport default __wbg_init;\n";
    fs::write(temp_dir.join("euv_showcase.js"), sample_glue).unwrap();
    fs::write(temp_dir.join("euv_showcase.d.ts"), b"export {};").unwrap();
    fs::write(temp_dir.join("package.json"), b"{}").unwrap();
    let manifest: ReleaseAssetManifest =
        package_web_bundle_directory(&temp_dir, "Euv Studio", "./", "0.49.4", None, true).unwrap();
    assert_eq!(manifest.get_version(), "0.49.4");
    assert!(!temp_dir.join("euv_showcase.js").exists());
    assert!(!temp_dir.join("euv_showcase.d.ts").exists());
    assert!(!temp_dir.join("package.json").exists());
    assert!(temp_dir.join(".nojekyll").is_file());
    assert!(temp_dir.join("favicon.png").is_file());
    assert!(temp_dir.join("apple-touch-icon.png").is_file());
    assert!(temp_dir.join("icon-64.png").is_file());
    assert!(temp_dir.join("icon-180.png").is_file());
    assert!(temp_dir.join("icon-192.png").is_file());
    assert!(temp_dir.join("icon-512.png").is_file());
    assert!(temp_dir.join("manifest.webmanifest").is_file());
    let pwa_manifest: String = fs::read_to_string(temp_dir.join("manifest.webmanifest")).unwrap();
    assert!(pwa_manifest.contains("icon-192.png"));
    assert!(pwa_manifest.contains("icon-512.png"));
    let index_html: String = fs::read_to_string(temp_dir.join("index.html")).unwrap();
    let fallback_html: String = fs::read_to_string(temp_dir.join("404.html")).unwrap();
    assert_eq!(index_html, fallback_html);
    assert!(index_html.contains("rel=\"manifest\" href=\"./manifest.webmanifest\""));
    assert!(
        index_html
            .contains("rel=\"apple-touch-icon\" sizes=\"180x180\" href=\"./apple-touch-icon.png\"")
    );
    assert!(index_html.contains("-webkit-tap-highlight-color:transparent"));
    assert!(index_html.contains("-webkit-touch-callout:none"));
    assert!(index_html.contains("user-select:none"));
    assert!(index_html.contains("canvas:focus,canvas:focus-visible{outline:none;}"));
    assert!(index_html.contains(
        "<link rel=\"preload\" href=\"./euv_showcase_bg.wasm\" as=\"fetch\" type=\"application/wasm\" crossorigin/>"
    ));
    assert!(index_html.contains("const __euvWasmBytes=13;"));
    assert!(index_html.contains("content-encoding"));
    assert!(index_html.contains("Math.max(expectedTotal,loaded)"));
    assert!(index_html.contains("'./euv_showcase_bg.wasm'"));
    assert!(!index_html.contains("'/euv_showcase_bg.wasm'"));
    assert!(!index_html.contains("export default "));
    assert!(!index_html.contains("export {"));
    let sized_html: String = render_zero_js_web_html(
        "Euv Studio",
        "./",
        "euv_showcase_bg.wasm",
        sample_glue,
        "data:image/png;base64,AA==",
        8_210_432,
    );
    assert!(sized_html.contains("const __euvWasmBytes=8210432;"));
    assert!(sized_html.contains("const compressed=!!enc&&enc!=='identity';"));
    assert!(
        sized_html.contains("const displayTotal=expectedTotal>0?Math.max(expectedTotal,loaded):0;")
    );
    assert!(sized_html.contains("0.00 MB / "));
    assert!(sized_html.contains("WebAssembly.compileStreaming"));
    assert!(sized_html.contains("WebAssembly.compile(ab)"));
    assert!(sized_html.contains("top:0;right:0;bottom:0;left:0;"));
    assert!(!sized_html.contains("inset:0;"));
    assert!(WEB_FALLBACK_WBG_INIT.contains("arrayBuffer()"));
    assert!(!WEB_WASM_OPT_FLAGS.contains(&"--enable-simd"));
    let leaky_dir: PathBuf = make_temp_test_dir("web-leaky");
    fs::write(
        leaky_dir.join("euv_showcase_bg.wasm"),
        b"\0asm\x01\0\0\0euv.ai.schema.v2",
    )
    .unwrap();
    fs::write(leaky_dir.join("euv_showcase.js"), sample_glue).unwrap();
    assert!(
        package_web_bundle_directory(&leaky_dir, "Euv Studio", "./", "0.49.4", None, true).is_err()
    );
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
    let _: io::Result<()> = fs::remove_dir_all(&leaky_dir);
}

#[test]
fn desktop_archive_carries_the_built_project_version() {
    let root: PathBuf = make_temp_test_dir("desktop-version");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = 'version-probe'\nversion = '3.14.15'\nedition = '2024'\n",
    )
    .unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
    let out: PathBuf = root.join("staged");
    let archive: PathBuf = root.join("client.tar.gz");
    let mut config: DesktopBuildConfig = DesktopBuildConfig::default();
    let _: &mut DesktopBuildConfig = config
        .set_repo_root(root.clone())
        .set_target(DesktopTargetKind::Tui)
        .set_release(false)
        .set_out_dir(out.clone())
        .set_archive_path(Some(archive.clone()));
    let report: DesktopBuildReport = build_desktop_client(&config).unwrap();
    assert_eq!(report.get_version(), "3.14.15");
    assert!(report.get_staged_files().contains(&out.join("VERSION")));
    assert_eq!(fs::read_to_string(out.join("VERSION")).unwrap(), "3.14.15");
    let packed: Output = Command::new("tar")
        .arg("-xOzf")
        .arg(&archive)
        .arg("VERSION")
        .output()
        .unwrap();
    assert!(packed.status.success());
    assert_eq!(packed.stdout, b"3.14.15");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn desktop_staging_emits_platform_icons_archives_and_ci_release_names() {
    assert_eq!(
        DesktopTargetKind::Macos.default_release_asset_name("0.49.4"),
        "euv-0.49.4-macos-arm64.tar.gz"
    );
    assert_eq!(
        DesktopTargetKind::Windows.default_release_asset_name("0.49.4"),
        "euv-0.49.4-windows-x86_64.zip"
    );
    assert_eq!(
        DesktopTargetKind::Linux.default_release_asset_name("0.49.4"),
        "euv-0.49.4-linux-x86_64.tar.gz"
    );
    let temp_dir: PathBuf = make_temp_test_dir("desktop-stage");
    let fake_app: PathBuf = temp_dir.join("euv-showcase");
    let fake_cli: PathBuf = temp_dir.join("euv");
    fs::write(&fake_app, b"fake-app-binary").unwrap();
    fs::write(&fake_cli, b"fake-cli-binary").unwrap();
    let mac_out: PathBuf = temp_dir.join("client-macos");
    let mac_archive: PathBuf = temp_dir.join("euv-0.49.4-macos-arm64.tar.gz");
    let (mac_files, mac_icon, mac_arch): (Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>) =
        stage_desktop_artifacts(
            DesktopTargetKind::Macos,
            &[fake_app.clone(), fake_cli.clone()],
            &mac_out,
            None,
            Some(&mac_archive),
        )
        .unwrap();
    assert_eq!(mac_files.len(), 3);
    assert_eq!(mac_icon, Some(mac_out.join("euv.icns")));
    assert_eq!(mac_arch, Some(mac_archive.clone()));
    assert_eq!(&fs::read(mac_out.join("euv.icns")).unwrap()[0..4], b"icns");
    assert!(mac_archive.is_file());
    let win_out: PathBuf = temp_dir.join("client-windows");
    let win_archive: PathBuf = temp_dir.join("euv-0.49.4-windows-x86_64.zip");
    let (_, win_icon, _): (Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>) =
        stage_desktop_artifacts(
            DesktopTargetKind::Windows,
            &[fake_app.clone(), fake_cli.clone()],
            &win_out,
            None,
            Some(&win_archive),
        )
        .unwrap();
    assert_eq!(win_icon, Some(win_out.join("euv.ico")));
    assert_eq!(
        &fs::read(win_out.join("euv.ico")).unwrap()[0..4],
        &[0, 0, 1, 0]
    );
    assert_eq!(&fs::read(&win_archive).unwrap()[0..4], b"PK\x03\x04");
    let lin_out: PathBuf = temp_dir.join("client-linux");
    let (_, lin_icon, _): (Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>) =
        stage_desktop_artifacts(DesktopTargetKind::Linux, &[fake_app], &lin_out, None, None)
            .unwrap();
    assert_eq!(lin_icon, Some(lin_out.join("euv.png")));
    let lin_img: RgbaImage = decode_png_rgba(&fs::read(lin_out.join("euv.png")).unwrap()).unwrap();
    assert_eq!(lin_img.get_width(), 512);
    assert_eq!(lin_img.get_height(), 512);
    assert!(lin_out.join("euv-256.png").is_file());
    assert!(
        lin_out
            .join("share/icons/hicolor/256x256/apps/euv.png")
            .is_file()
    );
    assert!(
        lin_out
            .join("share/icons/hicolor/512x512/apps/euv.png")
            .is_file()
    );
    let lin_desktop: String = fs::read_to_string(lin_out.join("euv.desktop")).unwrap();
    assert!(lin_desktop.contains("Icon=euv"));
    let cli_out: PathBuf = temp_dir.join("client-cli");
    let (cli_files, cli_icon, _): (Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>) =
        stage_desktop_artifacts(DesktopTargetKind::Cli, &[fake_cli], &cli_out, None, None).unwrap();
    assert_eq!(cli_files.len(), 1);
    assert!(cli_icon.is_none());
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn custom_icon_override_and_zip_tar_gz_cross_tool_validity() {
    let temp_dir: PathBuf = make_temp_test_dir("interop");
    let custom_rgba: RgbaImage = RgbaImage::new(
        4,
        4,
        vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 128, 255, 0, 0, 255, 0,
            255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 128, 255, 0, 0, 255, 0, 255, 0, 255, 0, 0,
            255, 255, 255, 255, 0, 128, 255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255,
            0, 128,
        ],
    );
    let custom_png_path: PathBuf = temp_dir.join("custom.png");
    fs::write(&custom_png_path, encode_png_rgba(&custom_rgba)).unwrap();
    let custom_uri: String = resolve_icon_data_uri(Some(&custom_png_path)).unwrap();
    assert!(custom_uri.starts_with(PNG_DATA_URI_PREFIX));
    assert_ne!(custom_uri, DEFAULT_BRAND_LOGO_DATA_URI);
    let resized_path: PathBuf = temp_dir.join("resized-64.png");
    write_icon_png(&resized_path, 64, Some(&custom_png_path)).unwrap();
    let resized_img: RgbaImage = decode_png_rgba(&fs::read(&resized_path).unwrap()).unwrap();
    assert_eq!(resized_img.get_width(), 64);
    assert_eq!(resized_img.get_height(), 64);
    let src_dir: PathBuf = temp_dir.join("src_tree");
    fs::create_dir_all(src_dir.join("sub")).unwrap();
    fs::write(src_dir.join("hello.txt"), b"hello-euv-archive-".repeat(40)).unwrap();
    fs::write(src_dir.join("sub/raw.bin"), b"\x00\x01\x02\x03\x04\x05").unwrap();
    let zip_out: PathBuf = temp_dir.join("out.zip");
    let tgz_out: PathBuf = temp_dir.join("out.tar.gz");
    let _: u64 = archive_directory_auto(&src_dir, &zip_out, None).unwrap();
    let _: u64 = archive_directory_auto(&src_dir, &tgz_out, Some("pkg-root")).unwrap();
    assert!(archive_directory_auto(&src_dir, &temp_dir.join("bad.rar"), None).is_err());
    if let Ok(py_out) = Command::new("python3")
        .args([
            "-c",
            "import sys, zipfile, tarfile; z=zipfile.ZipFile(sys.argv[1]); assert z.testzip() is None; assert sorted(z.namelist())==['hello.txt','sub/raw.bin']; t=tarfile.open(sys.argv[2],'r:gz'); assert sorted(m.name for m in t.getmembers())==['pkg-root/hello.txt','pkg-root/sub/raw.bin']",
        ])
        .arg(&zip_out)
        .arg(&tgz_out)
        .output()
    {
        assert!(py_out.status.success());
    }
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

fn read_rgba_pixel(image: &RgbaImage, x: usize, y: usize) -> [u8; 4] {
    let w: usize = image.get_width() as usize;
    let off: usize = (y * w + x) * 4;
    let px: &[u8] = image.get_pixels();
    [px[off], px[off + 1], px[off + 2], px[off + 3]]
}

fn assert_luminous_white_outer_ring(image: &RgbaImage) {
    let w: usize = image.get_width() as usize;
    let h: usize = image.get_height() as usize;
    let ring: usize = cmp::max(1, w / 10);
    let mut y: usize = 0;
    while y < h {
        let mut x: usize = 0;
        while x < w {
            let in_x_ring: bool = x < ring || x >= w - ring;
            let in_y_ring: bool = y < ring || y >= h - ring;
            if in_x_ring || in_y_ring {
                let px: [u8; 4] = read_rgba_pixel(image, x, y);
                assert_eq!(px[3], 255);
                assert!(px[0] >= 240 && px[1] >= 240 && px[2] >= 240);
            }
            x += 1;
        }
        y += 1;
    }
    let mut has_emblem_stroke: bool = false;
    let start: usize = w / 4;
    let end: usize = (w * 3) / 4;
    let mut cy: usize = start;
    while cy < end && !has_emblem_stroke {
        let mut cx: usize = start;
        while cx < end {
            let px: [u8; 4] = read_rgba_pixel(image, cx, cy);
            let min_ch: u8 = cmp::min(px[0], cmp::min(px[1], px[2]));
            if min_ch < 180 {
                has_emblem_stroke = true;
                break;
            }
            cx += 1;
        }
        cy += 1;
    }
    assert!(has_emblem_stroke);
}

fn assert_transparent_corners(image: &RgbaImage) {
    let w: usize = image.get_width() as usize;
    let h: usize = image.get_height() as usize;
    assert_eq!(read_rgba_pixel(image, 0, 0)[3], 0);
    assert_eq!(read_rgba_pixel(image, w - 1, 0)[3], 0);
    assert_eq!(read_rgba_pixel(image, 0, h - 1)[3], 0);
    assert_eq!(read_rgba_pixel(image, w - 1, h - 1)[3], 0);
}

#[test]
fn app_icons_use_luminous_studio_canvas_and_safe_zone_centering() {
    let brand_png: Vec<u8> = default_brand_logo_png_bytes().unwrap();
    let decoded: RgbaImage = decode_png_rgba(&brand_png).unwrap();
    let cropped: RgbaImage = crop_icon_optical_bounds(&decoded);
    assert!(cropped.get_width() >= 860 && cropped.get_width() <= 890);
    assert!(cropped.get_height() >= 870 && cropped.get_height() <= 900);
    let mut off_center_px: Vec<u8> = vec![0u8; 32 * 32 * 4];
    let mut oy: usize = 2;
    while oy < 10 {
        let mut ox: usize = 18;
        while ox < 26 {
            let off: usize = (oy * 32 + ox) * 4;
            off_center_px[off] = 30;
            off_center_px[off + 1] = 80;
            off_center_px[off + 2] = 220;
            off_center_px[off + 3] = 255;
            ox += 1;
        }
        oy += 1;
    }
    let off_center_img: RgbaImage = RgbaImage::new(32, 32, off_center_px);
    let cropped_custom: RgbaImage = crop_icon_optical_bounds(&off_center_img);
    assert_eq!(cropped_custom.get_width(), 8);
    assert_eq!(cropped_custom.get_height(), 8);
    let temp_dir: PathBuf = make_temp_test_dir("studio-icons");
    let ios_dir: PathBuf = temp_dir.join("ios");
    let _: Vec<PathBuf> = Cli::write_ios_bundle_icons(&ios_dir, None).unwrap();
    for &(name, expected_dim) in IOS_BUNDLE_ICON_SPECS.iter() {
        let raw_ios: Vec<u8> = fs::read(ios_dir.join(name)).unwrap();
        assert_eq!(raw_ios[25], 2);
        let ios_img: RgbaImage = decode_png_rgba(&raw_ios).unwrap();
        assert_eq!(ios_img.get_width(), expected_dim);
        assert_eq!(ios_img.get_height(), expected_dim);
        assert_luminous_white_outer_ring(&ios_img);
    }
    let android_res: PathBuf = temp_dir.join("android_res");
    let _: Vec<PathBuf> = Cli::write_android_mipmap_icons(&android_res, None).unwrap();
    let bg_xml: String =
        fs::read_to_string(android_res.join("values/ic_launcher_background.xml")).unwrap();
    assert!(bg_xml.contains("#FFFFFF"));
    assert!(!bg_xml.contains("#09090B"));
    for &(density_dir, layer_dim) in ANDROID_ADAPTIVE_FOREGROUND_SPECS.iter() {
        let fg_img: RgbaImage = decode_png_rgba(
            &fs::read(
                android_res
                    .join(density_dir)
                    .join("ic_launcher_foreground.png"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(fg_img.get_width(), layer_dim);
        let center: f64 = f64::from(layer_dim) * 0.5;
        let safe_radius: f64 = f64::from(layer_dim) * (33.0 / 108.0);
        let dim_u: usize = layer_dim as usize;
        let mut inside_opaque: usize = 0;
        let mut y: usize = 0;
        while y < dim_u {
            let dy: f64 = (y as f64) + 0.5 - center;
            let mut x: usize = 0;
            while x < dim_u {
                let dx: f64 = (x as f64) + 0.5 - center;
                let px: [u8; 4] = read_rgba_pixel(&fg_img, x, y);
                if dx.hypot(dy) > safe_radius {
                    assert_eq!(px[3], 0);
                } else if px[3] > 200 {
                    inside_opaque += 1;
                }
                x += 1;
            }
            y += 1;
        }
        assert!(inside_opaque > 0);
    }
    for &(density_dir, dim) in ANDROID_MIPMAP_SPECS.iter() {
        let round_img: RgbaImage = decode_png_rgba(
            &fs::read(android_res.join(density_dir).join("ic_launcher_round.png")).unwrap(),
        )
        .unwrap();
        assert_eq!(round_img.get_width(), dim);
        assert_transparent_corners(&round_img);
        let dim_u: usize = dim as usize;
        let inset_probe: usize = cmp::max(2, (dim_u * 8) / 100);
        let top_disc: [u8; 4] = read_rgba_pixel(&round_img, dim_u / 2, inset_probe);
        assert_eq!(top_disc[3], 255);
        assert!(top_disc[0] >= 240 && top_disc[1] >= 240 && top_disc[2] >= 240);
        let legacy_img: RgbaImage = decode_png_rgba(
            &fs::read(android_res.join(density_dir).join("ic_launcher.png")).unwrap(),
        )
        .unwrap();
        assert_eq!(legacy_img.get_width(), dim);
        assert_luminous_white_outer_ring(&legacy_img);
    }
    let icns_bytes: Vec<u8> = encode_icns_from_rgba(&decoded);
    let mut cursor: usize = 8;
    while cursor < icns_bytes.len() {
        let chunk_len: usize = u32::from_be_bytes([
            icns_bytes[cursor + 4],
            icns_bytes[cursor + 5],
            icns_bytes[cursor + 6],
            icns_bytes[cursor + 7],
        ]) as usize;
        let chunk_img: RgbaImage =
            decode_png_rgba(&icns_bytes[cursor + 8..cursor + chunk_len]).unwrap();
        assert_transparent_corners(&chunk_img);
        let dim_u: usize = chunk_img.get_width() as usize;
        let tile_y: usize = cmp::max(2, (dim_u * 14) / 100);
        let tile_px: [u8; 4] = read_rgba_pixel(&chunk_img, dim_u / 2, tile_y);
        assert_eq!(tile_px[3], 255);
        assert!(tile_px[0] >= 235 && tile_px[1] >= 235 && tile_px[2] >= 235);
        cursor += chunk_len;
    }
    let ico_bytes: Vec<u8> = encode_ico_from_rgba(&decoded);
    let mut frame_idx: usize = 0;
    while frame_idx < ICO_ICON_SIZES.len() {
        let dir_off: usize = 6 + frame_idx * 16;
        let frame_len: usize = u32::from_le_bytes([
            ico_bytes[dir_off + 8],
            ico_bytes[dir_off + 9],
            ico_bytes[dir_off + 10],
            ico_bytes[dir_off + 11],
        ]) as usize;
        let frame_off: usize = u32::from_le_bytes([
            ico_bytes[dir_off + 12],
            ico_bytes[dir_off + 13],
            ico_bytes[dir_off + 14],
            ico_bytes[dir_off + 15],
        ]) as usize;
        let frame_img: RgbaImage =
            decode_png_rgba(&ico_bytes[frame_off..frame_off + frame_len]).unwrap();
        assert_transparent_corners(&frame_img);
        let dim_u: usize = frame_img.get_width() as usize;
        let badge_y: usize = cmp::max(1, (dim_u * 10) / 100);
        let badge_px: [u8; 4] = read_rgba_pixel(&frame_img, dim_u / 2, badge_y);
        assert_eq!(badge_px[3], 255);
        assert!(badge_px[0] >= 235 && badge_px[1] >= 235 && badge_px[2] >= 235);
        frame_idx += 1;
    }
    let linux_dir: PathBuf = temp_dir.join("linux");
    let _: Vec<PathBuf> = write_linux_desktop_icons(&linux_dir, None).unwrap();
    let linux_256: RgbaImage =
        decode_png_rgba(&fs::read(linux_dir.join("euv-256.png")).unwrap()).unwrap();
    assert_transparent_corners(&linux_256);
    let linux_badge: [u8; 4] = read_rgba_pixel(&linux_256, 128, 24);
    assert_eq!(linux_badge[3], 255);
    assert!(linux_badge[0] >= 235 && linux_badge[1] >= 235 && linux_badge[2] >= 235);
    let web_dir: PathBuf = temp_dir.join("web");
    let _: Vec<PathBuf> = write_web_icons(&web_dir, None).unwrap();
    let favicon_img: RgbaImage =
        decode_png_rgba(&fs::read(web_dir.join("favicon.png")).unwrap()).unwrap();
    assert_transparent_corners(&favicon_img);
    let favicon_badge: [u8; 4] = read_rgba_pixel(&favicon_img, 32, 6);
    assert_eq!(favicon_badge[3], 255);
    assert!(favicon_badge[0] >= 235 && favicon_badge[1] >= 235 && favicon_badge[2] >= 235);
    for opaque_name in [
        "apple-touch-icon.png",
        "icon-180.png",
        "icon-192.png",
        "icon-512.png",
    ] {
        let raw_web: Vec<u8> = fs::read(web_dir.join(opaque_name)).unwrap();
        assert_eq!(raw_web[25], 2);
        let web_img: RgbaImage = decode_png_rgba(&raw_web).unwrap();
        assert_luminous_white_outer_ring(&web_img);
    }
    let default_uri: String = resolve_icon_data_uri(None).unwrap();
    let uri_payload: &str = default_uri.strip_prefix(PNG_DATA_URI_PREFIX).unwrap();
    let uri_img: RgbaImage = decode_png_rgba(&Cli::decode_base64(uri_payload).unwrap()).unwrap();
    assert_eq!(uri_img.get_width(), 192);
    assert_eq!(uri_img.get_height(), 192);
    assert_transparent_corners(&uri_img);
    let uri_badge: [u8; 4] = read_rgba_pixel(&uri_img, 96, 20);
    assert_eq!(uri_badge[3], 255);
    assert!(uri_badge[0] >= 235 && uri_badge[1] >= 235 && uri_badge[2] >= 235);
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn desktop_installers_build_deb_macos_app_dmg_and_windows_scripts() {
    assert_eq!(
        DesktopTargetKind::Macos.default_installer_ext(),
        Some("dmg")
    );
    assert_eq!(
        DesktopTargetKind::Windows.default_installer_ext(),
        Some("exe")
    );
    assert_eq!(
        DesktopTargetKind::Linux.default_installer_ext(),
        Some("deb")
    );
    assert_eq!(DesktopTargetKind::Tui.default_installer_ext(), None);
    assert_eq!(DesktopTargetKind::Cli.default_installer_ext(), None);
    assert_eq!(
        resolve_desktop_arch_label(DesktopTargetKind::Macos, Some("aarch64-apple-darwin")),
        "arm64"
    );
    assert_eq!(
        resolve_desktop_arch_label(DesktopTargetKind::Windows, Some("aarch64-pc-windows-msvc")),
        "aarch64"
    );
    assert_eq!(
        resolve_desktop_arch_label(DesktopTargetKind::Linux, Some("x86_64-unknown-linux-gnu")),
        "x86_64"
    );
    assert!(!resolve_desktop_arch_label(DesktopTargetKind::Macos, None).is_empty());
    assert_eq!(resolve_deb_arch(Some("aarch64-unknown-linux-gnu")), "arm64");
    assert_eq!(resolve_deb_arch(Some("x86_64-unknown-linux-gnu")), "amd64");
    assert!(!resolve_deb_arch(None).is_empty());

    let mut spec: DesktopInstallerSpec = DesktopInstallerSpec::default();
    let _: &mut DesktopInstallerSpec = spec
        .set_app_name("Euv Showcase".to_string())
        .set_bundle_id("dev.euv.showcase".to_string())
        .set_bin_name("euv-showcase".to_string())
        .set_version("0.73.16".to_string())
        .set_arch_label("arm64".to_string())
        .set_deb_arch("amd64".to_string())
        .set_include_cli(true);
    assert_eq!(
        resolve_desktop_installer_filename(DesktopTargetKind::Macos, &spec).as_deref(),
        Some("EuvShowcase-0.73.16-macos-arm64.dmg")
    );
    assert_eq!(
        resolve_desktop_installer_filename(DesktopTargetKind::Linux, &spec).as_deref(),
        Some("euv-showcase-0.73.16-linux-amd64.deb")
    );
    assert_eq!(
        resolve_desktop_installer_filename(DesktopTargetKind::Tui, &spec),
        None
    );

    let mut win_arm_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = win_arm_spec
        .set_app_name("!!!".to_string())
        .set_arch_label("aarch64".to_string());
    assert_eq!(
        resolve_desktop_installer_filename(DesktopTargetKind::Windows, &win_arm_spec).as_deref(),
        Some("EuvApp-0.73.16-windows-aarch64-setup.exe")
    );
    assert_eq!(
        resolve_desktop_installer_filename(DesktopTargetKind::Linux, &win_arm_spec).as_deref(),
        Some("euv-app-0.73.16-linux-amd64.deb")
    );

    let mut esc_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = esc_spec.set_app_name("Euv & \"Demo\" <1>".to_string());
    let plist_xml: String = render_macos_info_plist(&esc_spec);
    assert!(plist_xml.contains("Euv &amp; &quot;Demo&quot; &lt;1&gt;"));
    let mut x64_plist_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = x64_plist_spec.set_arch_label("x86_64".to_string());
    let x64_plist_xml: String = render_macos_info_plist(&x64_plist_spec);
    assert!(x64_plist_xml.contains("<key>LSMinimumSystemVersion</key>\n<string>10.15</string>"));
    let mut arm_plist_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = arm_plist_spec.set_arch_label("arm64".to_string());
    let arm_plist_xml: String = render_macos_info_plist(&arm_plist_spec);
    assert!(arm_plist_xml.contains("<key>LSMinimumSystemVersion</key>\n<string>11.0</string>"));
    assert!(WINDOWS_APP_MANIFEST_TEMPLATE.contains("{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"));
    assert!(WINDOWS_APP_MANIFEST_TEMPLATE.contains("{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"));
    let (mac_x64_cmd, mac_x64_tgt, mac_x64_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Macos,
            Some("x86_64-apple-darwin"),
            None,
            None,
            None,
        );
    assert_eq!(mac_x64_cmd, "build");
    assert_eq!(mac_x64_tgt.as_deref(), Some("x86_64-apple-darwin"));
    assert_eq!(
        mac_x64_envs,
        vec![("MACOSX_DEPLOYMENT_TARGET".to_string(), "10.15".to_string())]
    );
    let (_, _, mac_arm_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Macos,
            Some("aarch64-apple-darwin"),
            None,
            None,
            None,
        );
    assert_eq!(
        mac_arm_envs,
        vec![("MACOSX_DEPLOYMENT_TARGET".to_string(), "11.0".to_string())]
    );
    let (_, _, mac_override_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Macos,
            Some("x86_64-apple-darwin"),
            None,
            Some("12.0"),
            None,
        );
    assert!(mac_override_envs.is_empty());
    let (_, _, win_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Windows,
            Some("x86_64-pc-windows-msvc"),
            None,
            None,
            None,
        );
    assert_eq!(
        win_envs,
        vec![(
            "RUSTFLAGS".to_string(),
            "-C target-feature=+crt-static".to_string()
        )]
    );
    let (_, _, win_append_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Windows,
            Some("aarch64-pc-windows-msvc"),
            Some("-C opt-level=3"),
            None,
            None,
        );
    assert_eq!(
        win_append_envs,
        vec![(
            "RUSTFLAGS".to_string(),
            "-C opt-level=3 -C target-feature=+crt-static".to_string()
        )]
    );
    let (_, _, win_already_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Windows,
            Some("x86_64-pc-windows-msvc"),
            Some("-C target-feature=+crt-static"),
            None,
            None,
        );
    assert!(win_already_envs.is_empty());
    let (_, _, win_gnu_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Windows,
            Some("x86_64-pc-windows-gnu"),
            None,
            None,
            None,
        );
    assert!(win_gnu_envs.is_empty());
    let (lin_zig_cmd, lin_zig_tgt, lin_zig_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Linux,
            Some("x86_64-unknown-linux-gnu"),
            None,
            None,
            Some("2.28"),
        );
    assert_eq!(lin_zig_cmd, "zigbuild");
    assert_eq!(
        lin_zig_tgt.as_deref(),
        Some("x86_64-unknown-linux-gnu.2.28")
    );
    assert!(lin_zig_envs.is_empty());
    let (lin_plain_cmd, lin_plain_tgt, _): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(
            DesktopTargetKind::Linux,
            Some("x86_64-unknown-linux-gnu"),
            None,
            None,
            None,
        );
    assert_eq!(lin_plain_cmd, "build");
    assert_eq!(lin_plain_tgt.as_deref(), Some("x86_64-unknown-linux-gnu"));
    let (cli_cmd, _, cli_envs): (String, Option<String>, Vec<(String, String)>) =
        resolve_desktop_compat_build_plan(DesktopTargetKind::Cli, None, None, None, None);
    assert_eq!(cli_cmd, "build");
    assert!(cli_envs.is_empty());
    assert!(plist_xml.contains("<string>dev.euv.showcase</string>"));
    assert!(plist_xml.contains("<string>euv-showcase</string>"));
    assert!(plist_xml.contains("<key>NSMicrophoneUsageDescription</key>"));
    assert!(plist_xml.contains(
        "<string>Euv &amp; &quot;Demo&quot; &lt;1&gt; accesses the microphone when you enable voice input or calls.</string>"
    ));
    assert!(plist_xml.contains("<key>NSCameraUsageDescription</key>"));
    assert!(plist_xml.contains(
        "<string>Euv &amp; &quot;Demo&quot; &lt;1&gt; accesses the camera when you enable live camera capture or scanning.</string>"
    ));

    let temp_dir: PathBuf = make_temp_test_dir("desktop-installers");
    let fake_bin: PathBuf = temp_dir.join("euv-showcase");
    let fake_cli: PathBuf = temp_dir.join("euv");
    fs::write(&fake_bin, b"#!/bin/sh\necho ok\n").unwrap();
    fs::write(&fake_cli, b"#!/bin/sh\necho cli\n").unwrap();
    let single_bin: [PathBuf; 1] = [fake_bin.clone()];
    let dual_bins: [PathBuf; 2] = [fake_bin.clone(), fake_cli.clone()];
    let icns_path: PathBuf = temp_dir.join("euv.icns");
    let ico_path: PathBuf = temp_dir.join("euv.ico");
    let png_path: PathBuf = temp_dir.join("euv.png");
    write_icon_icns(&icns_path, None).unwrap();
    write_icon_ico(&ico_path, None).unwrap();
    let _: Vec<PathBuf> = write_linux_desktop_icons(&temp_dir, None).unwrap();

    let app_bundle: PathBuf =
        stage_macos_app_bundle(&spec, &dual_bins, &icns_path, &temp_dir).unwrap();
    assert!(app_bundle.join("Contents/Info.plist").is_file());
    assert!(app_bundle.join("Contents/MacOS/euv-showcase").is_file());
    assert!(app_bundle.join("Contents/MacOS/euv").is_file());
    assert!(app_bundle.join("Contents/Resources/euv.icns").is_file());
    let app_bundle_overwrite: PathBuf =
        stage_macos_app_bundle(&spec, &single_bin, &icns_path, &temp_dir).unwrap();
    assert_eq!(app_bundle_overwrite, app_bundle);

    let deb_out_dir: PathBuf = temp_dir.join("linux-out");
    fs::create_dir_all(&deb_out_dir).unwrap();
    let deb_default: PathBuf = build_desktop_installer(
        DesktopTargetKind::Linux,
        &spec,
        &dual_bins,
        Some(&png_path),
        &deb_out_dir,
        None,
    )
    .unwrap()
    .unwrap();
    let deb_bytes: Vec<u8> = fs::read(&deb_default).unwrap();
    assert!(deb_bytes.starts_with(b"!<arch>\n"));
    let deb_text: String = String::from_utf8_lossy(&deb_bytes).into_owned();
    assert!(deb_text.contains("debian-binary"));
    assert!(deb_text.contains("control.tar.gz"));
    assert!(deb_text.contains("data.tar.xz") || deb_text.contains("data.tar.gz"));
    let desktop_entry: String = render_linux_desktop_entry(&spec);
    assert!(desktop_entry.contains("Exec=/usr/bin/euv-showcase"));
    assert!(desktop_entry.contains("Icon=euv-showcase"));
    let deb_control: String = render_linux_deb_control(&spec, 128);
    assert!(deb_control.contains("Package: euv-showcase"));
    assert!(deb_control.contains("Architecture: amd64"));
    assert!(deb_control.contains("Depends: libc6 (>= 2.28)"));

    let iss_x64: String = Cli::render_windows_inno_script(
        &spec,
        &dual_bins,
        &ico_path,
        &temp_dir,
        "EuvShowcase-0.73.16-windows-x86_64-setup",
    );
    assert!(iss_x64.contains("ArchitecturesAllowed=x64compatible"));
    assert!(iss_x64.contains("AppId={{dev.euv.showcase}}"));
    assert!(iss_x64.contains("Compression=lzma2/ultra64"));
    let iss_arm: String = Cli::render_windows_inno_script(
        &win_arm_spec,
        &single_bin,
        &ico_path,
        &temp_dir,
        "EuvApp-0.73.16-windows-aarch64-setup",
    );
    assert!(iss_arm.contains("ArchitecturesAllowed=arm64"));
    let nsi_body: String =
        Cli::render_windows_nsis_script(&spec, &single_bin, &ico_path, &temp_dir.join("setup.exe"));
    assert!(nsi_body.contains("WriteUninstaller"));

    assert_eq!(
        build_desktop_installer(
            DesktopTargetKind::Tui,
            &spec,
            &single_bin,
            None,
            &temp_dir,
            None,
        )
        .unwrap(),
        None
    );

    #[cfg(target_os = "macos")]
    {
        let dmg_path: PathBuf = temp_dir.join("out/EuvShowcase-0.73.16-macos-arm64.dmg");
        let built_dmg: PathBuf = build_desktop_installer(
            DesktopTargetKind::Macos,
            &spec,
            &single_bin,
            Some(&icns_path),
            &temp_dir,
            Some(&dmg_path),
        )
        .unwrap()
        .unwrap();
        assert_eq!(built_dmg, dmg_path);
        assert!(fs::metadata(&built_dmg).unwrap().len() > 1024);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let win_err: io::Error = build_desktop_installer(
            DesktopTargetKind::Windows,
            &spec,
            &single_bin,
            Some(&ico_path),
            &temp_dir,
            None,
        )
        .unwrap_err();
        assert_eq!(win_err.kind(), ErrorKind::Unsupported);
    }

    let mini_root: PathBuf = temp_dir.join("mini-crate");
    fs::create_dir_all(mini_root.join("src")).unwrap();
    fs::write(
        mini_root.join("Cargo.toml"),
        "[package]\nname = 'mini-desktop'\nversion = '1.2.3'\nedition = '2024'\n",
    )
    .unwrap();
    fs::write(mini_root.join("src/main.rs"), "fn main() {}\n").unwrap();
    let mini_out: PathBuf = mini_root.join("dist-out");
    let mut mini_cfg: DesktopBuildConfig = DesktopBuildConfig::default();
    let _: &mut DesktopBuildConfig = mini_cfg
        .set_repo_root(mini_root.clone())
        .set_target(DesktopTargetKind::current_host())
        .set_release(false)
        .set_out_dir(mini_out.clone())
        .set_installer(true);
    let mini_report: DesktopBuildReport = build_desktop_client(&mini_cfg).unwrap();
    assert!(mini_report.try_get_installer_path().is_some());
    assert!(
        mini_report
            .try_get_installer_path()
            .as_ref()
            .unwrap()
            .is_file()
    );

    let host_ext: &str = DesktopTargetKind::current_host()
        .default_installer_ext()
        .unwrap_or("bin");
    let explicit_inst: PathBuf = mini_root.join(format!("explicit/custom.{host_ext}"));
    let mut pipe_cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    let _: &mut BuildPipelineConfig = pipe_cfg
        .set_workspace_root(mini_root.clone())
        .set_targets(vec![TargetArg::Native])
        .set_out_dir(Some(mini_root.join("pipe-out")))
        .set_no_installer(true)
        .set_app_name(Some("Mini Custom".to_string()))
        .set_bundle_id(Some("dev.euv.minicustom".to_string()));
    let pipe_no_inst: BuildPipelineReport = execute_build_pipeline(&pipe_cfg).unwrap();
    assert!(pipe_no_inst.all_succeeded());
    let mut pipe_inst_cfg: BuildPipelineConfig = pipe_cfg.clone();
    let _: &mut BuildPipelineConfig = pipe_inst_cfg
        .set_no_installer(false)
        .set_installer(Some(explicit_inst.clone()));
    let pipe_with_inst: BuildPipelineReport = execute_build_pipeline(&pipe_inst_cfg).unwrap();
    assert!(pipe_with_inst.all_succeeded());
    assert!(explicit_inst.is_file());

    let verbatim_bin: [PathBuf; 1] = [PathBuf::from(r"\\?\D:\a\euv\euv\dist\euv-showcase.exe")];
    let verbatim_ico: PathBuf = PathBuf::from(r"\\?\UNC\buildhost\share\euv.ico");
    let verbatim_out: PathBuf = PathBuf::from(r"\\?\D:\a\euv\euv\dist\out");
    let clean_iss: String = Cli::render_windows_inno_script(
        &spec,
        &verbatim_bin,
        &verbatim_ico,
        &verbatim_out,
        "setup",
    );
    assert!(!clean_iss.contains(r"\\?\"));
    assert!(clean_iss.contains(r"OutputDir=D:\a\euv\euv\dist\out"));
    assert!(clean_iss.contains(r"SetupIconFile=\\buildhost\share\euv.ico"));
    let clean_nsi: String = Cli::render_windows_nsis_script(
        &spec,
        &verbatim_bin,
        &verbatim_ico,
        Path::new(r"\\?\D:\a\euv\euv\dist\setup.exe"),
    );
    assert!(!clean_nsi.contains(r"\\?\"));
    assert!(clean_nsi.contains(r#"OutFile "D:\a\euv\euv\dist\setup.exe""#));

    let mut transient_calls: u32 = 0;
    run_with_retry(
        3,
        Duration::from_millis(1),
        |attempt: u32| -> io::Result<()> {
            transient_calls += 1;
            if attempt < 2 {
                Err(Error::other("Resource busy"))
            } else {
                Ok(())
            }
        },
    )
    .unwrap();
    assert_eq!(transient_calls, 2);
    let mut fail_calls: u32 = 0;
    let fail_res: io::Error =
        run_with_retry(2, Duration::ZERO, |_attempt: u32| -> io::Result<()> {
            fail_calls += 1;
            Err(Error::other("permanent failure"))
        })
        .unwrap_err();
    assert_eq!(fail_calls, 2);
    assert!(fail_res.to_string().contains("permanent failure"));

    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn desktop_permissions_entitlements_windows_manifest_and_linux_entry() {
    let spec: DesktopInstallerSpec = DesktopInstallerSpec {
        app_name: "Euv & \"Demo\" <1>".to_string(),
        bundle_id: "dev.euv.demo".to_string(),
        bin_name: "euv-demo".to_string(),
        version: "0.73.31".to_string(),
        arch_label: "x86_64".to_string(),
        deb_arch: "amd64".to_string(),
        include_cli: true,
    };
    let mac_plist: String = render_macos_info_plist(&spec);
    for key in [
        "NSAppTransportSecurity",
        "NSBonjourServices",
        "NSLocalNetworkUsageDescription",
        "NSBluetoothAlwaysUsageDescription",
        "NSLocationUsageDescription",
        "NSPhotoLibraryUsageDescription",
        "NSContactsUsageDescription",
        "NSCalendarsUsageDescription",
        "NSRemindersUsageDescription",
        "NSSpeechRecognitionUsageDescription",
        "NSAppleEventsUsageDescription",
        "NSDesktopFolderUsageDescription",
        "NSDocumentsFolderUsageDescription",
        "NSDownloadsFolderUsageDescription",
    ] {
        assert!(mac_plist.contains(key), "missing macOS plist key {key}");
    }
    let entitlements: String = render_macos_entitlements_plist();
    assert!(entitlements.contains("<key>com.apple.security.app-sandbox</key>\n<false/>"));
    for ent in [
        "com.apple.security.cs.allow-jit",
        "com.apple.security.cs.allow-unsigned-executable-memory",
        "com.apple.security.cs.disable-library-validation",
        "com.apple.security.network.client",
        "com.apple.security.network.server",
        "com.apple.security.device.audio-input",
        "com.apple.security.device.camera",
        "com.apple.security.device.bluetooth",
        "com.apple.security.device.usb",
        "com.apple.security.personal-information.location",
        "com.apple.security.personal-information.addressbook",
        "com.apple.security.personal-information.calendars",
        "com.apple.security.personal-information.photos-library",
        "com.apple.security.automation.apple-events",
        "com.apple.security.files.user-selected.read-write",
        "com.apple.security.files.downloads.read-write",
    ] {
        assert!(
            entitlements.contains(ent),
            "missing macOS entitlement {ent}"
        );
    }
    let win_manifest: String = render_windows_app_manifest(&spec);
    assert!(win_manifest.contains("version=\"0.73.31.0\""));
    assert!(win_manifest.contains("name=\"dev.euv.demo\""));
    assert!(
        win_manifest.contains("<description>Euv &amp; &quot;Demo&quot; &lt;1&gt;</description>")
    );
    assert!(win_manifest.contains("level=\"asInvoker\" uiAccess=\"false\""));
    assert!(win_manifest.contains("{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"));
    assert!(win_manifest.contains("PerMonitorV2"));
    assert!(win_manifest.contains(
        "<longPathAware xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">true</longPathAware>"
    ));
    assert!(win_manifest.contains(
        "<activeCodePage xmlns=\"http://schemas.microsoft.com/SMI/2019/WindowsSettings\">UTF-8</activeCodePage>"
    ));
    let mut pre_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = pre_spec.set_version("2.5.0-rc.1+build.9".to_string());
    assert!(render_windows_app_manifest(&pre_spec).contains("version=\"2.5.0.0\""));
    let mut quad_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = quad_spec.set_version("1.2.3.4".to_string());
    assert!(render_windows_app_manifest(&quad_spec).contains("version=\"1.2.3.4\""));
    let mut bad_spec: DesktopInstallerSpec = spec.clone();
    let _: &mut DesktopInstallerSpec = bad_spec.set_version("dev".to_string());
    assert!(render_windows_app_manifest(&bad_spec).contains("version=\"1.0.0.0\""));
    let temp_dir: PathBuf = make_temp_test_dir("win-manifest-stage");
    let exe_lower: PathBuf = temp_dir.join("euv-agent.exe");
    let exe_upper: PathBuf = temp_dir.join("HELPER.EXE");
    let non_exe: PathBuf = temp_dir.join("README.txt");
    fs::write(&exe_lower, b"MZ-app").unwrap();
    fs::write(&exe_upper, b"MZ-helper").unwrap();
    fs::write(&non_exe, b"notes").unwrap();
    let win_out: PathBuf = temp_dir.join("win-stage");
    let (staged, _, _): (Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>) = stage_desktop_artifacts(
        DesktopTargetKind::Windows,
        &[exe_lower, exe_upper, non_exe],
        &win_out,
        None,
        None,
    )
    .unwrap();
    let app_manifest: PathBuf = win_out.join("euv-agent.exe.manifest");
    let helper_manifest: PathBuf = win_out.join("HELPER.EXE.manifest");
    assert!(app_manifest.is_file());
    assert!(helper_manifest.is_file());
    assert!(!win_out.join("README.txt.manifest").exists());
    assert!(staged.contains(&app_manifest));
    assert!(staged.contains(&helper_manifest));
    let staged_xml: String = fs::read_to_string(&app_manifest).unwrap();
    assert!(staged_xml.contains("level=\"asInvoker\""));
    assert!(staged_xml.contains("dev.euv.euv-agent"));
    let verbatim_bins: [PathBuf; 2] = [
        PathBuf::from(r"\\?\D:\a\euv\dist\euv-demo.exe"),
        PathBuf::from(r"\\?\D:\a\euv\dist\README.txt"),
    ];
    let ico_path: PathBuf = PathBuf::from(r"\\?\D:\a\euv\dist\euv.ico");
    let iss_script: String = Cli::render_windows_inno_script(
        &spec,
        &verbatim_bins,
        &ico_path,
        Path::new(r"\\?\D:\a\euv\dist\out"),
        "setup",
    );
    assert!(iss_script.contains(r#"Source: "D:\a\euv\dist\euv-demo.exe.manifest""#));
    assert!(!iss_script.contains("README.txt.manifest"));
    assert!(!iss_script.contains(r"\\?\"));
    let nsi_script: String = Cli::render_windows_nsis_script(
        &spec,
        &verbatim_bins,
        &ico_path,
        Path::new(r"\\?\D:\a\euv\dist\setup.exe"),
    );
    assert!(nsi_script.contains(r#"File "D:\a\euv\dist\euv-demo.exe.manifest""#));
    assert!(!nsi_script.contains("README.txt.manifest"));
    assert!(!nsi_script.contains(r"\\?\"));
    let linux_entry: String = render_linux_desktop_entry(&spec);
    assert!(linux_entry.contains("MimeType=x-scheme-handler/euv;"));
    assert!(linux_entry.contains("StartupWMClass=euv-demo"));
    assert!(DESKTOP_LINUX_ENTRY_BODY.contains("MimeType=x-scheme-handler/euv;"));
    assert!(DESKTOP_LINUX_ENTRY_BODY.contains("StartupWMClass=euv"));
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn cli_update_dynamic_wasm_emits_self_verified_mountable_artifact() {
    let temp_dir: PathBuf = make_temp_test_dir("dynamic-wasm-cli");
    let out_wasm: PathBuf = temp_dir
        .join("nested")
        .join("euv-agent-0.6.26-dynamic.wasm");
    let out_str: String = out_wasm.to_string_lossy().into_owned();
    let cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "dynamic-wasm",
        "--title",
        "euv-agent v0.6.26",
        "--version",
        "v0.6.26",
        "--accent-hex",
        "#059669",
        "--out",
        out_str.as_str(),
        "--json",
    ])
    .expect("euv update dynamic-wasm arguments should parse");
    let raw_json: String = execute_cli(&cli).expect("euv update dynamic-wasm should succeed");
    let report: DynamicWasmArtifactReport =
        from_str(&raw_json).expect("dynamic-wasm JSON report should deserialize");
    assert_eq!(report.get_version(), "0.6.26");
    assert_eq!(report.get_version_code(), 6_026);
    assert_eq!(report.get_title(), "euv-agent v0.6.26");
    assert!(report.get_exports_abi());
    assert!(report.get_exports_render());
    assert!(out_wasm.is_file());
    let disk_bytes: Vec<u8> = fs::read(&out_wasm).unwrap();
    assert_eq!(disk_bytes.len(), report.get_byte_length());
    assert_eq!(DynamicCrypto::sha256_hex(&disk_bytes), *report.get_sha256());
    assert_eq!(
        WasmSandboxConfig::compute_checksum(&disk_bytes),
        report.get_checksum()
    );
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let mgr: WasmDynamicManager = WasmDynamicManager::new(
        hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    let scope: WasmDynamicScope = WasmDynamicScope::Partial {
        slot_id: "euv_release_hot_update".to_string(),
    };
    let mounted_ver: u64 = mgr
        .mount_verified_bytes(scope.clone(), report.get_version_code(), disk_bytes, "cli")
        .expect("CLI-generated dynamic wasm must mount directly in WasmDynamicManager");
    assert_eq!(mounted_ver, 6_026);
    assert_eq!(mgr.dispatch_wasm_event(&scope, 1), Ok(1));
    let out_plain: PathBuf = temp_dir.join("plain-0.6.26-dynamic.wasm");
    let out_plain_str: String = out_plain.to_string_lossy().into_owned();
    let cli_plain: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "dynamic-wasm",
        "--title",
        "Plain Title",
        "--version",
        "0.6.26",
        "--out",
        out_plain_str.as_str(),
    ])
    .unwrap();
    let plain_out: String = execute_cli(&cli_plain).unwrap();
    assert!(plain_out.contains("Wrote verified dynamic .wasm v0.6.26"));
    assert!(plain_out.contains("euv_render=true"));
    let empty_title: io::Error =
        emit_dynamic_wasm_release_artifact(&out_plain, "   ", "0.6.26", None).unwrap_err();
    assert_eq!(empty_title.kind(), ErrorKind::InvalidInput);
    let bad_ver: io::Error =
        emit_dynamic_wasm_release_artifact(&out_plain, "Title", "invalid-ver", None).unwrap_err();
    assert_eq!(bad_ver.kind(), ErrorKind::InvalidInput);
    let bad_accent: io::Error =
        emit_dynamic_wasm_release_artifact(&out_plain, "Title", "0.6.26", Some("ZZZZZZ"))
            .unwrap_err();
    assert_eq!(bad_accent.kind(), ErrorKind::InvalidInput);
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

fn push_test_wasm_leb_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn push_test_wasm_section(module: &mut Vec<u8>, id: u8, payload: &[u8]) {
    module.push(id);
    push_test_wasm_leb_u32(module, payload.len() as u32);
    module.extend_from_slice(payload);
}

fn push_test_wasm_func_type(out: &mut Vec<u8>, params: &[u8], results: &[u8]) {
    out.push(0x60);
    push_test_wasm_leb_u32(out, params.len() as u32);
    out.extend_from_slice(params);
    push_test_wasm_leb_u32(out, results.len() as u32);
    out.extend_from_slice(results);
}

fn push_test_wasm_export(out: &mut Vec<u8>, name: &str, kind: u8, idx: u32) {
    push_test_wasm_leb_u32(out, name.len() as u32);
    out.extend_from_slice(name.as_bytes());
    out.push(kind);
    push_test_wasm_leb_u32(out, idx);
}

fn push_test_wasm_body(out: &mut Vec<u8>, instrs: &[u8]) {
    let mut body: Vec<u8> = vec![0x00];
    body.extend_from_slice(instrs);
    body.push(0x0b);
    push_test_wasm_leb_u32(out, body.len() as u32);
    out.extend_from_slice(&body);
}

fn push_test_wasm_sleb_i32(out: &mut Vec<u8>, mut value: i32) {
    loop {
        let mut byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if !done {
            byte |= 0x80;
        }
        out.push(byte);
        if done {
            break;
        }
    }
}

fn encode_minimal_test_guest_display_list(with_command: bool) -> Vec<u8> {
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(1280.0, 800.0));
    dl.set_scale_factor(1.0);
    if with_command {
        dl.push(DrawCommand::Clear(Color::rgba(16, 24, 39, 255)));
    }
    let mut out: Vec<u8> = Vec::new();
    let _: Result<(), GuestAbiError> = DisplayListWireCodec::encode(&dl, &mut out);
    out
}

fn build_test_guest_render_body(dl_offset: i32, dl_len: usize) -> Vec<u8> {
    let mut body: Vec<u8> = vec![0x20, 0x03, 0x41];
    push_test_wasm_sleb_i32(&mut body, dl_offset);
    body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x04, 0x41]);
    push_test_wasm_sleb_i32(&mut body, dl_len as i32);
    body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00]);
    body
}

fn push_test_wasm_data_section(module: &mut Vec<u8>, mem_offset: i32, payload: &[u8]) {
    let mut data_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut data_sec, 1);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    push_test_wasm_sleb_i32(&mut data_sec, mem_offset);
    data_sec.push(0x0b);
    push_test_wasm_leb_u32(&mut data_sec, payload.len() as u32);
    data_sec.extend_from_slice(payload);
    push_test_wasm_section(module, 11, &data_sec);
}

fn build_minimal_guest_abi_wasm(abi_version: u8, omit_shutdown: bool) -> Vec<u8> {
    let dl_bytes: Vec<u8> = encode_minimal_test_guest_display_list(true);
    let render_body: Vec<u8> = build_test_guest_render_body(4_096, dl_bytes.len());
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut type_sec, 6);
    push_test_wasm_func_type(&mut type_sec, &[], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    push_test_wasm_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    push_test_wasm_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[], &[]);
    push_test_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u8; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut func_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut func_sec, func_types.len() as u32);
    func_sec.extend_from_slice(&func_types);
    push_test_wasm_section(&mut module, 3, &func_sec);
    let mem_sec: [u8; 3] = [0x01, 0x00, 0x01];
    push_test_wasm_section(&mut module, 5, &mem_sec);
    let export_count: u32 = if omit_shutdown { 10 } else { 11 };
    let mut exp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut exp_sec, export_count);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_MEMORY, 0x02, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ABI_VERSION, 0x00, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ALLOC, 0x00, 1);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_DEALLOC, 0x00, 2);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_INIT, 0x00, 3);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_HANDLE_EVENT, 0x00, 4);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_TICK, 0x00, 5);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RENDER, 0x00, 6);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RESTORE_STATE, 0x00, 8);
    if !omit_shutdown {
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SHUTDOWN, 0x00, 9);
    }
    push_test_wasm_section(&mut module, 7, &exp_sec);
    let mut code_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut code_sec, 10);
    push_test_wasm_body(&mut code_sec, &[0x41, abi_version]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0xc0, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x42, 0x00]);
    push_test_wasm_body(&mut code_sec, &render_body);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_section(&mut module, 10, &code_sec);
    push_test_wasm_data_section(&mut module, 4_096, &dl_bytes);
    module
}

#[test]
fn euv_update_build_guest_plan_verifies_abi_v2_gzip_and_rejects_invalid_modules() {
    let temp_dir: PathBuf = make_temp_test_dir("build-guest");
    let plan_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "build-guest",
        "--package",
        "euv-showcase",
        "--version",
        "v0.74.0",
        "--features",
        "extra-feat",
        "--gzip",
        "--plan",
    ])
    .unwrap();
    let plan_json: String = execute_cli(&plan_cli).unwrap();
    let plan_report: GuestWasmBuildReport = from_str(&plan_json).unwrap();
    assert_eq!(plan_report.get_version(), "0.74.0");
    assert_eq!(plan_report.get_abi_version(), GUEST_APP_ABI_VERSION);
    let args: &Vec<String> = plan_report.get_cargo_args();
    assert!(args.iter().any(|a: &String| a == "wasm32-unknown-unknown"));
    assert!(args.iter().any(|a: &String| a == "--no-default-features"));
    assert!(args.iter().any(|a: &String| a == "guest-wasm,extra-feat"));
    assert!(args.iter().any(|a: &String| a == "--release"));
    assert!(args.iter().any(|a: &String| a == "euv-showcase"));
    let debug_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "build-guest",
        "--default-features",
        "--debug",
        "--plan",
    ])
    .unwrap();
    let debug_report: GuestWasmBuildReport = from_str(&execute_cli(&debug_cli).unwrap()).unwrap();
    assert!(
        !debug_report
            .get_cargo_args()
            .iter()
            .any(|a: &String| a == "--no-default-features")
    );
    assert!(
        !debug_report
            .get_cargo_args()
            .iter()
            .any(|a: &String| a == "--release")
    );
    let valid_wasm_bytes: Vec<u8> =
        build_minimal_guest_abi_wasm(GUEST_APP_ABI_VERSION as u8, false);
    let input_path: PathBuf = temp_dir.join("input-guest.wasm");
    fs::write(&input_path, &valid_wasm_bytes).unwrap();
    let out_path: PathBuf = temp_dir.join("out").join("euv-0.74.0-guest.wasm");
    let input_str: String = input_path.to_string_lossy().into_owned();
    let out_str: String = out_path.to_string_lossy().into_owned();
    let run_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "build-guest",
        "--input-wasm",
        input_str.as_str(),
        "--out",
        out_str.as_str(),
        "--version",
        "0.74.0",
        "--skip-wasm-opt",
        "--gzip",
        "--json",
    ])
    .unwrap();
    let report_json: String = execute_cli(&run_cli).unwrap();
    let report: GuestWasmBuildReport = from_str(&report_json).unwrap();
    assert_eq!(report.get_abi_version(), GUEST_APP_ABI_VERSION);
    assert_eq!(report.get_version(), "0.74.0");
    assert_eq!(report.get_byte_length(), valid_wasm_bytes.len());
    assert_eq!(
        *report.get_sha256(),
        DynamicCrypto::sha256_hex(&valid_wasm_bytes)
    );
    assert_eq!(report.get_verified_exports().len(), 11);
    assert!(!report.get_wasm_opt_applied());
    let gz_path_str: &str = report
        .try_get_gzip_path()
        .as_deref()
        .expect("gzip output path must be populated");
    let gz_bytes: Vec<u8> = fs::read(gz_path_str).unwrap();
    assert_eq!(report.get_gzip_byte_length(), Some(gz_bytes.len()));
    assert_eq!(
        report.try_get_gzip_sha256().as_deref(),
        Some(DynamicCrypto::sha256_hex(&gz_bytes).as_str())
    );
    let roundtrip_wasm: Vec<u8> = Cli::gzip_decompress(&gz_bytes).unwrap();
    assert_eq!(roundtrip_wasm, valid_wasm_bytes);
    let plain_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "build-guest",
        "--input-wasm",
        input_str.as_str(),
        "--path",
        temp_dir.to_string_lossy().as_ref(),
        "--package",
        "euv-showcase",
        "--version",
        "0.74.0",
        "--skip-wasm-opt",
    ])
    .unwrap();
    let plain_summary: String = execute_cli(&plain_cli).unwrap();
    assert!(plain_summary.contains("Wrote verified guest .wasm v0.74.0"));
    assert!(plain_summary.contains("abi=2"));
    let bad_abi_bytes: Vec<u8> = build_minimal_guest_abi_wasm(1, false);
    let bad_abi_err: io::Error = validate_guest_wasm_bytes(&bad_abi_bytes, "0.74.0").unwrap_err();
    assert_eq!(bad_abi_err.kind(), ErrorKind::InvalidData);
    let missing_exp_bytes: Vec<u8> =
        build_minimal_guest_abi_wasm(GUEST_APP_ABI_VERSION as u8, true);
    let missing_exp_err: io::Error =
        validate_guest_wasm_bytes(&missing_exp_bytes, "0.74.0").unwrap_err();
    assert_eq!(missing_exp_err.kind(), ErrorKind::InvalidData);
    let corrupt_err: io::Error = validate_guest_wasm_bytes(b"not-wasm", "0.74.0").unwrap_err();
    assert_eq!(corrupt_err.kind(), ErrorKind::InvalidData);
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

fn build_trapping_guest_abi_wasm(trap_on_start: bool, trap_on_abi: bool) -> Vec<u8> {
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut type_sec, 6);
    push_test_wasm_func_type(&mut type_sec, &[], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    push_test_wasm_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    push_test_wasm_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[], &[]);
    push_test_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u8; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut func_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut func_sec, func_types.len() as u32);
    func_sec.extend_from_slice(&func_types);
    push_test_wasm_section(&mut module, 3, &func_sec);
    let mem_sec: [u8; 3] = [0x01, 0x00, 0x01];
    push_test_wasm_section(&mut module, 5, &mem_sec);
    let mut exp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut exp_sec, 11);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_MEMORY, 0x02, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ABI_VERSION, 0x00, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ALLOC, 0x00, 1);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_DEALLOC, 0x00, 2);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_INIT, 0x00, 3);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_HANDLE_EVENT, 0x00, 4);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_TICK, 0x00, 5);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RENDER, 0x00, 6);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RESTORE_STATE, 0x00, 8);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SHUTDOWN, 0x00, 9);
    push_test_wasm_section(&mut module, 7, &exp_sec);
    if trap_on_start {
        let mut start_sec: Vec<u8> = Vec::new();
        push_test_wasm_leb_u32(&mut start_sec, 9);
        push_test_wasm_section(&mut module, 8, &start_sec);
    }
    let mut code_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut code_sec, 10);
    if trap_on_abi {
        push_test_wasm_body(&mut code_sec, &[0x00]);
    } else {
        push_test_wasm_body(&mut code_sec, &[0x41, GUEST_APP_ABI_VERSION as u8]);
    }
    push_test_wasm_body(&mut code_sec, &[0x41, 0xc0, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x42, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x01]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    if trap_on_start {
        push_test_wasm_body(&mut code_sec, &[0x00]);
    } else {
        push_test_wasm_body(&mut code_sec, &[]);
    }
    push_test_wasm_section(&mut module, 10, &code_sec);
    module
}

#[test]
fn euv_update_build_guest_error_paths_dedup_features_and_wasm_opt_probe() {
    let temp_dir: PathBuf = make_temp_test_dir("build-guest-edges");
    let mut cfg_args: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
    let _: &mut GuestWasmBuildConfig = cfg_args
        .set_manifest_dir(temp_dir.clone())
        .set_version("v0.74.0".to_string())
        .set_extra_features(vec![
            "   ".to_string(),
            "guest-wasm".to_string(),
            "alpha".to_string(),
            "alpha".to_string(),
            " beta ".to_string(),
        ])
        .set_no_default_features(false)
        .set_release(false);
    let resolved_args: Vec<String> = resolve_guest_wasm_cargo_args(&cfg_args);
    assert!(
        resolved_args
            .iter()
            .any(|arg: &String| arg == "guest-wasm,alpha,beta")
    );
    assert!(!resolved_args.iter().any(|arg: &String| arg == "--release"));
    assert!(!resolved_args.iter().any(|arg: &String| arg == "-p"));
    let start_trap_bytes: Vec<u8> = build_trapping_guest_abi_wasm(true, false);
    let start_trap_err: io::Error =
        validate_guest_wasm_bytes(&start_trap_bytes, "0.74.0").unwrap_err();
    assert_eq!(start_trap_err.kind(), ErrorKind::InvalidData);
    let abi_trap_bytes: Vec<u8> = build_trapping_guest_abi_wasm(false, true);
    let abi_trap_err: io::Error = validate_guest_wasm_bytes(&abi_trap_bytes, "0.74.0").unwrap_err();
    assert_eq!(abi_trap_err.kind(), ErrorKind::InvalidData);
    let mut missing_cargo_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
    let _: &mut GuestWasmBuildConfig = missing_cargo_cfg
        .set_manifest_dir(temp_dir.clone())
        .set_version("0.74.0".to_string())
        .set_skip_wasm_opt(true);
    let cargo_fail_err: io::Error = build_guest_wasm_app(&missing_cargo_cfg).unwrap_err();
    assert_eq!(cargo_fail_err.kind(), ErrorKind::Other);
    let mut missing_input_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
    let _: &mut GuestWasmBuildConfig = missing_input_cfg
        .set_manifest_dir(temp_dir.clone())
        .set_input_wasm(Some(temp_dir.join("does-not-exist.wasm")))
        .set_version("0.74.0".to_string())
        .set_skip_wasm_opt(true);
    let missing_input_err: io::Error = build_guest_wasm_app(&missing_input_cfg).unwrap_err();
    assert_eq!(missing_input_err.kind(), ErrorKind::NotFound);
    let valid_wasm_bytes: Vec<u8> =
        build_minimal_guest_abi_wasm(GUEST_APP_ABI_VERSION as u8, false);
    let input_path: PathBuf = temp_dir.join("valid-opt-input.wasm");
    fs::write(&input_path, &valid_wasm_bytes).unwrap();
    let mut default_out_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
    let _: &mut GuestWasmBuildConfig = default_out_cfg
        .set_manifest_dir(temp_dir.clone())
        .set_input_wasm(Some(input_path.clone()))
        .set_version("V0.74.0".to_string())
        .set_skip_wasm_opt(false)
        .set_emit_gzip(false);
    let report: GuestWasmBuildReport = build_guest_wasm_app(&default_out_cfg).unwrap();
    assert_eq!(report.get_version(), "0.74.0");
    assert_eq!(report.get_abi_version(), GUEST_APP_ABI_VERSION);
    assert!(
        report
            .get_out_path()
            .ends_with(GUEST_BUILD_DEFAULT_FILENAME)
    );
    assert!(report.try_get_gzip_path().is_none());
    assert!(report.get_gzip_byte_length().is_none());
    assert!(report.try_get_gzip_sha256().is_none());
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn three_tier_update_scope_cli_validation_and_embedded_proxy_parity() {
    assert_eq!(UpdateScopeArg::Component.as_str(), "component");
    assert_eq!(UpdateScopeArg::Page.as_str(), "page");
    assert_eq!(UpdateScopeArg::App.as_str(), "app");
    assert_eq!(
        UpdateScopeArg::Component.required_host_abi(),
        DYNAMIC_HOST_ABI_V1
    );
    assert_eq!(
        UpdateScopeArg::Page.required_host_abi(),
        DYNAMIC_HOST_ABI_V1
    );
    assert_eq!(
        UpdateScopeArg::App.required_host_abi(),
        GUEST_APP_ABI_VERSION
    );
    assert_eq!(
        UpdateScopeArg::parse_token("component"),
        Some(UpdateScopeArg::Component)
    );
    assert_eq!(
        UpdateScopeArg::parse_token("PARTIAL"),
        Some(UpdateScopeArg::Component)
    );
    assert_eq!(
        UpdateScopeArg::parse_token("page"),
        Some(UpdateScopeArg::Page)
    );
    assert_eq!(
        UpdateScopeArg::parse_token("route"),
        Some(UpdateScopeArg::Page)
    );
    assert_eq!(
        UpdateScopeArg::parse_token("app"),
        Some(UpdateScopeArg::App)
    );
    assert_eq!(
        UpdateScopeArg::parse_token("global"),
        Some(UpdateScopeArg::App)
    );
    assert_eq!(UpdateScopeArg::parse_token("unknown"), None);
    let v1_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm("Tier V1", 1, 0x2563EB);
    let v2_wasm: Vec<u8> = build_minimal_guest_abi_wasm(GUEST_APP_ABI_VERSION as u8, false);
    let val_v1_comp: DynamicWasmValidation =
        validate_scoped_wasm_bytes(&v1_wasm, Some(UpdateScopeArg::Component)).unwrap();
    assert_eq!(val_v1_comp.get_abi_version(), DYNAMIC_HOST_ABI_V1);
    let val_v1_page: DynamicWasmValidation =
        validate_scoped_wasm_bytes(&v1_wasm, Some(UpdateScopeArg::Page)).unwrap();
    assert_eq!(val_v1_page.get_abi_version(), DYNAMIC_HOST_ABI_V1);
    let val_v1_auto: DynamicWasmValidation = validate_scoped_wasm_bytes(&v1_wasm, None).unwrap();
    assert_eq!(val_v1_auto.get_abi_version(), DYNAMIC_HOST_ABI_V1);
    assert!(validate_scoped_wasm_bytes(&v1_wasm, Some(UpdateScopeArg::App)).is_err());
    let val_v2_app: DynamicWasmValidation =
        validate_scoped_wasm_bytes(&v2_wasm, Some(UpdateScopeArg::App)).unwrap();
    assert_eq!(val_v2_app.get_abi_version(), GUEST_APP_ABI_VERSION);
    assert_eq!(val_v2_app.get_exports().len(), 11);
    let val_v2_auto: DynamicWasmValidation = validate_scoped_wasm_bytes(&v2_wasm, None).unwrap();
    assert_eq!(val_v2_auto.get_abi_version(), GUEST_APP_ABI_VERSION);
    assert!(validate_scoped_wasm_bytes(&v2_wasm, Some(UpdateScopeArg::Component)).is_err());
    assert!(validate_scoped_wasm_bytes(&v2_wasm, Some(UpdateScopeArg::Page)).is_err());
    assert!(validate_scoped_wasm_bytes(b"not-wasm", None).is_err());
    assert_eq!(
        resolve_manifest_scope_abi(None, None, None).unwrap(),
        (None, DYNAMIC_HOST_ABI_V1)
    );
    assert_eq!(
        resolve_manifest_scope_abi(Some("app"), None, None).unwrap(),
        (Some(UpdateScopeArg::App), GUEST_APP_ABI_VERSION)
    );
    assert_eq!(
        resolve_manifest_scope_abi(Some("component"), Some("1"), None).unwrap(),
        (Some(UpdateScopeArg::Component), DYNAMIC_HOST_ABI_V1)
    );
    assert_eq!(
        resolve_manifest_scope_abi(None, None, Some(UpdateScopeArg::App)).unwrap(),
        (Some(UpdateScopeArg::App), GUEST_APP_ABI_VERSION)
    );
    assert!(resolve_manifest_scope_abi(Some("app"), Some("1"), None).is_err());
    assert!(resolve_manifest_scope_abi(Some("page"), Some("2"), None).is_err());
    assert!(resolve_manifest_scope_abi(Some("bogus"), None, None).is_err());
    let temp_dir: PathBuf = make_temp_test_dir("three-tier-ota");
    let store_dir: PathBuf = temp_dir.join("store");
    let store: UpdateStore = UpdateStore::new(store_dir.clone());
    let signing_key: &str = "0123456789abcdef0123456789abcdef";
    let comp_rep: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (None, Some("hero_banner"), Some(UpdateScopeArg::Component)),
            &v1_wasm,
            signing_key.as_bytes(),
        )
        .unwrap();
    assert_eq!(comp_rep.get_scope(), "component");
    assert_eq!(comp_rep.get_host_abi(), DYNAMIC_HOST_ABI_V1);
    let page_rep: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (Some("/promo"), None, Some(UpdateScopeArg::Page)),
            &v1_wasm,
            signing_key.as_bytes(),
        )
        .unwrap();
    assert_eq!(page_rep.get_scope(), "page");
    assert_eq!(page_rep.get_host_abi(), DYNAMIC_HOST_ABI_V1);
    let app_rep: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (None, None, Some(UpdateScopeArg::App)),
            &v2_wasm,
            signing_key.as_bytes(),
        )
        .unwrap();
    assert_eq!(app_rep.get_scope(), "app");
    assert_eq!(app_rep.get_host_abi(), GUEST_APP_ABI_VERSION);
    let app_non_wasm_err: io::Error = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (None, None, Some(UpdateScopeArg::App)),
            b"{}",
            signing_key.as_bytes(),
        )
        .unwrap_err();
    assert_eq!(app_non_wasm_err.kind(), ErrorKind::InvalidData);
    let resp_app: EmbeddedOtaResponse = handle_embedded_v1_ota_request(
        &store,
        "GET",
        "/v1/projects/demo/channels/prod/manifest?scope=app",
        None,
        None,
    )
    .unwrap();
    assert_eq!(resp_app.get_status_code(), 200);
    assert!(
        resp_app.get_headers().iter().any(|hdr: &(String, String)| {
            hdr.0 == OTA_HDR_X_UPDATE_SCOPE_TITLE && hdr.1 == "app"
        })
    );
    assert!(
        resp_app
            .get_headers()
            .iter()
            .any(|hdr: &(String, String)| { hdr.0 == OTA_HDR_X_HOST_ABI_TITLE && hdr.1 == "2" })
    );
    let resp_page: EmbeddedOtaResponse = handle_embedded_v1_ota_request(
        &store,
        "GET",
        "/v1/projects/demo/channels/prod/manifest?scope=page",
        None,
        None,
    )
    .unwrap();
    assert_eq!(resp_page.get_status_code(), 200);
    assert!(
        resp_page
            .get_headers()
            .iter()
            .any(|hdr: &(String, String)| {
                hdr.0 == OTA_HDR_X_UPDATE_SCOPE_TITLE && hdr.1 == "page"
            })
    );
    assert!(
        resp_page
            .get_headers()
            .iter()
            .any(|hdr: &(String, String)| { hdr.0 == OTA_HDR_X_HOST_ABI_TITLE && hdr.1 == "1" })
    );
    let resp_conflict: EmbeddedOtaResponse = handle_embedded_v1_ota_request(
        &store,
        "GET",
        "/v1/projects/demo/channels/prod/manifest?scope=app&abi=1",
        None,
        None,
    )
    .unwrap();
    assert_eq!(resp_conflict.get_status_code(), 409);
    let resp_bad_scope: EmbeddedOtaResponse = handle_embedded_v1_ota_request(
        &store,
        "GET",
        "/v1/projects/demo/channels/prod/manifest?scope=invalid",
        None,
        None,
    )
    .unwrap();
    assert_eq!(resp_bad_scope.get_status_code(), 409);
    let serve_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "serve",
        "--store",
        store_dir.to_string_lossy().as_ref(),
        "--scope",
        "app",
        "--plan",
    ])
    .unwrap();
    let serve_plan: String = execute_cli(&serve_cli).unwrap();
    assert!(serve_plan.contains("\"default_scope\": \"app\""));
    let v2_path: PathBuf = temp_dir.join("guest-app.wasm");
    fs::write(&v2_path, &v2_wasm).unwrap();
    let push_app_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "push",
        "--store",
        store_dir.to_string_lossy().as_ref(),
        "--project",
        "demo",
        "--channel",
        "prod",
        "--scope",
        "app",
        "--file",
        v2_path.to_string_lossy().as_ref(),
        "--signing-key",
        signing_key,
    ])
    .unwrap();
    let push_app_json: String = execute_cli(&push_app_cli).unwrap();
    assert!(push_app_json.contains("\"scope\": \"app\""));
    assert!(push_app_json.contains("\"host_abi\": 2"));
    let watch_app_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "watch",
        "--store",
        store_dir.to_string_lossy().as_ref(),
        "--project",
        "demo",
        "--channel",
        "prod",
        "--scope",
        "app",
        "--file",
        v2_path.to_string_lossy().as_ref(),
        "--once",
        "--signing-key",
        signing_key,
    ])
    .unwrap();
    let watch_app_json: String = execute_cli(&watch_app_cli).unwrap();
    assert!(watch_app_json.contains("\"scope\": \"app\""));
    let guest_plan_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "build-guest",
        "--scope",
        "app",
        "--version",
        "0.74.1",
        "--plan",
    ])
    .unwrap();
    let guest_plan_json: String = execute_cli(&guest_plan_cli).unwrap();
    assert!(guest_plan_json.contains("\"scope\": \"app\""));
    let guest_bad_scope_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "build-guest",
        "--scope",
        "component",
        "--plan",
    ])
    .unwrap();
    let guest_bad_err: io::Error = execute_cli(&guest_bad_scope_cli).unwrap_err();
    assert_eq!(guest_bad_err.kind(), ErrorKind::InvalidInput);
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
}

fn push_test_wasm_import_func(out: &mut Vec<u8>, module: &str, name: &str, type_idx: u32) {
    push_test_wasm_leb_u32(out, module.len() as u32);
    out.extend_from_slice(module.as_bytes());
    push_test_wasm_leb_u32(out, name.len() as u32);
    out.extend_from_slice(name.as_bytes());
    out.push(0x00);
    push_test_wasm_leb_u32(out, type_idx);
}

fn build_polluted_bindgen_guest_wasm() -> Vec<u8> {
    let dl_bytes: Vec<u8> = encode_minimal_test_guest_display_list(true);
    let render_body: Vec<u8> = build_test_guest_render_body(4_096, dl_bytes.len());
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut type_sec, 6);
    push_test_wasm_func_type(&mut type_sec, &[], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    push_test_wasm_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    push_test_wasm_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[], &[]);
    push_test_wasm_section(&mut module, 1, &type_sec);

    let mut imp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut imp_sec, 1);
    push_test_wasm_import_func(
        &mut imp_sec,
        "__wbindgen_externref_xform__",
        "__wbindgen_externref_statics_end",
        0,
    );
    push_test_wasm_section(&mut module, 2, &imp_sec);

    let func_types: [u8; 12] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5, 0, 0];
    let mut func_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut func_sec, func_types.len() as u32);
    func_sec.extend_from_slice(&func_types);
    push_test_wasm_section(&mut module, 3, &func_sec);

    let table_sec: [u8; 4] = [0x01, 0x70, 0x00, 0x02];
    push_test_wasm_section(&mut module, 4, &table_sec);

    let mem_sec: [u8; 3] = [0x01, 0x00, 0x01];
    push_test_wasm_section(&mut module, 5, &mem_sec);

    let mut exp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut exp_sec, 12);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_MEMORY, 0x02, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ABI_VERSION, 0x00, 1);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ALLOC, 0x00, 2);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_DEALLOC, 0x00, 3);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_INIT, 0x00, 4);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_HANDLE_EVENT, 0x00, 5);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_TICK, 0x00, 6);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RENDER, 0x00, 7);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 8);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RESTORE_STATE, 0x00, 9);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SHUTDOWN, 0x00, 10);
    push_test_wasm_export(&mut exp_sec, "__externref_table_dealloc", 0x00, 11);
    push_test_wasm_section(&mut module, 7, &exp_sec);

    let elem_sec: [u8; 7] = [0x01, 0x00, 0x41, 0x00, 0x0b, 0x01, 11];
    push_test_wasm_section(&mut module, 9, &elem_sec);

    let mut code_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut code_sec, 12);
    push_test_wasm_body(&mut code_sec, &[0x41, GUEST_APP_ABI_VERSION as u8]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0xc0, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x42, 0x00]);
    push_test_wasm_body(&mut code_sec, &render_body);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_body(&mut code_sec, &[0x10, 0x00]);
    push_test_wasm_body(
        &mut code_sec,
        &[0x43, 0x10, 0x00, 0x00, 0x00, 0x1a, 0x41, 0x07],
    );
    push_test_wasm_section(&mut module, 10, &code_sec);
    push_test_wasm_data_section(&mut module, 4_096, &dl_bytes);
    module
}

#[test]
fn guest_wasm_sanitizer_strips_dead_bindgen_exports_and_stubs_only_exact_callers() {
    let polluted: Vec<u8> = build_polluted_bindgen_guest_wasm();
    assert!(validate_guest_wasm_bytes(&polluted, "0.74.1").is_err());

    let (stripped, changed_exp): (Vec<u8>, bool) = strip_non_abi_guest_wasm_exports(&polluted);
    assert!(changed_exp);
    let (_, changed_again): (Vec<u8>, bool) = strip_non_abi_guest_wasm_exports(&stripped);
    assert!(!changed_again);

    let (stubbed, changed_stub): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&stripped);
    assert!(changed_stub);
    let (_, stub_again): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&stubbed);
    assert!(!stub_again);
    assert!(
        stubbed
            .windows(8)
            .any(|w: &[u8]| w == [0x43, 0x10, 0x00, 0x00, 0x00, 0x1a, 0x41, 0x07]),
        "live function with 0x10 0x00 inside f32.const immediate must not be stubbed"
    );

    let (bad_out, bad_changed): (Vec<u8>, bool) = strip_non_abi_guest_wasm_exports(&[0x00, 0x01]);
    assert!(!bad_changed && bad_out == vec![0x00, 0x01]);
    let (_, bad_stub): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&[0x00, 0x01]);
    assert!(!bad_stub);

    let has_wasm_opt: bool = Command::new(BIN_WASM_OPT)
        .arg("--version")
        .output()
        .map(|o: Output| o.status.success())
        .unwrap_or(false);
    if has_wasm_opt {
        let temp_dir: PathBuf = make_temp_test_dir("guest-bindgen-sanitize");
        let polluted_path: PathBuf = temp_dir.join("polluted.wasm");
        let out_path: PathBuf = temp_dir.join("clean-guest.wasm");
        fs::write(&polluted_path, &polluted).unwrap();
        let mut cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
        let _: &mut GuestWasmBuildConfig = cfg
            .set_manifest_dir(temp_dir.clone())
            .set_input_wasm(Some(polluted_path))
            .set_out_path(Some(out_path.clone()))
            .set_version("0.74.1".to_string())
            .set_skip_wasm_opt(false);
        let report: GuestWasmBuildReport =
            build_guest_wasm_app(&cfg).expect("sanitizer + wasm-opt must yield valid ABI v2 wasm");
        assert_eq!(report.get_abi_version(), GUEST_APP_ABI_VERSION);
        assert!(out_path.is_file());
        let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
    }

    let mut targets: HashSet<u32> = HashSet::new();
    let _: bool = targets.insert(3);
    let complex_no_hit: Vec<u8> = vec![
        0x01, 0x02, 0x7f, 0x02, 0x40, 0x03, 0x00, 0x0c, 0x00, 0x0e, 0x01, 0x00, 0x00, 0x11, 0x00,
        0x00, 0x1c, 0x01, 0x7f, 0x20, 0x00, 0x28, 0x02, 0x00, 0x3f, 0x00, 0x41, 0x80, 0x01, 0x42,
        0x00, 0x43, 0x10, 0x03, 0x00, 0x00, 0x44, 0x10, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0xd0, 0x70, 0xfc, 0x08, 0x00, 0x00, 0xfc, 0x09, 0x00, 0xfc, 0x00, 0xfd, 0x00, 0x02, 0x00,
        0xfd, 0x54, 0x02, 0x00, 0x00, 0xfd, 0x0c, 0x10, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xfd, 0x15, 0x00, 0xfd, 0x0f, 0xfe, 0x03,
        0x00, 0xfe, 0x10, 0x02, 0x00, 0x10, 0x01, 0x0b,
    ];
    assert!(!wasm_body_calls_any_func(&complex_no_hit, &targets));
    assert!(wasm_body_calls_any_func(
        &[0x00, 0x10, 0x03, 0x0b],
        &targets
    ));
    assert!(wasm_body_calls_any_func(
        &[0x00, 0xd2, 0x03, 0x0b],
        &targets
    ));
    assert!(!wasm_body_calls_any_func(&[], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0x02], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0x10], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0x0e], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0x11, 0x00], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0x1c], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0x41, 0x80], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0xfc], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0xfd], &targets));
    assert!(!wasm_body_calls_any_func(&[0x00, 0xfe], &targets));

    let extra_trunc_bodies: [&[u8]; 14] = [
        &[0x01, 0x01],
        &[0x00, 0x02, 0x80],
        &[0x00, 0x0c],
        &[0x00, 0x20],
        &[0x00, 0x0e, 0x01, 0x00],
        &[0x00, 0x28, 0x00],
        &[0x00, 0xfc, 0x08, 0x00],
        &[0x00, 0xfc, 0x09],
        &[0x00, 0xfd, 0x00, 0x00],
        &[0x00, 0xfe, 0x10, 0x00],
        &[0x80, 0x80, 0x80, 0x80, 0x80, 0x00],
        &[
            0x00, 0x41, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00,
        ],
        &[
            0x00, 0x02, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00,
        ],
        &[0x00, 0x28],
    ];
    for sample in extra_trunc_bodies.into_iter() {
        assert!(!wasm_body_calls_any_func(sample, &targets));
    }

    let hdr: [u8; 8] = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let bad_export_payloads: [&[u8]; 6] = [
        &[0x07],
        &[0x07, 0x05, 0x00],
        &[0x07, 0x00],
        &[0x07, 0x01, 0x01],
        &[0x07, 0x03, 0x01, 0x05, b'a'],
        &[0x07, 0x04, 0x01, 0x01, b'a', 0x00],
    ];
    for tail in bad_export_payloads.into_iter() {
        let mut buf: Vec<u8> = hdr.to_vec();
        buf.extend_from_slice(tail);
        let (_, ch_e): (Vec<u8>, bool) = strip_non_abi_guest_wasm_exports(&buf);
        assert!(!ch_e);
        let (_, ch_s): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&buf);
        assert!(!ch_s);
    }

    let mut multi_imp_mod: Vec<u8> = hdr.to_vec();
    let mut imp_all: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut imp_all, 6);
    push_test_wasm_import_func(&mut imp_all, "euv_host", "ping", 0);
    push_test_wasm_import_func(&mut imp_all, "__wbindgen_placeholder__", "drop", 0);
    imp_all.extend_from_slice(&[1, b'm', 1, b't', 0x01, 0x70, 0x01, 0x01, 0x04]);
    imp_all.extend_from_slice(&[1, b'm', 1, b'u', 0x01, 0x70, 0x00, 0x01]);
    imp_all.extend_from_slice(&[1, b'm', 1, b'p', 0x02, 0x01, 0x01, 0x02]);
    imp_all.extend_from_slice(&[1, b'm', 1, b'g', 0x03, 0x7f, 0x00]);
    push_test_wasm_section(&mut multi_imp_mod, 2, &imp_all);
    let mut code_ok: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut code_ok, 1);
    push_test_wasm_body(&mut code_ok, &[0x10, 0x01]);
    push_test_wasm_section(&mut multi_imp_mod, 10, &code_ok);
    let (_, multi_stubbed): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&multi_imp_mod);
    assert!(multi_stubbed);

    let bad_import_and_code_tails: [Vec<u8>; 15] = [
        vec![0x02, 0x00],
        vec![0x02, 0x01, 0x01],
        vec![0x02, 0x03, 0x01, 0x05, b'a'],
        vec![0x02, 0x03, 0x01, 0x01, b'a'],
        vec![0x02, 0x05, 0x01, 0x01, b'a', 0x01, b'b'],
        vec![0x02, 0x06, 0x01, 0x01, b'a', 0x01, b'b', 0x00],
        vec![0x02, 0x07, 0x01, 0x01, b'a', 0x01, b'b', 0x01, 0x70],
        vec![0x02, 0x08, 0x01, 0x01, b'a', 0x01, b'b', 0x01, 0x70, 0x00],
        vec![
            0x02, 0x09, 0x01, 0x01, b'a', 0x01, b'b', 0x01, 0x70, 0x01, 0x01,
        ],
        vec![0x02, 0x06, 0x01, 0x01, b'a', 0x01, b'b', 0x02],
        vec![0x02, 0x07, 0x01, 0x01, b'a', 0x01, b'b', 0x02, 0x00],
        vec![0x02, 0x08, 0x01, 0x01, b'a', 0x01, b'b', 0x02, 0x01, 0x01],
        vec![0x02, 0x06, 0x01, 0x01, b'a', 0x01, b'b', 0x09],
        {
            let mut m: Vec<u8> = Vec::new();
            let mut im: Vec<u8> = Vec::new();
            push_test_wasm_leb_u32(&mut im, 1);
            push_test_wasm_import_func(&mut im, "__wbindgen_placeholder__", "x", 0);
            push_test_wasm_section(&mut m, 2, &im);
            m.extend_from_slice(&[0x0a, 0x00]);
            m
        },
        {
            let mut m: Vec<u8> = Vec::new();
            let mut im: Vec<u8> = Vec::new();
            push_test_wasm_leb_u32(&mut im, 1);
            push_test_wasm_import_func(&mut im, "__wbindgen_placeholder__", "x", 0);
            push_test_wasm_section(&mut m, 2, &im);
            m.extend_from_slice(&[0x0a, 0x01, 0x01]);
            m
        },
    ];
    for tail in bad_import_and_code_tails.iter() {
        let mut buf: Vec<u8> = hdr.to_vec();
        buf.extend_from_slice(tail);
        let (_, ch): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&buf);
        assert!(!ch);
    }
    let mut bad_code_oob: Vec<u8> = hdr.to_vec();
    let mut im_oob: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut im_oob, 1);
    push_test_wasm_import_func(&mut im_oob, "__wbindgen_placeholder__", "x", 0);
    push_test_wasm_section(&mut bad_code_oob, 2, &im_oob);
    bad_code_oob.extend_from_slice(&[0x0a, 0x03, 0x01, 0x05, 0x00]);
    assert!(!stub_dead_wasm_bindgen_callers(&bad_code_oob).1);

    if has_wasm_opt {
        let temp_dir: PathBuf = make_temp_test_dir("guest-bindgen-skip-opt");
        let polluted_skip: PathBuf = temp_dir.join("polluted-skip.wasm");
        let out_skip: PathBuf = temp_dir.join("clean-skip.wasm");
        let mut call_ind_mod: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
        let mut type_sec: Vec<u8> = Vec::new();
        push_test_wasm_leb_u32(&mut type_sec, 6);
        push_test_wasm_func_type(&mut type_sec, &[], &[0x7f]);
        push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
        push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
        push_test_wasm_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
        push_test_wasm_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
        push_test_wasm_func_type(&mut type_sec, &[], &[]);
        push_test_wasm_section(&mut call_ind_mod, 1, &type_sec);
        let mut imp_sec: Vec<u8> = Vec::new();
        push_test_wasm_leb_u32(&mut imp_sec, 1);
        push_test_wasm_import_func(
            &mut imp_sec,
            "__wbindgen_externref_xform__",
            "__wbindgen_externref_statics_end",
            0,
        );
        push_test_wasm_section(&mut call_ind_mod, 2, &imp_sec);
        let func_types: [u8; 11] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5, 0];
        let mut func_sec: Vec<u8> = Vec::new();
        push_test_wasm_leb_u32(&mut func_sec, func_types.len() as u32);
        func_sec.extend_from_slice(&func_types);
        push_test_wasm_section(&mut call_ind_mod, 3, &func_sec);
        push_test_wasm_section(&mut call_ind_mod, 4, &[0x01, 0x70, 0x00, 0x02]);
        push_test_wasm_section(&mut call_ind_mod, 5, &[0x01, 0x00, 0x01]);
        let mut exp_sec: Vec<u8> = Vec::new();
        push_test_wasm_leb_u32(&mut exp_sec, 12);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_MEMORY, 0x02, 0);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ABI_VERSION, 0x00, 1);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ALLOC, 0x00, 2);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_DEALLOC, 0x00, 3);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_INIT, 0x00, 4);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_HANDLE_EVENT, 0x00, 5);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_TICK, 0x00, 6);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RENDER, 0x00, 7);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 8);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RESTORE_STATE, 0x00, 9);
        push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SHUTDOWN, 0x00, 10);
        push_test_wasm_export(&mut exp_sec, "__externref_table_dealloc", 0x00, 11);
        push_test_wasm_section(&mut call_ind_mod, 7, &exp_sec);
        push_test_wasm_section(
            &mut call_ind_mod,
            9,
            &[0x01, 0x00, 0x41, 0x00, 0x0b, 0x01, 11],
        );
        let skip_dl_bytes: Vec<u8> = encode_minimal_test_guest_display_list(true);
        let skip_render_body: Vec<u8> = build_test_guest_render_body(4_096, skip_dl_bytes.len());
        let mut code_sec: Vec<u8> = Vec::new();
        push_test_wasm_leb_u32(&mut code_sec, 11);
        push_test_wasm_body(&mut code_sec, &[0x41, GUEST_APP_ABI_VERSION as u8]);
        push_test_wasm_body(
            &mut code_sec,
            &[
                0x20, 0x00, 0x45, 0x04, 0x40, 0x41, 0x00, 0x11, 0x00, 0x00, 0x1a, 0x0b, 0x41, 0xc0,
                0x00,
            ],
        );
        push_test_wasm_body(&mut code_sec, &[]);
        push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
        push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
        push_test_wasm_body(&mut code_sec, &[0x42, 0x00]);
        push_test_wasm_body(&mut code_sec, &skip_render_body);
        push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
        push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
        push_test_wasm_body(&mut code_sec, &[]);
        push_test_wasm_body(&mut code_sec, &[0x10, 0x00]);
        push_test_wasm_section(&mut call_ind_mod, 10, &code_sec);
        push_test_wasm_data_section(&mut call_ind_mod, 4_096, &skip_dl_bytes);

        fs::write(&polluted_skip, &call_ind_mod).unwrap();
        let mut skip_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
        let _: &mut GuestWasmBuildConfig = skip_cfg
            .set_manifest_dir(temp_dir.clone())
            .set_input_wasm(Some(polluted_skip.clone()))
            .set_out_path(Some(out_skip.clone()))
            .set_version("0.74.1".to_string())
            .set_skip_wasm_opt(true);
        let skip_rep: GuestWasmBuildReport =
            build_guest_wasm_app(&skip_cfg).expect("skip-opt DCE + pass 2 stubbing must succeed");
        assert_eq!(skip_rep.get_abi_version(), GUEST_APP_ABI_VERSION);
        assert!(!skip_rep.get_wasm_opt_applied());

        let out_opt2: PathBuf = temp_dir.join("clean-opt2.wasm");
        let mut opt2_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
        let _: &mut GuestWasmBuildConfig = opt2_cfg
            .set_manifest_dir(temp_dir.clone())
            .set_input_wasm(Some(polluted_skip))
            .set_out_path(Some(out_opt2))
            .set_version("0.74.1".to_string())
            .set_skip_wasm_opt(false);
        let opt2_rep: GuestWasmBuildReport =
            build_guest_wasm_app(&opt2_cfg).expect("pass 2 stubbing with -Oz must succeed");
        assert!(opt2_rep.get_wasm_opt_applied());

        let broken_wasm: PathBuf = temp_dir.join("broken.wasm");
        fs::write(&broken_wasm, b"not-wasm").unwrap();
        let mut broken_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
        let _: &mut GuestWasmBuildConfig = broken_cfg
            .set_manifest_dir(temp_dir.clone())
            .set_input_wasm(Some(broken_wasm))
            .set_out_path(Some(temp_dir.join("broken-out.wasm")))
            .set_version("0.74.1".to_string())
            .set_skip_wasm_opt(false);
        assert!(build_guest_wasm_app(&broken_cfg).is_err());
        let _: io::Result<()> = fs::remove_dir_all(&temp_dir);
    }
}

fn build_dry_run_case_guest_wasm(
    trap_on_init: bool,
    trap_on_render: bool,
    unchanged_render: bool,
    empty_display_list: bool,
) -> Vec<u8> {
    let dl_bytes: Vec<u8> = encode_minimal_test_guest_display_list(!empty_display_list);
    let render_body: Vec<u8> = if trap_on_render {
        vec![0x00]
    } else if unchanged_render {
        vec![0x41, 0x01]
    } else {
        build_test_guest_render_body(4_096, dl_bytes.len())
    };
    let init_body: Vec<u8> = if trap_on_init {
        vec![0x00]
    } else {
        vec![0x41, 0x00]
    };
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut type_sec, 6);
    push_test_wasm_func_type(&mut type_sec, &[], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    push_test_wasm_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    push_test_wasm_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    push_test_wasm_func_type(&mut type_sec, &[], &[]);
    push_test_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u8; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut func_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut func_sec, func_types.len() as u32);
    func_sec.extend_from_slice(&func_types);
    push_test_wasm_section(&mut module, 3, &func_sec);
    let mem_sec: [u8; 3] = [0x01, 0x00, 0x01];
    push_test_wasm_section(&mut module, 5, &mem_sec);
    let mut exp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut exp_sec, 11);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_MEMORY, 0x02, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ABI_VERSION, 0x00, 0);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_ALLOC, 0x00, 1);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_DEALLOC, 0x00, 2);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_INIT, 0x00, 3);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_HANDLE_EVENT, 0x00, 4);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_TICK, 0x00, 5);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RENDER, 0x00, 6);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_RESTORE_STATE, 0x00, 8);
    push_test_wasm_export(&mut exp_sec, GUEST_EXPORT_SHUTDOWN, 0x00, 9);
    push_test_wasm_section(&mut module, 7, &exp_sec);
    let mut code_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut code_sec, 10);
    push_test_wasm_body(&mut code_sec, &[0x41, GUEST_APP_ABI_VERSION as u8]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0xc0, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_body(&mut code_sec, &init_body);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x42, 0x00]);
    push_test_wasm_body(&mut code_sec, &render_body);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[0x41, 0x00]);
    push_test_wasm_body(&mut code_sec, &[]);
    push_test_wasm_section(&mut module, 10, &code_sec);
    push_test_wasm_data_section(&mut module, 4_096, &dl_bytes);
    module
}

#[test]
fn validate_guest_wasm_bytes_rejects_init_trap_render_trap_and_empty_render() {
    let ok_wasm: Vec<u8> = build_dry_run_case_guest_wasm(false, false, false, false);
    let (abi_ver, sha, exports): (u32, String, Vec<String>) =
        validate_guest_wasm_bytes(&ok_wasm, "0.75.1").unwrap();
    assert_eq!(abi_ver, GUEST_APP_ABI_VERSION);
    assert!(!sha.is_empty());
    assert_eq!(exports.len(), 11);

    let init_trap_wasm: Vec<u8> = build_dry_run_case_guest_wasm(true, false, false, false);
    let init_err: io::Error = validate_guest_wasm_bytes(&init_trap_wasm, "0.75.1").unwrap_err();
    assert_eq!(init_err.kind(), ErrorKind::InvalidData);

    let render_trap_wasm: Vec<u8> = build_dry_run_case_guest_wasm(false, true, false, false);
    let render_err: io::Error = validate_guest_wasm_bytes(&render_trap_wasm, "0.75.1").unwrap_err();
    assert_eq!(render_err.kind(), ErrorKind::InvalidData);

    let unchanged_wasm: Vec<u8> = build_dry_run_case_guest_wasm(false, false, true, false);
    let unchanged_err: io::Error =
        validate_guest_wasm_bytes(&unchanged_wasm, "0.75.1").unwrap_err();
    assert_eq!(unchanged_err.kind(), ErrorKind::InvalidData);

    let empty_dl_wasm: Vec<u8> = build_dry_run_case_guest_wasm(false, false, false, true);
    let empty_err: io::Error = validate_guest_wasm_bytes(&empty_dl_wasm, "0.75.1").unwrap_err();
    assert_eq!(empty_err.kind(), ErrorKind::InvalidData);
}

#[test]
fn guest_wasm_internalizes_dead_bindgen_imports_pure_rust_without_wasm_opt() {
    let push_test_wasm_str: fn(&mut Vec<u8>, &str) = |out: &mut Vec<u8>, s: &str| {
        push_test_wasm_leb_u32(out, s.len() as u32);
        out.extend_from_slice(s.as_bytes());
    };
    let polluted: Vec<u8> = build_polluted_bindgen_guest_wasm();
    let (stripped, changed_exp): (Vec<u8>, bool) = strip_non_abi_guest_wasm_exports(&polluted);
    assert!(changed_exp);
    let (stubbed, changed_stub): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&stripped);
    assert!(changed_stub);
    let (internalized, changed_imp): (Vec<u8>, bool) =
        internalize_dead_wasm_bindgen_imports(&stubbed);
    assert!(changed_imp);
    let (again, changed_again): (Vec<u8>, bool) =
        internalize_dead_wasm_bindgen_imports(&internalized);
    assert!(!changed_again && again == internalized);
    let (abi_ver, sha, exports): (u32, String, Vec<String>) =
        validate_guest_wasm_bytes(&internalized, "0.78.6")
            .expect("pure-Rust internalized guest wasm must pass ABI v2 without wasm-opt");
    assert_eq!(abi_ver, GUEST_APP_ABI_VERSION);
    assert!(!sha.is_empty());
    assert_eq!(exports.len(), 11);

    let temp_dir: PathBuf = make_temp_test_dir("guest-pure-rust-no-wasm-opt");
    let polluted_path: PathBuf = temp_dir.join("polluted.wasm");
    let out_path: PathBuf = temp_dir.join("clean-no-opt.wasm");
    fs::write(&polluted_path, &polluted).unwrap();
    let mut cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
    let _: &mut GuestWasmBuildConfig = cfg
        .set_manifest_dir(temp_dir.clone())
        .set_input_wasm(Some(polluted_path))
        .set_out_path(Some(out_path.clone()))
        .set_version("0.78.6".to_string())
        .set_skip_wasm_opt(true);
    let report: GuestWasmBuildReport = build_guest_wasm_app(&cfg)
        .expect("build-guest with --skip-wasm-opt must succeed via pure-Rust import pruning");
    assert_eq!(report.get_abi_version(), GUEST_APP_ABI_VERSION);
    assert!(!report.get_wasm_opt_applied());
    let _: io::Result<()> = fs::remove_dir_all(&temp_dir);

    let mut rich: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let type_sec: [u8; 5] = [0x01, 0x60, 0x00, 0x00, 0x00];
    push_test_wasm_section(&mut rich, 1, &type_sec[..4]);
    let mut imp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut imp_sec, 5);
    push_test_wasm_str(&mut imp_sec, "euv_host");
    push_test_wasm_str(&mut imp_sec, "log");
    imp_sec.extend_from_slice(&[0x00, 0x00]);
    push_test_wasm_str(&mut imp_sec, "__wbindgen_externref_xform__");
    push_test_wasm_str(&mut imp_sec, "__wbindgen_externref_statics_end");
    imp_sec.extend_from_slice(&[0x00, 0x00]);
    push_test_wasm_str(&mut imp_sec, "env");
    push_test_wasm_str(&mut imp_sec, "tbl");
    imp_sec.extend_from_slice(&[0x01, 0x70, 0x01, 0x01, 0x04]);
    push_test_wasm_str(&mut imp_sec, "env");
    push_test_wasm_str(&mut imp_sec, "mem");
    imp_sec.extend_from_slice(&[0x02, 0x01, 0x01, 0x02]);
    push_test_wasm_str(&mut imp_sec, "env");
    push_test_wasm_str(&mut imp_sec, "glob");
    imp_sec.extend_from_slice(&[0x03, 0x7f, 0x00]);
    push_test_wasm_section(&mut rich, 2, &imp_sec);
    push_test_wasm_section(&mut rich, 3, &[0x01, 0x00]);
    let glob_sec: [u8; 6] = [0x01, 0x70, 0x00, 0xd2, 0x02, 0x0b];
    push_test_wasm_section(&mut rich, 6, &glob_sec);
    let mut exp_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut exp_sec, 2);
    push_test_wasm_export(&mut exp_sec, "euv_app_init", 0x00, 2);
    push_test_wasm_export(&mut exp_sec, "memory", 0x02, 0);
    push_test_wasm_section(&mut rich, 7, &exp_sec);
    push_test_wasm_section(&mut rich, 8, &[0x02]);
    let elem_sec: Vec<u8> = vec![
        0x08, 0x00, 0x41, 0x00, 0x0b, 0x01, 0x02, 0x01, 0x00, 0x01, 0x02, 0x02, 0x00, 0x41, 0x00,
        0x0b, 0x00, 0x01, 0x02, 0x03, 0x00, 0x01, 0x02, 0x04, 0x41, 0x00, 0x0b, 0x01, 0xd2, 0x02,
        0x0b, 0x05, 0x70, 0x01, 0xd2, 0x02, 0x0b, 0x06, 0x00, 0x41, 0x00, 0x0b, 0x70, 0x01, 0xd2,
        0x02, 0x0b, 0x07, 0x70, 0x01, 0xd2, 0x02, 0x0b,
    ];
    push_test_wasm_section(&mut rich, 9, &elem_sec);
    let mut code_sec: Vec<u8> = Vec::new();
    push_test_wasm_leb_u32(&mut code_sec, 1);
    let rich_body: Vec<u8> = vec![
        0x01, 0x01, 0x7f, 0x02, 0x40, 0x03, 0x00, 0x0c, 0x00, 0x0b, 0x0b, 0x0e, 0x01, 0x00, 0x00,
        0x10, 0x00, 0x10, 0x02, 0x11, 0x00, 0x00, 0x1c, 0x01, 0x7f, 0x20, 0x00, 0x28, 0x02, 0x00,
        0x3f, 0x00, 0x41, 0x80, 0x01, 0x42, 0x00, 0x43, 0x00, 0x00, 0x00, 0x00, 0x44, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xd0, 0x70, 0xd2, 0x02, 0xfc, 0x08, 0x00, 0x00, 0xfc,
        0x09, 0x00, 0xfc, 0x00, 0xfd, 0x00, 0x02, 0x00, 0xfd, 0x54, 0x02, 0x00, 0x00, 0xfd, 0x5c,
        0x02, 0x00, 0xfd, 0x0c, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xfd, 0x15, 0x00, 0xfd, 0x0f, 0xfe, 0x03, 0x00, 0xfe, 0x10,
        0x02, 0x00, 0x0b,
    ];
    push_test_wasm_leb_u32(&mut code_sec, rich_body.len() as u32);
    code_sec.extend_from_slice(&rich_body);
    push_test_wasm_section(&mut rich, 10, &code_sec);
    let mut name_custom: Vec<u8> = Vec::new();
    push_test_wasm_str(&mut name_custom, "name");
    name_custom.extend_from_slice(&[0x01, 0x00]);
    push_test_wasm_section(&mut rich, 0, &name_custom);
    let mut bindgen_custom: Vec<u8> = Vec::new();
    push_test_wasm_str(&mut bindgen_custom, "__wasm_bindgen_unstable");
    bindgen_custom.push(0x00);
    push_test_wasm_section(&mut rich, 0, &bindgen_custom);
    let mut prod_custom: Vec<u8> = Vec::new();
    push_test_wasm_str(&mut prod_custom, "producers");
    prod_custom.push(0x00);
    push_test_wasm_section(&mut rich, 0, &prod_custom);

    let (rich_out, rich_changed): (Vec<u8>, bool) = internalize_dead_wasm_bindgen_imports(&rich);
    assert!(rich_changed);
    assert!(rich_out.windows(9).any(|w: &[u8]| w == b"producers"));
    assert!(
        !rich_out
            .windows(23)
            .any(|w: &[u8]| w == b"__wasm_bindgen_unstable")
    );
    let (_, bad_hdr): (Vec<u8>, bool) = internalize_dead_wasm_bindgen_imports(&[0x00, 0x01]);
    assert!(!bad_hdr);
}
