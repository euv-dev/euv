/// Maximum generated mipmap chain depth (`16384 -> 1` requires 15 levels).
pub const TEXTURE_MAX_MIP_LEVELS: usize = 16;

/// Error string when texture dimensions do not match pixel payload length.
pub(crate) const ERR_TEXTURE_SIZE_MISMATCH: &str = "texture dimensions do not match rgba8 length";
