/// Error returned when input bytes do not start with the Zstandard frame magic `0x28 0xB5 0x2F 0xFD`.
pub(crate) const ERR_BLEND_ZSTD_BAD_MAGIC: &str = "blend: invalid zstd frame magic signature";

/// Error returned when a valid Zstandard frame is passed before RFC 8878 decoding is populated.
pub(crate) const ERR_BLEND_ZSTD_DECODER_UNAVAILABLE: &str =
    "blend: zstd frame decoding is not yet initialized";
