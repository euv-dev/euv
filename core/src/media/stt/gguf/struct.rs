use super::*;

/// Tensor descriptor parsed from a GGUF tensor directory entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GgufTensorMeta {
    /// Canonical GGUF tensor name.
    pub(crate) name: String,
    /// GGML dimension extents with `dims[0]` as innermost contiguous stride.
    pub(crate) dims: Vec<usize>,
    /// Quantization or floating-point storage format.
    pub(crate) quant: GgmlQuantType,
    /// Byte offset relative to the aligned GGUF tensor data section.
    pub(crate) byte_offset: u64,
    /// Exact byte length of this tensor payload.
    pub(crate) byte_len: usize,
}

/// Parsed GGUF header metadata and tensor table prior to selective tensor loading.
#[derive(Clone, Debug)]
pub(crate) struct GgufParsedHeader {
    /// Absolute byte offset where the tensor payload section begins.
    pub(crate) data_offset: u64,
    /// Retained metadata key-value map.
    pub(crate) kv: HashMap<String, GgufValue>,
    /// Tensor directory indexed by tensor name.
    pub(crate) tensors: HashMap<String, GgufTensorMeta>,
}

/// Owned quantized or floating-point tensor payload stored compactly in RAM.
#[derive(Clone, Debug)]
pub(crate) struct QuantTensor {
    /// GGML dimensions (`dims[0]` is innermost contiguous row length).
    pub(crate) dims: Vec<usize>,
    /// Storage and quantization type.
    pub(crate) quant: GgmlQuantType,
    /// Raw little-endian GGUF tensor bytes.
    pub(crate) data: Vec<u8>,
}
