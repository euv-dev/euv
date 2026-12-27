/// Expected GGUF `general.architecture` identifier for Cohere Transcribe 2.0 checkpoints.
pub(crate) const COHERE_GGUF_ARCH: &str = "cohere_v2";

/// GGUF metadata key holding the model architecture string.
pub(crate) const COHERE_KV_ARCH: &str = "general.architecture";

/// GGUF metadata key for encoder layer count (`24`).
pub(crate) const COHERE_KV_ENC_LAYERS: &str = "stt.cohere_v2.encoder.n_layers";

/// GGUF metadata key for encoder hidden width (`768`).
pub(crate) const COHERE_KV_ENC_D_MODEL: &str = "stt.cohere_v2.encoder.d_model";

/// GGUF metadata key for encoder attention head count (`8`).
pub(crate) const COHERE_KV_ENC_HEADS: &str = "stt.cohere_v2.encoder.n_heads";

/// GGUF metadata key for encoder per-head dimension (`96`).
pub(crate) const COHERE_KV_ENC_HEAD_DIM: &str = "stt.cohere_v2.encoder.head_dim";

/// GGUF metadata key for encoder FFN intermediate width (`2304`).
pub(crate) const COHERE_KV_ENC_D_FF: &str = "stt.cohere_v2.encoder.d_ff";

/// GGUF metadata key for encoder FFN residual scale (`0.5`).
pub(crate) const COHERE_KV_ENC_FFN_SCALE: &str = "stt.cohere_v2.encoder.ffn_residual_scale";

/// GGUF metadata key for encoder RMSNorm epsilon.
pub(crate) const COHERE_KV_ENC_RMS_EPS: &str = "stt.cohere_v2.encoder.rms_norm_eps";

/// GGUF metadata key for encoder RoPE base frequency (`10000.0`).
pub(crate) const COHERE_KV_ENC_ROPE_THETA: &str = "stt.cohere_v2.encoder.rope_theta";

/// GGUF metadata key for encoder depthwise convolution kernel width (`9`).
pub(crate) const COHERE_KV_ENC_CONV_KERNEL: &str = "stt.cohere_v2.encoder.conv_kernel";

/// GGUF metadata key for encoder conv BatchNorm epsilon (`1e-5`).
pub(crate) const COHERE_KV_ENC_BN_EPS: &str = "stt.cohere_v2.encoder.conv_bn_eps";

/// GGUF metadata key for subsampling downsampling factor (`8`).
pub(crate) const COHERE_KV_SUB_FACTOR: &str = "stt.cohere_v2.encoder.subsampling_factor";

/// GGUF metadata key for subsampling conv channel count (`256`).
pub(crate) const COHERE_KV_SUB_CHANNELS: &str = "stt.cohere_v2.encoder.subsampling_channels";

/// GGUF metadata key for subsampling conv kernel size (`3`).
pub(crate) const COHERE_KV_SUB_KERNEL: &str = "stt.cohere_v2.encoder.subsampling_kernel";

/// GGUF metadata key for subsampling conv stride (`2`).
pub(crate) const COHERE_KV_SUB_STRIDE: &str = "stt.cohere_v2.encoder.subsampling_stride";

/// GGUF metadata key for encoder input mel bin count (`128`).
pub(crate) const COHERE_KV_NUM_MELS: &str = "stt.cohere_v2.encoder.num_mel_bins";

/// GGUF metadata key for decoder layer count (`4`).
pub(crate) const COHERE_KV_DEC_LAYERS: &str = "stt.cohere_v2.decoder.n_layers";

/// GGUF metadata key for decoder hidden width (`1024`).
pub(crate) const COHERE_KV_DEC_D_MODEL: &str = "stt.cohere_v2.decoder.d_model";

/// GGUF metadata key for decoder query attention head count (`8`).
pub(crate) const COHERE_KV_DEC_HEADS: &str = "stt.cohere_v2.decoder.n_heads";

/// GGUF metadata key for decoder key/value head count (`4`).
pub(crate) const COHERE_KV_DEC_KV_HEADS: &str = "stt.cohere_v2.decoder.n_kv_heads";

