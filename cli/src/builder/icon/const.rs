/// Environment variable specifying an optional custom PNG app icon path.
pub const ENV_APP_ICON: &str = "EUV_APP_ICON";

/// Data-URI prefix prepended to Base64-encoded PNG brand icons.
pub const PNG_DATA_URI_PREFIX: &str = "data:image/png;base64,";

/// Canonical offline lossless `1024x1024` Euv brand master PNG embedded directly in the CLI binary.
pub const DEFAULT_BRAND_ICON_1024_PNG: &[u8] = include_bytes!("../../../assets/euv-icon-1024.png");

/// Self-contained crisp `192x192` PNG `data:image/png;base64,...` URI downscaled with Lanczos-3 from the `1024x1024` master.
pub const DEFAULT_BRAND_LOGO_DATA_URI: &str = "data:image/png;base64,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";

/// Windows ICO embedded PNG square sizes covering 100% through 400% HiDPI scaling.
pub const ICO_ICON_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

/// macOS ICNS modern standard and Retina `@2x` PNG chunk descriptors `(chunk_tag, pixel_size)`.
pub const ICNS_ICON_SPECS: [([u8; 4], u32); 11] = [
    (*b"icp4", 16),
    (*b"icp5", 32),
    (*b"ic11", 32),
    (*b"icp6", 64),
    (*b"ic12", 64),
    (*b"ic07", 128),
    (*b"ic13", 256),
    (*b"ic08", 256),
    (*b"ic14", 512),
    (*b"ic09", 512),
    (*b"ic10", 1024),
];

/// Android and Wear OS legacy mipmap launcher icon specifications `(density_dir, pixel_size)`.
pub const ANDROID_MIPMAP_SPECS: [(&str, u32); 5] = [
    ("mipmap-mdpi", 48),
    ("mipmap-hdpi", 72),
    ("mipmap-xhdpi", 96),
    ("mipmap-xxhdpi", 144),
    ("mipmap-xxxhdpi", 192),
];

/// Android API 26+ adaptive icon `108dp` foreground specifications `(density_dir, pixel_size)`.
pub const ANDROID_ADAPTIVE_FOREGROUND_SPECS: [(&str, u32); 5] = [
    ("mipmap-mdpi", 108),
    ("mipmap-hdpi", 162),
    ("mipmap-xhdpi", 216),
    ("mipmap-xxhdpi", 324),
    ("mipmap-xxxhdpi", 432),
];

/// Universal iOS and iPadOS `.app` bundle icon specifications `(filename, pixel_size)`.
pub const IOS_BUNDLE_ICON_SPECS: [(&str, u32); 5] = [
    ("AppIcon60x60@2x.png", 120),
    ("AppIcon60x60@3x.png", 180),
    ("AppIcon76x76@2x.png", 152),
    ("AppIcon83.5x83.5@2x.png", 167),
    ("AppIcon.png", 1024),
];

/// FreeDesktop Linux hicolor icon theme square pixel dimensions.
pub const LINUX_HICOLOR_ICON_SIZES: [u32; 6] = [32, 48, 64, 128, 256, 512];

/// Web showcase and PWA bundle icon specifications `(filename, pixel_size)`.
pub const WEB_BUNDLE_ICON_SPECS: [(&str, u32); 7] = [
    ("favicon.png", 64),
    ("apple-touch-icon.png", 180),
    ("euv-studio-logo-64.png", 64),
    ("icon-64.png", 64),
    ("icon-180.png", 180),
    ("icon-192.png", 192),
    ("icon-512.png", 512),
];

/// Raw Web WASM artifact and PWA icon specifications `(filename, pixel_size)`.
pub const WEB_RAW_ICON_SPECS: [(&str, u32); 6] = [
    ("favicon.png", 64),
    ("apple-touch-icon.png", 180),
    ("icon-64.png", 64),
    ("icon-180.png", 180),
    ("icon-192.png", 192),
    ("icon-512.png", 512),
];

/// Default refined obsidian RGB backdrop (`#09090B`) for opaque Apple and Android round icons.
pub const ICON_OBSIDIAN_BG_RGB: [u8; 3] = [9, 9, 11];

/// Standard 8-byte PNG file signature.
pub(crate) const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// PNG `IHDR` image header chunk tag.
pub(crate) const PNG_CHUNK_IHDR: [u8; 4] = *b"IHDR";

/// PNG `PLTE` indexed palette chunk tag.
pub(crate) const PNG_CHUNK_PLTE: [u8; 4] = *b"PLTE";

/// PNG `tRNS` transparency chunk tag.
pub(crate) const PNG_CHUNK_TRNS: [u8; 4] = *b"tRNS";

/// PNG `IDAT` compressed image data chunk tag.
pub(crate) const PNG_CHUNK_IDAT: [u8; 4] = *b"IDAT";

/// PNG `IEND` image trailer chunk tag.
pub(crate) const PNG_CHUNK_IEND: [u8; 4] = *b"IEND";

