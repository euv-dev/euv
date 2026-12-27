use super::*;

/// Configuration controlling language targeting and transcript formatting for [`LocalSttModel`].
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct LocalSttOptions {
    /// BCP-47 or ISO language hint (`"zh-CN"`, `"en-US"`, `"auto"`, or `""`; defaults to `"auto"`).
    pub(crate) language: String,
    /// Transcript formatting style (`Clean` punctuated or `Verbatim`; defaults to `Clean`).
    #[get(type(copy))]
    pub(crate) style: SttTranscriptStyle,
}

/// Parsed local STT model hyperparameters and prompt vocabulary indices.
#[derive(Clone, Debug)]
pub(crate) struct CohereHParams {
    /// Number of Conformer encoder blocks (`24`).
    pub(crate) enc_n_layers: usize,
    /// Encoder hidden width (`768`).
    pub(crate) enc_d_model: usize,
    /// Encoder self-attention head count (`8`).
    pub(crate) enc_n_heads: usize,
    /// Encoder per-head dimension (`96`).
    pub(crate) enc_head_dim: usize,
    /// Encoder SwiGLU intermediate width (`2304`).
    pub(crate) enc_d_ff: usize,
    /// Macaron FFN residual scale (`0.5`).
    pub(crate) enc_ffn_scale: f32,
    /// Encoder RMSNorm epsilon (`2.44140625e-10`).
    pub(crate) enc_rms_eps: f32,
    /// Encoder RoPE theta (`10000.0`).
    pub(crate) enc_rope_theta: f32,
    /// Encoder depthwise Conv1d kernel width (`9`).
    pub(crate) enc_conv_kernel: usize,
    /// Encoder conv BatchNorm epsilon (`1e-5`).
    pub(crate) enc_bn_eps: f32,
    /// Number of stride-2 subsampling stages (`3` for 8x downsampling).
    pub(crate) sub_n_stages: usize,
    /// Subsampling convolution channel width (`256`).
    pub(crate) sub_channels: usize,
    /// Subsampling 2D kernel size (`3`).
    pub(crate) sub_kernel: usize,
    /// Subsampling 2D stride (`2`).
    pub(crate) sub_stride: usize,
    /// Input mel bin count (`128`).
    pub(crate) n_mels: usize,
    /// Number of GQA decoder layers (`4`).
    pub(crate) dec_n_layers: usize,
    /// Decoder hidden width (`1024`).
    pub(crate) dec_d_model: usize,
    /// Decoder query attention head count (`8`).
    pub(crate) dec_n_heads: usize,
    /// Decoder key/value attention head count (`4`).
    pub(crate) dec_n_kv_heads: usize,
    /// Decoder per-head dimension (`128`).
    pub(crate) dec_head_dim: usize,
    /// Decoder SwiGLU intermediate width (`3072`).
    pub(crate) dec_d_ff: usize,
    /// Decoder RMSNorm epsilon (`2.44140625e-10`).
    pub(crate) dec_rms_eps: f32,
    /// Decoder RoPE theta (`10000.0`).
    pub(crate) dec_rope_theta: f32,
    /// Vocabulary token count (`16384`).
    pub(crate) vocab_size: usize,
    /// Maximum total sequence length including prompt (`512`).
    pub(crate) gen_max_length: usize,
    /// End-of-sequence token ID (`3`).
    pub(crate) eos_id: i32,
    /// Fixed prompt prefix token IDs (`[13764, 7, 4, 5]`).
    pub(crate) prompt_prefix_ids: Vec<i32>,
    /// Supported ISO language codes (`["ar", ..., "zh"]`).
    pub(crate) prompt_languages: Vec<String>,
    /// Token IDs aligned with `prompt_languages`.
    pub(crate) prompt_language_ids: Vec<i32>,
    /// Automatic language detection token ID (`21`).
    pub(crate) prompt_auto_language_id: i32,
    /// Transcript style names (`["verbatim", "clean"]`).
    pub(crate) prompt_styles: Vec<String>,
    /// Token IDs aligned with `prompt_styles`.
    pub(crate) prompt_style_ids: Vec<i32>,
    /// Languages whose chunks are concatenated without ASCII space (`["ja", "zh"]`).
    pub(crate) no_space_languages: Vec<String>,
    /// Maximum single chunk duration in seconds (`35.0`).
    pub(crate) chunk_max_audio_clip_s: f32,
    /// Energy split search tail duration in seconds (`5.0`).
    pub(crate) chunk_overlap_s: f32,
    /// RMS energy window length in samples (`1600`).
    pub(crate) chunk_energy_window: usize,
}

