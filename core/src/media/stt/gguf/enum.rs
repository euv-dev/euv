/// Supported GGML tensor element storage and quantization formats.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GgmlQuantType {
    /// Unquantized 32-bit IEEE-754 floating-point values.
    F32,
    /// Unquantized 16-bit IEEE-754 half-precision floating-point values.
    F16,
    /// Unquantized 16-bit bfloat16 floating-point values.
    Bf16,
    /// 4-bit symmetric quantization in 32-element blocks (`Q4_0`).
    Q4_0,
    /// 8-bit symmetric quantization in 32-element blocks (`Q8_0`).
    Q8_0,
    /// 2-bit K-quantization in 256-element super-blocks (`Q2_K`).
    Q2K,
    /// 3-bit K-quantization in 256-element super-blocks (`Q3_K`).
    Q3K,
    /// 4-bit K-quantization in 256-element super-blocks (`Q4_K`).
    Q4K,
    /// 5-bit K-quantization in 256-element super-blocks (`Q5_K`).
    Q5K,
    /// 6-bit K-quantization in 256-element super-blocks (`Q6_K`).
    Q6K,
}

/// Parsed GGUF metadata value retained for model configuration and vocabulary decoding.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GgufValue {
    /// Unsigned 8-bit integer value.
    U8(u8),
    /// Signed 8-bit integer value.
    I8(i8),
    /// Unsigned 16-bit integer value.
    U16(u16),
    /// Signed 16-bit integer value.
    I16(i16),
    /// Unsigned 32-bit integer value.
    U32(u32),
    /// Signed 32-bit integer value.
    I32(i32),
    /// 32-bit floating-point value.
    F32(f32),
    /// Boolean value.
    Bool(bool),
    /// UTF-8 string value.
    Str(String),
    /// Unsigned 64-bit integer value.
    U64(u64),
    /// Signed 64-bit integer value.
    I64(i64),
    /// 64-bit floating-point value.
    F64(f64),
    /// Retained array of UTF-8 strings.
    StrArray(Vec<String>),
    /// Retained array of signed 32-bit integers.
    I32Array(Vec<i32>),
    /// Retained array of unsigned 32-bit integers.
    U32Array(Vec<u32>),
    /// Large metadata array intentionally skipped during streaming header parse.
    Ignored,
}
