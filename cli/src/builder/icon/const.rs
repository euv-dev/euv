/// Environment variable specifying an optional custom PNG app icon path.
pub const ENV_APP_ICON: &str = "EUV_APP_ICON";

/// Data-URI prefix prepended to Base64-encoded PNG brand icons.
pub const PNG_DATA_URI_PREFIX: &str = "data:image/png;base64,";

/// Canonical offline lossless `1024x1024` Euv brand master PNG embedded directly in the CLI binary.
pub const DEFAULT_BRAND_ICON_1024_PNG: &[u8] = include_bytes!("../../../assets/euv-icon-1024.png");

/// Self-contained crisp `192x192` luminous white studio badge PNG `data:image/png;base64,...` URI from the `1024x1024` master.
pub const DEFAULT_BRAND_LOGO_DATA_URI: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAMAAAADACAMAAABlApw1AAADAFBMVEUAAAD////4+vz6+/35+/37+/vu8PTt8PTs7/T76rHr7vP2+fu9klHv1528dSjhny12V0L7+/Xw8vYAAAL75qR7Z1J1a2br7vPnsDn7/P319vh8X0Lkvm19dnKSgG6Xd03z36fy4rjpx3vvznx+XTdeRjIpIyC9hGXJfYmZf13s7vPu8vVyUS3DNlvCYG/z6czy69yng1itjV3TnEHfoDqqezjk2s5kPxRlQx/djxPTjyxXNxBQNh7Y1tSEa1Hw1Y7v15jLfhy+fTfrzYfpz5Ojim2slG5yTSDn0avat3zXuIfkx4jkypG6k14HBggVCgjcvocHCBQUERPBcR01GxE4KR9lYWOFZ0D6+PETFiwnJCk/ODZNPDGmoJ7OvJ3tvkXswVCQQkaoQ1TArpDNtY7r4Mvk4N3brFPYrmLv2aHs2rDktFDjtl44LSk3MjRoTTBiTj2eHkOcM0eNZTSdajOFYz28jUPNkDvMrXPKr4BaT0lpV0n9223735LevX3kwn3jnA7jnyLprSXprzGvnYOpn5d6BA+EHCefAQuhDStyQiaHPS+8mFvHmlPfrUXos0PQxrrd0Lmtp6W3s7H8xdb85chLRUVNSlI/PEBAQErKq6bGuLBYPCxaQjB4UyyCUS6UbEuba1339Of19PGki3+ploHYs3Dftm5gEA1WLBAnGBAkHBzJx8bXz8fXo07SpFu6oHXEo3MXFxofGxuAWSV+Wy/nvl3vxlvq6ejx7+vnvqnmz6ZzXkhyYVLs7vTr7/PXhgnPhiXqxG7wzGztvsrpz83CvbrOvq25kmTCkISPYiqgaCqUi4SVkJAsKCgqKzO2F0a6WCXVv5TexJB8UByJTximfkqviEmRWxylYhaBfn6MhoX68OT69+ubczeXdEO8on+8pYrs1aHn1rJXU1dlXFfHoFrDoWdEIxBDLRvx9Pjy9fiLakGWbD+8mWW5mnP8/f79/v798sT79NaGc1yPeV64hT3GhTqXUUihU1mUYUenX2PVxarezKh0QxCAQA9IpccTAAABAHRSTlMA//////9SUlD/Yv/////////K/////xH///////////////////////95sP//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////Jjz////////////////////////////////////////////////////////X8///////////////////////////xrZS1gAALxJJREFUeNrtnQtUU1e+/yfEzJQCRVaEkhggD6Cl2glvEIGkJoFCEAIVRECgBcIjPDIiQmBIVLSdtvLuAD6wLSi58hRQIH9h1NCLjvKYSxRaEAUEkS6FEwG1o7T/fQIiaAKJMnct7+peSw0mOXw/+/fYv73POfv84Q+/t9/b7+339nv732n/OH/+rT8pan9UuSk81Fvnz/9jlaW/e/6DDT9jsRpqSrY1Cpqy39fAYn/e8MH5d1dJ/dsbsGqvK/1VMNSwG95+fYa3NmA1NFZPvGoQGhrYDW+9lvy3f9bQUEq/Ap1IWXt1CPi3//z2f1y+fNnymuoMr4Hwjw0ayuhXUrpCDGUINDa8Qlr6AKuMfpXFy4FQhgD7gaqpZ4Nq8pGv0FRD2KBSQjr/sxL6X0v9CwxKEPx8XoXoVcJ9VkG+8ghzbvT2KupfHfVLGVaNYGX9qylfSQQVCFbUv7J8jIL2OghKE5xXUr+K2lekUJJgxUh+d4X8s5x8jNLtlRDmctFK2XSDMvpfT71iBmUINqww/i6rX2H3Y16pqWwEmbhlx+R/YFfWv0rqFTCsTID9x0oOpJp+zGs21QmWcaK3l9H/n5GvMgKsUHEu/VlF/ZhVaioS/LycAVTQv4wiSG5TGmElgrdVNoAK+iEIiYSWaQsf1LE9kiOfQAO7HIFiE7y1vH4l5ENKNvDRgdyhg1Wlco3AriqdN4JCgrcUpSBl9S+jHgOxzVfSD+mQww2d5PuRxtNg7IIbKSKQm4jexb6O/kXq2OdWIvAnWOYDMyDlEKDCeWpINRmBmmIC7LvyQ/hV9b/Qv7mEUmg5d/KPscyBINSSqEbNE9wWms/ph22goYBAfhhvWEa/mtLyZSYgKDSBvwiC1AgTl6B5wqX6URgy5dxcZwEzsEsVepE8H3oXu1z/qynUL8fDRbMRGgr05wKACLchzHMLzfU8pkkW0CU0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";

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