/// GGUF metadata key for decoder per-head dimension (`128`).
pub(crate) const COHERE_KV_DEC_HEAD_DIM: &str = "stt.cohere_v2.decoder.head_dim";

/// GGUF metadata key for decoder FFN intermediate width (`3072`).
pub(crate) const COHERE_KV_DEC_D_FF: &str = "stt.cohere_v2.decoder.d_ff";

/// GGUF metadata key for decoder RMSNorm epsilon.
pub(crate) const COHERE_KV_DEC_RMS_EPS: &str = "stt.cohere_v2.decoder.rms_norm_eps";

/// GGUF metadata key for decoder RoPE base frequency (`10000.0`).
pub(crate) const COHERE_KV_DEC_ROPE_THETA: &str = "stt.cohere_v2.decoder.rope_theta";

/// GGUF metadata key for vocabulary size (`16384`).
pub(crate) const COHERE_KV_VOCAB_SIZE: &str = "stt.cohere_v2.decoder.vocab_size";

/// GGUF metadata key for maximum generated sequence length (`512`).
pub(crate) const COHERE_KV_GEN_MAX_LEN: &str = "stt.cohere_v2.generation.max_length";

/// GGUF metadata key for end-of-sequence token ID (`3`).
pub(crate) const COHERE_KV_EOS_ID: &str = "tokenizer.ggml.eos_token_id";

/// GGUF metadata key for fixed decoder prompt prefix token IDs.
pub(crate) const COHERE_KV_PROMPT_PREFIX: &str = "stt.cohere_v2.prompt.prefix_token_ids";

/// GGUF metadata key for supported language codes in prompt order.
pub(crate) const COHERE_KV_PROMPT_LANGS: &str = "stt.cohere_v2.prompt.languages";

/// GGUF metadata key for per-language prompt token IDs.
pub(crate) const COHERE_KV_PROMPT_LANG_IDS: &str = "stt.cohere_v2.prompt.language_token_ids";

/// GGUF metadata key for automatic language detection token ID (`21`).
pub(crate) const COHERE_KV_PROMPT_AUTO_LANG: &str = "stt.cohere_v2.prompt.auto_language_token_id";

/// GGUF metadata key for transcript style names (`["verbatim", "clean"]`).
pub(crate) const COHERE_KV_PROMPT_STYLES: &str = "stt.cohere_v2.prompt.transcript_styles";

/// GGUF metadata key for transcript style token IDs (`[221, 222]`).
pub(crate) const COHERE_KV_PROMPT_STYLE_IDS: &str =
    "stt.cohere_v2.prompt.transcript_style_token_ids";

/// GGUF metadata key for languages joined without spaces between chunks (`["ja", "zh"]`).
pub(crate) const COHERE_KV_NO_SPACE_LANGS: &str = "stt.cohere_v2.no_space_languages";

/// GGUF metadata key for maximum chunk duration in seconds (`35.0`).
pub(crate) const COHERE_KV_CHUNK_MAX_S: &str = "stt.cohere_v2.chunk.max_audio_clip_s";

/// GGUF metadata key for energy split search overlap in seconds (`5.0`).
pub(crate) const COHERE_KV_CHUNK_OVERLAP_S: &str = "stt.cohere_v2.chunk.overlap_s";

/// GGUF metadata key for energy split evaluation window in samples (`1600`).
pub(crate) const COHERE_KV_CHUNK_WINDOW: &str = "stt.cohere_v2.chunk.energy_window_samples";

/// GGUF metadata key for audio sample rate (`16000`).
pub(crate) const COHERE_KV_FE_SAMPLE_RATE: &str = "stt.frontend.sample_rate";

/// GGUF metadata key for STFT FFT size (`512`).
pub(crate) const COHERE_KV_FE_N_FFT: &str = "stt.frontend.n_fft";

/// GGUF metadata key for STFT window length (`400`).
pub(crate) const COHERE_KV_FE_WIN_LEN: &str = "stt.frontend.win_length";

