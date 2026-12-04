/// RFC 8878 Zstandard block type tag (`0..=2`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ZstdBlockType {
    /// Raw uncompressed literal bytes.
    Raw,
    /// Single byte repeated `block_size` times.
    Rle,
    /// Compressed block containing literals and FSE sequences.
    Compressed,
}

/// RFC 8878 symbol compression mode for LL/OF/ML FSE tables.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ZstdFseMode {
    /// Use RFC 8878 predefined distribution table.
    Predefined,
    /// Constant single-symbol RLE table.
    Rle,
    /// Custom FSE distribution encoded in the sequence header.
    FseCompressed,
    /// Reuse the table from the previous compressed block in this frame.
    Repeat,
}