/// Pure luminous white studio backdrop center color (`#FFFFFF`) for crisp light icon canvases.
pub const ICON_STUDIO_LIGHT_BG_RGB: [u8; 3] = [255, 255, 255];

/// Soft studio pearl outer gradient color (`#F3F6FA`) paired with `ICON_STUDIO_LIGHT_BG_RGB`.
pub const ICON_STUDIO_PEARL_EDGE_RGB: [u8; 3] = [243, 246, 250];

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

/// Android adaptive icon background color XML resource document (`#FFFFFF`).
pub(crate) const ANDROID_ADAPTIVE_BG_XML_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_ic_launcher_bg">#FFFFFF</color>
</resources>
"#;

/// Android API 26+ `<adaptive-icon>` XML referencing `#FFFFFF` background and crisp foreground mipmap.
pub(crate) const ANDROID_ADAPTIVE_ICON_XML_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/euv_ic_launcher_bg" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
"#;

/// Web icon filenames emitted as opaque luminous white studio cards (24-bit RGB, zero alpha).
pub(crate) const WEB_OPAQUE_CARD_ICON_NAMES: [&str; 4] = [
    "apple-touch-icon.png",
    "icon-180.png",
    "icon-192.png",
    "icon-512.png",
];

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

/// Minimum alpha byte (`> 8`) considered visible when computing tight optical icon bounds.
pub(crate) const ICON_ALPHA_BBOX_THRESHOLD: u8 = 8;

/// Minimum square dimension at which outer dust rows/columns with fewer than 3 pixels are trimmed.
pub(crate) const ICON_BBOX_DENOISE_MIN_DIM: u32 = 64;

/// Minimum visible pixels per outer row/column required when trimming stray corner dust.
pub(crate) const ICON_BBOX_MIN_EDGE_PIXELS: usize = 3;

/// Percentage of the full square occupied by the centered emblem on iOS/iPadOS and PWA studio cards.
pub(crate) const IOS_ICON_SAFE_ZONE_PCT: u32 = 70;

/// Percentage of the full square occupied by the centered emblem on circular-masked watchOS icons.
pub(crate) const WATCHOS_ICON_SAFE_ZONE_PCT: u32 = 68;