/// Depthwise-separable Conv2D stage (`dw` + `pw`) inside the Conformer subsampler.
#[derive(Clone, Debug)]
pub(crate) struct CohereSubsampleStage {
    /// Depthwise 3x3 convolution kernel `[3, 3, 1, C]` stored as `f32`.
    pub(crate) dw_w: Vec<f32>,
    /// Depthwise bias `[C]`.
    pub(crate) dw_b: Vec<f32>,
    /// Pointwise 1x1 convolution kernel `[C, C]` (`oc * C + ic`) stored as `f32`.
    pub(crate) pw_w: Vec<f32>,
    /// Pointwise bias `[C]`.
    pub(crate) pw_b: Vec<f32>,
}

/// Pre-encoder 8x Conv2D subsampler weights.
#[derive(Clone, Debug)]
pub(crate) struct CoherePreEncodeWeights {
    /// Initial 3x3 stride-2 Conv2D kernel `[3, 3, 1, C]` as `f32`.
    pub(crate) conv0_w: Vec<f32>,
    /// Initial Conv2D bias `[C]`.
    pub(crate) conv0_b: Vec<f32>,
    /// Subsequent depthwise-separable stride-2 stages (`2` stages for 8x).
    pub(crate) stages: Vec<CohereSubsampleStage>,
    /// Flattened feature projection `[C * F', d_model]` (quantized).
    pub(crate) out_w: QuantTensor,
    /// Projection bias `[d_model]`.
    pub(crate) out_b: Vec<f32>,
}

/// One Conformer encoder block (`FFN1 -> MHSA -> Conv -> FFN2`).
#[derive(Clone, Debug)]
pub(crate) struct CohereEncoderBlock {
    /// FFN1 RMSNorm weight `[d_model]`.
    pub(crate) norm_ff1: Vec<f32>,
    /// FFN1 gate projection `[d_model, d_ff]`.
    pub(crate) ff1_gate_w: QuantTensor,
    /// FFN1 gate bias `[d_ff]`.
    pub(crate) ff1_gate_b: Vec<f32>,
    /// FFN1 up projection `[d_model, d_ff]`.
    pub(crate) ff1_up_w: QuantTensor,
    /// FFN1 up bias `[d_ff]`.
    pub(crate) ff1_up_b: Vec<f32>,
    /// FFN1 down projection `[d_ff, d_model]`.
    pub(crate) ff1_down_w: QuantTensor,
    /// FFN1 down bias `[d_model]`.
    pub(crate) ff1_down_b: Vec<f32>,
    /// Self-attention RMSNorm weight `[d_model]`.
    pub(crate) norm_attn: Vec<f32>,
    /// Query projection `[d_model, d_model]`.
    pub(crate) attn_q_w: QuantTensor,
    /// Key projection `[d_model, d_model]`.
    pub(crate) attn_k_w: QuantTensor,
    /// Value projection `[d_model, d_model]`.
    pub(crate) attn_v_w: QuantTensor,
    /// Output projection `[d_model, d_model]`.
    pub(crate) attn_out_w: QuantTensor,
    /// Output projection bias `[d_model]`.
    pub(crate) attn_out_b: Vec<f32>,
    /// Per-head query RMSNorm `[head_dim]`.
    pub(crate) attn_q_norm: Vec<f32>,
    /// Per-head key RMSNorm `[head_dim]`.
    pub(crate) attn_k_norm: Vec<f32>,
    /// Conv module RMSNorm weight `[d_model]`.
    pub(crate) norm_conv: Vec<f32>,
    /// Conv GLU pointwise1 projection `[d_model, 2 * d_model]`.
    pub(crate) conv_pw1_w: QuantTensor,
    /// Conv GLU pointwise1 bias `[2 * d_model]`.
    pub(crate) conv_pw1_b: Vec<f32>,
    /// Depthwise Conv1d weights `[d_model * conv_kernel]` as `f32`.
    pub(crate) conv_dw_w: Vec<f32>,
    /// Depthwise Conv1d bias `[d_model]`.
    pub(crate) conv_dw_b: Vec<f32>,
    /// Pre-folded BatchNorm eval scale `weight / sqrt(var + eps)` `[d_model]`.
    pub(crate) conv_bn_alpha: Vec<f32>,
    /// Pre-folded BatchNorm eval offset `bias - mean * alpha` `[d_model]`.
    pub(crate) conv_bn_beta: Vec<f32>,
    /// Conv pointwise2 projection `[d_model, d_model]`.
    pub(crate) conv_pw2_w: QuantTensor,
    /// Conv pointwise2 bias `[d_model]`.
    pub(crate) conv_pw2_b: Vec<f32>,
    /// FFN2 RMSNorm weight `[d_model]`.
    pub(crate) norm_ff2: Vec<f32>,
    /// FFN2 gate projection `[d_model, d_ff]`.
    pub(crate) ff2_gate_w: QuantTensor,
    /// FFN2 gate bias `[d_ff]`.
    pub(crate) ff2_gate_b: Vec<f32>,
    /// FFN2 up projection `[d_model, d_ff]`.
    pub(crate) ff2_up_w: QuantTensor,
    /// FFN2 up bias `[d_ff]`.
    pub(crate) ff2_up_b: Vec<f32>,
    /// FFN2 down projection `[d_ff, d_model]`.
    pub(crate) ff2_down_w: QuantTensor,
    /// FFN2 down bias `[d_model]`.
    pub(crate) ff2_down_b: Vec<f32>,
}

