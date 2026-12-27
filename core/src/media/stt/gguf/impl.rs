use super::*;

/// Inherent implementation of [`GgmlQuantType`].
impl GgmlQuantType {
    /// Decodes a raw GGUF `ggml_type` u32 discriminant into a supported [`GgmlQuantType`].
    ///
    /// # Arguments
    ///
    /// - `u32` - Raw GGML type code from a GGUF tensor descriptor.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Matching quant type or unsupported type diagnostic.
    pub fn from_gguf_code(code: u32) -> Result<Self, String> {
        match code {
            GGML_TYPE_F32 => Ok(Self::F32),
            GGML_TYPE_F16 => Ok(Self::F16),
            GGML_TYPE_BF16 => Ok(Self::Bf16),
            GGML_TYPE_Q4_0 => Ok(Self::Q4_0),
            GGML_TYPE_Q8_0 => Ok(Self::Q8_0),
            GGML_TYPE_Q2_K => Ok(Self::Q2K),
            GGML_TYPE_Q3_K => Ok(Self::Q3K),
            GGML_TYPE_Q4_K => Ok(Self::Q4K),
            GGML_TYPE_Q5_K => Ok(Self::Q5K),
            GGML_TYPE_Q6_K => Ok(Self::Q6K),
            other => Err(format!("unsupported GGML tensor type code {other}")),
        }
    }

    /// Returns the number of scalar elements encoded in one quantization block.
    ///
    /// # Returns
    ///
    /// - `usize` - Elements per block (`1`, `32`, or `256`).
    #[must_use]
    pub fn block_elems(self) -> usize {
        match self {
            Self::F32 | Self::F16 | Self::Bf16 => 1,
            Self::Q4_0 | Self::Q8_0 => GGML_QK32,
            Self::Q2K | Self::Q3K | Self::Q4K | Self::Q5K | Self::Q6K => GGML_QK_K,
        }
    }

    /// Returns the exact byte size of one quantization block.
    ///
    /// # Returns
    ///
    /// - `usize` - Bytes per block.
    #[must_use]
    pub fn block_bytes(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F16 | Self::Bf16 => 2,
            Self::Q4_0 => GGML_BYTES_Q4_0,
            Self::Q8_0 => GGML_BYTES_Q8_0,
            Self::Q2K => GGML_BYTES_Q2_K,
            Self::Q3K => GGML_BYTES_Q3_K,
            Self::Q4K => GGML_BYTES_Q4_K,
            Self::Q5K => GGML_BYTES_Q5_K,
            Self::Q6K => GGML_BYTES_Q6_K,
        }
    }

    /// Computes the exact encoded byte length for a row of `ne0` elements.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of elements in the innermost contiguous dimension (`ne0`).
    ///
    /// # Returns
    ///
    /// - `Result<usize, String>` - Exact row byte length or alignment error.
    pub fn row_bytes(self, ne0: usize) -> Result<usize, String> {
        let be: usize = self.block_elems();
        if !ne0.is_multiple_of(be) {
            return Err(format!(
                "{ERR_GGUF_ROW_ALIGNMENT}: ne0={ne0} not divisible by block={be}"
            ));
        }
        (ne0 / be)
            .checked_mul(self.block_bytes())
            .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())
    }
}

/// Inherent implementation of [`GgufParsedHeader`].
impl GgufParsedHeader {
    /// Looks up a signed integer scalar metadata value (`u32`, `i32`, `u64`, `i64`, `u16`, `u8`) as `i32`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Metadata key name.
    ///
    /// # Returns
    ///
    /// - `Result<i32, String>` - Integer value or missing/type-mismatch error.
    pub(crate) fn req_i32(&self, key: &str) -> Result<i32, String> {
        let Self { kv, .. } = self;
        match kv.get(key) {
            Some(GgufValue::I32(v)) => Ok(*v),
            Some(GgufValue::U32(v)) => i32::try_from(*v).map_err(|_| format!("overflow for {key}")),
            Some(GgufValue::U64(v)) => i32::try_from(*v).map_err(|_| format!("overflow for {key}")),
            Some(GgufValue::I64(v)) => i32::try_from(*v).map_err(|_| format!("overflow for {key}")),
            Some(GgufValue::U16(v)) => Ok(i32::from(*v)),
            Some(GgufValue::U8(v)) => Ok(i32::from(*v)),
            _ => Err(format!("missing or invalid integer GGUF key `{key}`")),
        }
    }

