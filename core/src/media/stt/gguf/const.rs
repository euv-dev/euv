/// Four-byte GGUF binary magic header (`"GGUF"`).
pub(crate) const GGUF_MAGIC: &[u8; 4] = b"GGUF";

/// Minimum supported GGUF format version.
pub(crate) const GGUF_MIN_VERSION: u32 = 2;

/// Maximum supported GGUF format version.
pub(crate) const GGUF_MAX_VERSION: u32 = 3;

/// Default byte alignment of the GGUF tensor data section.
pub(crate) const GGUF_DEFAULT_ALIGNMENT: u64 = 32;

/// Maximum sane metadata KV count accepted from an untrusted GGUF header.
pub(crate) const GGUF_MAX_KV_COUNT: u64 = 65_536;

/// Maximum sane tensor count accepted from an untrusted GGUF header.
pub(crate) const GGUF_MAX_TENSOR_COUNT: u64 = 65_536;

/// Maximum sane tensor rank supported by GGUF headers.
pub(crate) const GGUF_MAX_TENSOR_DIMS: u32 = 4;

/// Maximum sane string length accepted while reading a single GGUF metadata string.
pub(crate) const GGUF_MAX_STRING_BYTES: u64 = 4 * 1024 * 1024;

/// GGUF metadata type discriminant for `u8`.
pub(crate) const GGUF_VAL_UINT8: u32 = 0;

/// GGUF metadata type discriminant for `i8`.
pub(crate) const GGUF_VAL_INT8: u32 = 1;

/// GGUF metadata type discriminant for `u16`.
pub(crate) const GGUF_VAL_UINT16: u32 = 2;

/// GGUF metadata type discriminant for `i16`.
pub(crate) const GGUF_VAL_INT16: u32 = 3;

/// GGUF metadata type discriminant for `u32`.
pub(crate) const GGUF_VAL_UINT32: u32 = 4;

/// GGUF metadata type discriminant for `i32`.
pub(crate) const GGUF_VAL_INT32: u32 = 5;

/// GGUF metadata type discriminant for `f32`.
pub(crate) const GGUF_VAL_FLOAT32: u32 = 6;

/// GGUF metadata type discriminant for `bool`.
pub(crate) const GGUF_VAL_BOOL: u32 = 7;

/// GGUF metadata type discriminant for length-prefixed UTF-8 string.
pub(crate) const GGUF_VAL_STRING: u32 = 8;

/// GGUF metadata type discriminant for homogeneous typed array.
pub(crate) const GGUF_VAL_ARRAY: u32 = 9;

/// GGUF metadata type discriminant for `u64`.
pub(crate) const GGUF_VAL_UINT64: u32 = 10;

/// GGUF metadata type discriminant for `i64`.
pub(crate) const GGUF_VAL_INT64: u32 = 11;

/// GGUF metadata type discriminant for `f64`.
pub(crate) const GGUF_VAL_FLOAT64: u32 = 12;

/// GGML quantization type code for IEEE-754 `f32`.
pub(crate) const GGML_TYPE_F32: u32 = 0;

/// GGML quantization type code for IEEE-754 `f16`.
pub(crate) const GGML_TYPE_F16: u32 = 1;

/// GGML quantization type code for 4-bit symmetric block quantization (`Q4_0`).
pub(crate) const GGML_TYPE_Q4_0: u32 = 2;

/// GGML quantization type code for 8-bit symmetric block quantization (`Q8_0`).
pub(crate) const GGML_TYPE_Q8_0: u32 = 8;

/// GGML quantization type code for 2-bit K-quant (`Q2_K`).
pub(crate) const GGML_TYPE_Q2_K: u32 = 10;

/// GGML quantization type code for 3-bit K-quant (`Q3_K`).
pub(crate) const GGML_TYPE_Q3_K: u32 = 11;

/// GGML quantization type code for 4-bit K-quant (`Q4_K`).
pub(crate) const GGML_TYPE_Q4_K: u32 = 12;