/// GGUF metadata key for STFT hop length (`160`).
pub(crate) const COHERE_KV_FE_HOP_LEN: &str = "stt.frontend.hop_length";

/// GGUF metadata key for audio pre-emphasis coefficient (`0.97`).
pub(crate) const COHERE_KV_FE_PREEMPH: &str = "stt.frontend.pre_emphasis";

/// GGUF tensor name prefix for optional timestamp heads skipped during STT loading.
pub(crate) const COHERE_TENSOR_PREFIX_TS: &str = "ts.";

/// GGUF tensor name for checkpoint Slaney mel filterbank.
pub(crate) const COHERE_TENSOR_MEL_FB: &str = "frontend.mel_filterbank";

/// GGUF tensor name for checkpoint symmetric Hann window.
pub(crate) const COHERE_TENSOR_WINDOW: &str = "frontend.window";

/// GGUF tensor name for stage-0 subsampling convolution weight.
pub(crate) const COHERE_TENSOR_PRE_CONV0_W: &str = "enc.pre_encode.conv.0.weight";

/// GGUF tensor name for stage-0 subsampling convolution bias.
pub(crate) const COHERE_TENSOR_PRE_CONV0_B: &str = "enc.pre_encode.conv.0.bias";

/// GGUF tensor name for subsampling output projection weight.
pub(crate) const COHERE_TENSOR_PRE_OUT_W: &str = "enc.pre_encode.out.weight";

/// GGUF tensor name for subsampling output projection bias.
pub(crate) const COHERE_TENSOR_PRE_OUT_B: &str = "enc.pre_encode.out.bias";

/// GGUF tensor name for encoder final RMSNorm weight.
pub(crate) const COHERE_TENSOR_ENC_FINAL_NORM: &str = "enc.final_norm.weight";

/// GGUF tensor name for encoder-to-decoder projection matrix.
pub(crate) const COHERE_TENSOR_ENC_DEC_PROJ: &str = "enc_dec_proj.weight";

/// GGUF tensor name for tied decoder token embedding / output LM head matrix.
pub(crate) const COHERE_TENSOR_DEC_EMBED: &str = "dec.embed.token.weight";

/// GGUF tensor name for decoder final RMSNorm weight.
pub(crate) const COHERE_TENSOR_DEC_FINAL_NORM: &str = "dec.final_norm.weight";

/// Transcript style label selecting clean punctuated transcription (removing filler disfluencies).
pub(crate) const COHERE_STYLE_CLEAN: &str = "clean";

/// Transcript style label selecting verbatim transcription.
pub(crate) const COHERE_STYLE_VERBATIM: &str = "verbatim";

/// SentencePiece word-boundary marker (`U+2581`) replaced with ASCII space during detokenization.
pub(crate) const COHERE_SPM_SPACE_CHAR: char = '\u{2581}';

/// Prefix identifying SentencePiece hex byte-fallback tokens (`"<0x"`).
pub(crate) const COHERE_BYTE_TOKEN_PREFIX: &str = "<0x";

/// GGUF token type code marking unknown tokens skipped during decoding.
pub(crate) const COHERE_TOKEN_TYPE_UNKNOWN: i32 = 2;

/// GGUF token type code marking control/special tokens skipped during decoding.
pub(crate) const COHERE_TOKEN_TYPE_CONTROL: i32 = 3;

/// Language selector keyword requesting automatic language detection (`<|unklang|>`).
pub(crate) const COHERE_LANG_AUTO: &str = "auto";

/// Diagnostic returned when cached transcription is invoked before any local STT model is loaded.
pub(crate) const ERR_STT_MODEL_UNLOADED: &str =
    "local STT model weights are not loaded in cache yet";

/// Diagnostic returned when encoder or decoder attention head dimensions are inconsistent.
pub(crate) const ERR_STT_INVALID_HEAD_DIMS: &str =
    "invalid local STT encoder/decoder head dimensions";

/// Diagnostic returned when a checkpoint declares no valid prompt style tokens.
pub(crate) const ERR_STT_MISSING_STYLE_TOKEN: &str = "missing local STT prompt style token";