    /// Looks up a floating-point scalar metadata value as `f32`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Metadata key name.
    ///
    /// # Returns
    ///
    /// - `Result<f32, String>` - Floating-point value or missing/type-mismatch error.
    pub(crate) fn req_f32(&self, key: &str) -> Result<f32, String> {
        let Self { kv, .. } = self;
        match kv.get(key) {
            Some(GgufValue::F32(v)) => Ok(*v),
            Some(GgufValue::F64(v)) => Ok(*v as f32),
            _ => Err(format!("missing or invalid float GGUF key `{key}`")),
        }
    }

    /// Looks up a string metadata value.
    ///
    /// # Arguments
    ///
    /// - `&str` - Metadata key name.
    ///
    /// # Returns
    ///
    /// - `Result<&str, String>` - Borrowed string slice or missing/type-mismatch error.
    pub(crate) fn req_str(&self, key: &str) -> Result<&str, String> {
        let Self { kv, .. } = self;
        match kv.get(key) {
            Some(GgufValue::Str(s)) => Ok(s.as_str()),
            _ => Err(format!("missing or invalid string GGUF key `{key}`")),
        }
    }

    /// Looks up a retained string array metadata value.
    ///
    /// # Arguments
    ///
    /// - `&str` - Metadata key name.
    ///
    /// # Returns
    ///
    /// - `Result<&[String], String>` - Borrowed string slice or error.
    pub(crate) fn req_str_array(&self, key: &str) -> Result<&[String], String> {
        let Self { kv, .. } = self;
        match kv.get(key) {
            Some(GgufValue::StrArray(v)) => Ok(v.as_slice()),
            _ => Err(format!("missing or invalid string array GGUF key `{key}`")),
        }
    }

    /// Looks up a retained integer array metadata value normalized into `Vec<i32>`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Metadata key name.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<i32>, String>` - Integer array or error.
    pub(crate) fn req_i32_array(&self, key: &str) -> Result<Vec<i32>, String> {
        let Self { kv, .. } = self;
        match kv.get(key) {
            Some(GgufValue::I32Array(v)) => Ok(v.clone()),
            Some(GgufValue::U32Array(v)) => Ok(v.iter().map(|x: &u32| *x as i32).collect()),
            _ => Err(format!("missing or invalid int array GGUF key `{key}`")),
        }
    }
}

/// Inherent implementation of [`QuantTensor`].
impl QuantTensor {
    /// Returns the innermost contiguous dimension (`ne0`, i.e., `in_dim` for 2D linear weights).
    ///
    /// # Returns
    ///
    /// - `usize` - First dimension extent (`0` if empty).
    #[must_use]
    pub(crate) fn ne0(&self) -> usize {
        let Self { dims, .. } = self;
        dims.first().copied().unwrap_or(0)
    }

    /// Returns the total number of rows (`product(dims[1..])`).
    ///
    /// # Returns
    ///
    /// - `usize` - Total row count.
    #[must_use]
    pub(crate) fn n_rows(&self) -> usize {
        let Self { dims, .. } = self;
        if dims.is_empty() {
            return 0;
        }
        dims[1..].iter().copied().product::<usize>().max(1)
    }

    /// Dequantizes row `row_idx` into `out` (`out.len() == self.ne0()`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based row index (`0..self.n_rows()`).
    /// - `&mut [f32]` - Output buffer receiving `ne0` floating-point elements.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Completion status or bounds/quant error.
    pub(crate) fn dequantize_row_into(
        &self,
        row_idx: usize,
        out: &mut [f32],
    ) -> Result<(), String> {
        let Self { quant, data, .. } = self;
        let ne0: usize = self.ne0();
        let rb: usize = quant.row_bytes(ne0)?;
        let start: usize = row_idx
            .checked_mul(rb)
            .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
        let end: usize = start
            .checked_add(rb)
            .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
        if end > data.len() || out.len() != ne0 {
            return Err(format!(
                "quant tensor row out of bounds: row={row_idx}, ne0={ne0}, out={}",
                out.len()
            ));
        }
        dequantize_row(*quant, &data[start..end], out)
    }

    /// Dequantizes the entire tensor into a contiguous `Vec<f32>` preserving GGML layout.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<f32>, String>` - Full `f32` buffer or decoding error.
    pub(crate) fn to_f32_vec(&self) -> Result<Vec<f32>, String> {
        let ne0: usize = self.ne0();
        let rows: usize = self.n_rows();
        let total: usize = ne0
            .checked_mul(rows)
            .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
        let mut out: Vec<f32> = vec![0.0; total];
        for r in 0..rows {
            let start: usize = r * ne0;
            self.dequantize_row_into(r, &mut out[start..start + ne0])?;
        }
        Ok(out)
    }
}