/// One GQA Transformer decoder block (`Self-Attn -> Cross-Attn -> SwiGLU MLP`).
#[derive(Clone, Debug)]
pub(crate) struct CohereDecoderBlock {
    /// Self-attention RMSNorm weight `[dec_d_model]`.
    pub(crate) norm_self: Vec<f32>,
    /// Self-attention Q projection `[dec_d_model, dec_n_heads * dec_head_dim]`.
    pub(crate) self_q_w: QuantTensor,
    /// Self-attention K projection `[dec_d_model, dec_n_kv_heads * dec_head_dim]`.
    pub(crate) self_k_w: QuantTensor,
    /// Self-attention V projection `[dec_d_model, dec_n_kv_heads * dec_head_dim]`.
    pub(crate) self_v_w: QuantTensor,
    /// Self-attention output projection `[dec_n_heads * dec_head_dim, dec_d_model]`.
    pub(crate) self_o_w: QuantTensor,
    /// Self-attention per-head Q RMSNorm `[dec_head_dim]`.
    pub(crate) self_q_norm: Vec<f32>,
    /// Self-attention per-head K RMSNorm `[dec_head_dim]`.
    pub(crate) self_k_norm: Vec<f32>,
    /// Cross-attention RMSNorm weight `[dec_d_model]`.
    pub(crate) norm_cross: Vec<f32>,
    /// Cross-attention Q projection `[dec_d_model, dec_d_model]`.
    pub(crate) cross_q_w: QuantTensor,
    /// Cross-attention K projection `[dec_d_model, dec_d_model]`.
    pub(crate) cross_k_w: QuantTensor,
    /// Cross-attention V projection `[dec_d_model, dec_d_model]`.
    pub(crate) cross_v_w: QuantTensor,
    /// Cross-attention output projection `[dec_d_model, dec_d_model]`.
    pub(crate) cross_o_w: QuantTensor,
    /// Cross-attention per-head Q RMSNorm `[dec_head_dim]`.
    pub(crate) cross_q_norm: Vec<f32>,
    /// Cross-attention per-head K RMSNorm `[dec_head_dim]`.
    pub(crate) cross_k_norm: Vec<f32>,
    /// MLP RMSNorm weight `[dec_d_model]`.
    pub(crate) norm_ff: Vec<f32>,
    /// MLP gate projection `[dec_d_model, dec_d_ff]`.
    pub(crate) ff_gate_w: QuantTensor,
    /// MLP up projection `[dec_d_model, dec_d_ff]`.
    pub(crate) ff_up_w: QuantTensor,
    /// MLP down projection `[dec_d_ff, dec_d_model]`.
    pub(crate) ff_down_w: QuantTensor,
}

