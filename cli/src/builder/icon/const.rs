/// Environment variable specifying an optional custom PNG app icon path.
pub const ENV_APP_ICON: &str = "EUV_APP_ICON";

/// Data-URI prefix prepended to Base64-encoded PNG brand icons.
pub const PNG_DATA_URI_PREFIX: &str = "data:image/png;base64,";

/// Self-contained lossless 96x96 PNG `data:image/png;base64,...` URI for the canonical Euv brand logo.
pub const DEFAULT_BRAND_LOGO_DATA_URI: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAGAAAABgCAMAAADVRocKAAADAFBMVEUAAAADAgINAwEMCgsXBwMXDwsSERQjDQMeFhIaGR0rFws8EwMmHRlrAgslIyY1IRMwJiJFJQqPAhMwLTA+Kx6DDCJbJwlLLhY+My5xHRw4NzxNNiRVNhCqBylDPT1NPDBcPBdoOhGHJDJdPylHREl6MiR1MDxVRDhkQxt9OQ2fIzhYSkFjSTVpSSZvSRtQTlR3RSiSM0iMPDBeUUxnUT+QRg5vUDK6J0OBTRl3UiNaV11qWEqORVKoOVOHUTB7WC12WT+FWyOVVB9mYGGcS0GBXTLMLmV0YU+7P1qDYzxpaG+NZC2tWhWAZ06ZXj+bYyZ5amKNaj2rVmKHcFWZbzF3dHi1YzatbSWXckXTUnKSeFqLeW2meTagfE3Adh6FgobBanaegWCsg0O7fEK4gzG0fGCahXfTdzasiFbUgBqVjImki2zMiCe7j0e0kl/ejhnPgYahlpSvlXfOkznVlSXXjk3kji27mWfFnFDknBq5n4DfnS/XnUWto5/Lk6XmiJjUpjTFo23SpFvnqCbno0HYqkvHqoLhrzjCrZTTr2zfr1rhq3XqsEe+tbLRtIfvnqvwty3hu1PguGjbuHrrvULQu53bvIXivHPuvVbqv2jhwH/msr3ewo3nxHTnx4DPxsbvyl73y0jbx6rjyozsyJHxznbn0Zzs0or612D6wtPm07X32YXy2pf7y9vl2c3833Ly3ar545796Iz25bn76qjw59798Lj88Mj/+9X9++8AAAD////7AAAAAPz+/QD2APYA+gAA/Pz+/v4AAAD///64wbzn2uCvlu/3+KN1b2z///uonX9MRjQCAADTvp0yIhTz7MSHfVX//vtbUT+nnIH//vrs4b99dGfKwKT//vctJSXv48T///SZjYhhV1T//vS+rKP//vJ+dHBMREL//e3lz8MhGxz++uOolot4amRJQkH+/OTKuarr28b8+NuejIrez7scFhVANC5UTk5wa27JuKd6N0SZeWTAqIz268H9+uBlSS6BYEixlnPfyI/s3KbzxK/cAAABAHRSTlMA//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////8FBQYHCAkJCQ4UGBkZGhogJCUmKTAyMjU3QElMUVRbYnFyd3x+ipueqauwtMLCytTV1dnZ6ff3+fr6+vr7+/v7+/z8/P39yhI96gAAEGNJREFUeNrtWW9MWumePveyGpgwlFyZyEpH3Is3eKvoTEvIWLaFbss6rNFKdbYslelAacMOynTUXRxhcwuKFEK4FSjIGc5ZVypn74yZOGlyP+zH3UBiMNRGA6QElmBOAwYyd6bd205a6b5Q7Uz9l64z82Uzb0w0As/z/v48z/t7DxD08/p57b/CiVTkpX+EDgi0++dCyY3sy/iZzAEJEvhu2y/kX4Y/OD4E/Sm2I6ZQQb0NPwmHKy9F/w9ZeLG3bSEkE1BC9z380CoExdDKm0LFq+mdAEv5TxP74EdTpZd3UwiFNrLg/1ubTSWg5RJSDjNa/ODteKy4DWAZyp7bhyGUSU2GX6pJDkpdXoXC+CZB4mo4hiJBEEH0DwB/OVDahlDEI9kPPo3uXeOUeiuF4co2FdHH3ZlkYbOoSV8RhxH4dmITv4Rsbwo8kIzkr+7BkIxGNi5vEcQK5TdFtSWdXJp/nutl3DeDelE0WAhH//APAB/zIsntGGgguXhud4bwn6JQRrexGctkpbJRh/FyWWJl1lhpbgbBygzRBMC/Gyt5EXR5ew1QGMRw4neFXXopWgIEC8+TEdI+/50pXU6VK5FLgb1hM3MIgiKlaOLTdwH+La8XKexAKSGuUuzuud/hOxlCukS0NFluw2Uo8VY5xhB+83K2jB+BVpcD2MyMD/HNFROZMn7ylsuL7sgQyBECu0rJu+/+fhfJPtoo6LJ4dLkYg3JnwqEk7rjcXcafjEKrGRydm572zczNoVc/ffevI8kAwPdi4R0gyyhaZoi/+/vUjtdyxklF6nFxYSGZ6e7Gg9ruk93xshRAtnJJDJuROKdnfHjigxN/juCwCwUlxsPbhR8OFb1oADCkTpxb3aHioFauC86j2PzkyW75maMnux+tRhOPcyEo5koiyKjE50NikTzrz6u4y4VhXh+2jG8XWqwYQ7235mEYT3G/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";