/// GGML quantization type code for 5-bit K-quant (`Q5_K`).
pub(crate) const GGML_TYPE_Q5_K: u32 = 13;

/// GGML quantization type code for 6-bit K-quant (`Q6_K`).
pub(crate) const GGML_TYPE_Q6_K: u32 = 14;

/// GGML quantization type code for `bf16`.
pub(crate) const GGML_TYPE_BF16: u32 = 30;

/// Elements per block in `Q4_0` and `Q8_0`.
pub(crate) const GGML_QK32: usize = 32;

/// Elements per super-block in `Q2_K`, `Q3_K`, `Q4_K`, `Q5_K`, and `Q6_K`.
pub(crate) const GGML_QK_K: usize = 256;

/// Byte length of one `block_q4_0` (`f16` scale + 16 packed nibble bytes).
pub(crate) const GGML_BYTES_Q4_0: usize = 18;

/// Byte length of one `block_q8_0` (`f16` scale + 32 signed bytes).
pub(crate) const GGML_BYTES_Q8_0: usize = 34;

/// Byte length of one `block_q2_K` (`16` scales + `64` quants + `4` f16 `d`/`dmin`).
pub(crate) const GGML_BYTES_Q2_K: usize = 84;

/// Byte length of one `block_q3_K` (`32` hmask + `64` qs + `12` scales + `2` f16 `d`).
pub(crate) const GGML_BYTES_Q3_K: usize = 110;

/// Byte length of one `block_q4_K` (`4` f16 `d`/`dmin` + `12` scales + `128` qs).
pub(crate) const GGML_BYTES_Q4_K: usize = 144;

/// Byte length of one `block_q5_K` (`4` f16 `d`/`dmin` + `12` scales + `32` qh + `128` qs).
pub(crate) const GGML_BYTES_Q5_K: usize = 176;

/// Byte length of one `block_q6_K` (`128` ql + `64` qh + `16` scales + `2` f16 `d`).
pub(crate) const GGML_BYTES_Q6_K: usize = 210;

/// GGUF metadata key controlling tensor section byte alignment.
pub(crate) const GGUF_KEY_GENERAL_ALIGNMENT: &str = "general.alignment";

/// Metadata prefix retained for Cohere Transcribe 2.0 hyperparameters and prompts.
pub(crate) const GGUF_PREFIX_COHERE_V2: &str = "stt.cohere_v2.";

/// Metadata key storing the BPE vocabulary strings.
pub(crate) const GGUF_KEY_TOKENIZER_TOKENS: &str = "tokenizer.ggml.tokens";

/// Metadata key storing per-token type tags (`2` unknown, `3` control/special).
pub(crate) const GGUF_KEY_TOKENIZER_TOKEN_TYPE: &str = "tokenizer.ggml.token_type";

/// Metadata key storing supported language codes.
pub(crate) const GGUF_KEY_GENERAL_LANGUAGES: &str = "general.languages";

/// Minimum output row count before spawning multi-threaded matmul workers on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GGUF_MATMUL_PARALLEL_MIN_ROWS: usize = 128;

/// Error returned when a file or buffer does not start with `"GGUF"`.
pub(crate) const ERR_GGUF_INVALID_MAGIC: &str = "invalid GGUF file magic header";

/// Error returned when a GGUF stream ends before required bytes are read.
pub(crate) const ERR_GGUF_TRUNCATED: &str = "unexpected EOF while reading GGUF binary";

/// Error returned when a GGUF header specifies an unsupported version.
pub(crate) const ERR_GGUF_UNSUPPORTED_VERSION: &str = "unsupported GGUF format version";

/// Error returned when header metadata exceeds safety bounds.
pub(crate) const ERR_GGUF_HEADER_LIMIT: &str = "GGUF header exceeds safety limits";

/// Error returned when a tensor row size is misaligned with its quantization block.
pub(crate) const ERR_GGUF_ROW_ALIGNMENT: &str =
    "tensor row length is incompatible with GGML quant block";