/// Percentage of the full square occupied by the centered emblem on legacy Android `ic_launcher.png`.
pub(crate) const ANDROID_LEGACY_ICON_INSET_PCT: u32 = 68;

/// Upper-bound percentage of the `108dp` Android adaptive canvas occupied by the centered foreground artwork.
pub(crate) const ANDROID_ADAPTIVE_SAFE_ZONE_PCT: u32 = 54;

/// Target circumradius fraction of the `108dp` canvas keeping every foreground pixel strictly inside the `66dp` circle.
pub(crate) const ANDROID_ADAPTIVE_SAFE_RADIUS_RATIO: f64 = 0.285;

/// Official Android adaptive icon `66dp / 108dp` circular safe-zone radius ratio (`33 / 108`).
pub(crate) const ANDROID_ADAPTIVE_CIRCLE_LIMIT_RATIO: f64 = 33.0 / 108.0;

/// Percentage of the circular round icon diameter occupied by the centered emblem artwork.
pub(crate) const ANDROID_ROUND_INSET_PCT: u32 = 62;

/// Maximum circumradius fraction of the circular round icon diameter preserving clean white disc margin.
pub(crate) const ANDROID_ROUND_MAX_RADIUS_RATIO: f64 = 0.44;

/// Apple macOS Big Sur–Sequoia HIG squircle tile width ratio (`824 / 1024`).
pub(crate) const MACOS_ICON_TILE_RATIO: f64 = 824.0 / 1024.0;

/// Apple macOS HIG continuous corner radius ratio relative to tile size (`22.37%`).
pub(crate) const MACOS_ICON_CORNER_RATIO: f64 = 0.2237;

/// Percentage of the full macOS `1024` canvas occupied by the centered emblem inside the white tile.
pub(crate) const MACOS_ICON_EMBLEM_PCT: u32 = 56;

/// Vertical downward offset of the macOS studio tile drop shadow relative to canvas size.
pub(crate) const MACOS_ICON_SHADOW_OFFSET_Y_RATIO: f64 = 0.012;

/// Gaussian blur standard deviation of the macOS studio tile drop shadow relative to canvas size.
pub(crate) const MACOS_ICON_SHADOW_SIGMA_RATIO: f64 = 0.018;

/// Peak opacity of the soft neutral macOS studio tile drop shadow.
pub(crate) const MACOS_ICON_SHADOW_MAX_ALPHA: f64 = 0.16;

/// Minimum macOS icon dimension at which the outer soft drop shadow is drawn.
pub(crate) const MACOS_ICON_SHADOW_MIN_DIM: u32 = 32;

/// Neutral slate RGB color used for the subtle macOS studio tile drop shadow.
pub(crate) const MACOS_ICON_SHADOW_RGB: [u8; 3] = [15, 23, 42];

/// Tile width ratio for crisp rounded-square white studio badges (`.ico`, Linux hicolor, Web favicons).
pub(crate) const STUDIO_BADGE_TILE_RATIO: f64 = 0.92;

/// Corner radius ratio relative to badge size for rounded-square white studio badges.
pub(crate) const STUDIO_BADGE_CORNER_RATIO: f64 = 0.22;

/// Percentage of the full canvas occupied by the centered emblem inside rounded-square studio badges.
pub(crate) const STUDIO_BADGE_EMBLEM_PCT: u32 = 68;

/// Subtle neutral hairline stroke RGB blended along the outer rim of light studio tiles.
pub(crate) const STUDIO_HAIRLINE_RGB: [u8; 3] = [148, 163, 184];

/// Maximum blend opacity of the faint 1px neutral hairline border on light studio tiles.
pub(crate) const STUDIO_HAIRLINE_ALPHA: f64 = 0.14;

/// Maximum normalized distance from canvas center `(0.5, 0.5)` to corner `(0.0, 0.0)` (`sqrt(0.5)` IEEE-754 bits).
pub(crate) const STUDIO_RADIAL_MAX_NORM: f64 = f64::from_bits(0x3FE6_A09E_667F_3BCD);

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