/// Windows ICO embedded PNG square sizes matching `scripts/env/generate-icon.py`.
pub const ICO_ICON_SIZES: [u32; 6] = [16, 32, 48, 64, 128, 256];

/// macOS ICNS modern PNG chunk descriptors `(chunk_tag, pixel_size)`.
pub const ICNS_ICON_SPECS: [([u8; 4], u32); 7] = [
    (*b"icp4", 16),
    (*b"icp5", 32),
    (*b"icp6", 64),
    (*b"ic07", 128),
    (*b"ic08", 256),
    (*b"ic09", 512),
    (*b"ic10", 1024),
];

/// Android and Wear OS mipmap launcher icon specifications `(density_dir, pixel_size)`.
pub const ANDROID_MIPMAP_SPECS: [(&str, u32); 5] = [
    ("mipmap-mdpi", 48),
    ("mipmap-hdpi", 72),
    ("mipmap-xhdpi", 96),
    ("mipmap-xxhdpi", 144),
    ("mipmap-xxxhdpi", 192),
];

/// iOS and iPadOS `.app` bundle icon specifications `(filename, pixel_size)`.
pub const IOS_BUNDLE_ICON_SPECS: [(&str, u32); 3] = [
    ("AppIcon60x60@2x.png", 120),
    ("AppIcon60x60@3x.png", 180),
    ("AppIcon.png", 1024),
];

/// Web showcase bundle icon specifications `(filename, pixel_size)`.
pub const WEB_BUNDLE_ICON_SPECS: [(&str, u32); 5] = [
    ("favicon.png", 64),
    ("apple-touch-icon.png", 180),
    ("euv-studio-logo-64.png", 64),
    ("icon-64.png", 64),
    ("icon-180.png", 180),
];

/// Raw Web WASM artifact icon specifications `(filename, pixel_size)`.
pub const WEB_RAW_ICON_SPECS: [(&str, u32); 4] = [
    ("favicon.png", 64),
    ("apple-touch-icon.png", 180),
    ("icon-64.png", 64),
    ("icon-180.png", 180),
];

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

/// Android launcher icon filename inside each mipmap density folder.
pub(crate) const ANDROID_LAUNCHER_ICON_NAME: &str = "ic_launcher.png";

/// Standard RFC 4648 Base64 encoding alphabet.
pub(crate) const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Square pixel dimension used when generating inline PNG data URIs for custom icons.
pub(crate) const ICON_DATA_URI_SIZE: u32 = 96;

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