/// macOS ICNS container magic tag.
pub(crate) const ICNS_MAGIC: [u8; 4] = *b"icns";

/// Android legacy launcher icon filename inside each mipmap density folder.
pub(crate) const ANDROID_LAUNCHER_ICON_NAME: &str = "ic_launcher.png";

/// Android legacy round launcher icon filename inside each mipmap density folder.
pub(crate) const ANDROID_LAUNCHER_ROUND_ICON_NAME: &str = "ic_launcher_round.png";

/// Android API 26+ adaptive icon foreground layer filename inside each mipmap density folder.
pub(crate) const ANDROID_LAUNCHER_FOREGROUND_ICON_NAME: &str = "ic_launcher_foreground.png";

/// Android API 26+ adaptive icon mipmap resource directory name.
pub(crate) const ANDROID_ANYDPI_V26_DIR: &str = "mipmap-anydpi-v26";

/// Android values resource directory name.
pub(crate) const ANDROID_VALUES_DIR: &str = "values";

/// Android API 26+ adaptive launcher XML resource filename.
pub(crate) const ANDROID_ADAPTIVE_ICON_XML_NAME: &str = "ic_launcher.xml";

/// Android API 26+ adaptive round launcher XML resource filename.
pub(crate) const ANDROID_ADAPTIVE_ROUND_XML_NAME: &str = "ic_launcher_round.xml";

/// Android adaptive icon background color resource XML filename.
pub(crate) const ANDROID_ADAPTIVE_BG_XML_NAME: &str = "ic_launcher_background.xml";

/// Android adaptive icon background color XML resource document (`#09090B`).
pub(crate) const ANDROID_ADAPTIVE_BG_XML_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_ic_launcher_bg">#09090B</color>
</resources>
"#;

/// Android API 26+ `<adaptive-icon>` XML referencing `#09090B` background and crisp foreground mipmap.
pub(crate) const ANDROID_ADAPTIVE_ICON_XML_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/euv_ic_launcher_bg" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
"#;

/// Linux top-level 512px PNG icon filename.
pub(crate) const LINUX_TOP_ICON_512_NAME: &str = "euv.png";

/// Linux top-level 256px PNG icon filename.
pub(crate) const LINUX_TOP_ICON_256_NAME: &str = "euv-256.png";

/// FreeDesktop hicolor theme root relative directory.
pub(crate) const LINUX_HICOLOR_ROOT_REL: &str = "share/icons/hicolor";

/// FreeDesktop hicolor application icon leaf subdirectory.
pub(crate) const LINUX_HICOLOR_APPS_DIR: &str = "apps";

/// Standard RFC 4648 Base64 encoding alphabet.
pub(crate) const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Square pixel dimension of the canonical embedded master PNG.
pub(crate) const DEFAULT_MASTER_ICON_SIZE: u32 = 1024;

/// Square pixel dimension used when generating inline PNG data URIs for custom icons.
pub(crate) const ICON_DATA_URI_SIZE: u32 = 192;

/// Percentage of the `108dp` adaptive canvas occupied by the centered foreground artwork.
pub(crate) const ANDROID_ADAPTIVE_SAFE_ZONE_PCT: u32 = 76;

/// Percentage of the circular round icon diameter occupied by the centered emblem artwork.
pub(crate) const ANDROID_ROUND_INSET_PCT: u32 = 78;

/// Double-precision mathematical constant Pi (`IEEE 754` exact bits) used by the Lanczos-3 kernel.
pub(crate) const LANCZOS_PI: f64 = f64::from_bits(0x4009_21FB_5444_2D18);

/// Lanczos-3 kernel lobe radius (`a = 3`).
pub(crate) const LANCZOS_RADIUS: f64 = 3.0;

/// Zero-distance epsilon avoiding `0/0` division in Lanczos-3 `sinc`.
pub(crate) const LANCZOS_EPSILON: f64 = 1e-9;

/// Minimum normalized output alpha threshold below which pixels snap cleanly to fully transparent.
pub(crate) const LANCZOS_ALPHA_CUTOFF: f64 = 1e-5;

/// Error message when a Base64 string contains invalid padding or characters.
pub(crate) const ERR_BASE64_INVALID: &str = "Invalid Base64 encoded PNG payload";

/// Error message when an input buffer is not a valid PNG file.
pub(crate) const ERR_PNG_INVALID: &str = "Invalid or unsupported PNG image";

/// Error message when a PNG uses an unsupported bit depth, color type, or interlacing mode.
pub(crate) const ERR_PNG_UNSUPPORTED: &str =
    "Unsupported PNG format (expected non-interlaced 1/2/4/8-bit PNG)";

/// Error message when a PNG scanline filter type is unknown.
pub(crate) const ERR_PNG_FILTER: &str = "Unknown PNG scanline filter type";

/// Error message when an explicit custom icon file is missing or invalid.
pub(crate) const ERR_ICON_SOURCE_INVALID: &str =
    "Custom icon path is missing or not a valid PNG file";