/// Self-contained cross-platform pure-Rust local speech-to-text inference model supporting GGUF v2/v3 checkpoints.
#[derive(Clone, Debug)]
pub struct LocalSttModel {
    /// Parsed model architecture hyperparameters and prompt token table.
    pub(crate) hparams: CohereHParams,
    /// Checkpoint-exact 128-bin log-mel spectrogram frontend.
    pub(crate) mel: CohereMelFrontend,
    /// Pre-encoder Conv2D subsampler weights.
    pub(crate) pre_encode: CoherePreEncodeWeights,
    /// Conformer encoder blocks (`24` layers for Nano).
    pub(crate) enc_blocks: Vec<CohereEncoderBlock>,
    /// Encoder final RMSNorm weight `[enc_d_model]`.
    pub(crate) enc_final_norm: Vec<f32>,
    /// Encoder-to-decoder bridge projection `[enc_d_model, dec_d_model]`.
    pub(crate) enc_dec_proj: QuantTensor,
    /// Tied token embedding and LM output head `[dec_d_model, vocab_size]`.
    pub(crate) dec_embed: QuantTensor,
    /// GQA decoder blocks (`4` layers for Nano).
    pub(crate) dec_blocks: Vec<CohereDecoderBlock>,
    /// Decoder final RMSNorm weight `[dec_d_model]`.
    pub(crate) dec_final_norm: Vec<f32>,
    /// Vocabulary strings indexed by token ID.
    pub(crate) vocab_tokens: Vec<String>,
    /// Token type tags (`2` unknown, `3` control/special) indexed by token ID.
    pub(crate) vocab_types: Vec<i32>,
}

/// Cached process-wide loaded local STT model paired with its filesystem metadata fingerprint.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) struct CachedPathSttEntry {
    /// Canonical model file path on disk.
    pub(crate) path: PathBuf,
    /// File length in bytes at load time.
    pub(crate) file_len: u64,
    /// Last-modified Unix timestamp in nanoseconds at load time.
    pub(crate) mtime_nanos: u128,
    /// Loaded immutable model shared across transcription workers.
    pub(crate) model: Arc<LocalSttModel>,
}

/// Cached process-wide loaded local STT model initialized from in-memory bytes alongside its identifier.
#[derive(Clone, Debug)]
pub(crate) struct CachedBytesSttEntry {
    /// Caller-provided model identifier associated with these weights.
    pub(crate) model_id: String,
    /// Loaded immutable model shared across native and WebAssembly transcription calls.
    pub(crate) model: Arc<LocalSttModel>,
}

/// Per-chunk cached cross-attention K/V projections and growing autoregressive self-attention K/V buffers.
pub(crate) struct CohereDecoderKvCache {
    /// Encoder valid frame count (`T_valid`).
    pub(crate) enc_len: usize,
    /// Cached cross-attention keys per layer `[T_valid, dec_d_model]`.
    pub(crate) cross_k: Vec<Vec<f32>>,
    /// Cached cross-attention values per layer `[T_valid, dec_d_model]`.
    pub(crate) cross_v: Vec<Vec<f32>>,
    /// Cached self-attention keys per layer `[n_past, dec_n_kv_heads * dec_head_dim]`.
    pub(crate) self_k: Vec<Vec<f32>>,
    /// Cached self-attention values per layer `[n_past, dec_n_kv_heads * dec_head_dim]`.
    pub(crate) self_v: Vec<Vec<f32>>,
    /// Number of decoded positions currently stored in `self_k` / `self_v`.
    pub(crate) n_past: usize,
}
