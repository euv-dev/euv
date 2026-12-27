use super::*;

/// Default automatic language detection and clean transcript formatting for [`LocalSttOptions`].
impl Default for LocalSttOptions {
    /// Creates default local STT options (`language: "auto"`, `style: SttTranscriptStyle::Clean`).
    ///
    /// # Returns
    ///
    /// - `Self` - Default [`LocalSttOptions`] instance.
    fn default() -> Self {
        Self {
            language: COHERE_LANG_AUTO.to_string(),
            style: SttTranscriptStyle::Clean,
        }
    }
}

/// Inherent implementation of [`LocalSttModel`].
impl LocalSttModel {
    /// Loads a local STT model from a local GGUF file path, skipping unused timestamp heads to save RAM.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local filesystem path to a `cohere_v2` GGUF checkpoint.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Loaded pure-Rust inference model or diagnostic error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_gguf_path(path: &Path) -> Result<Self, String> {
        let mut file: File = File::open(path).map_err(|err: io::Error| {
            format!("open local STT GGUF `{}` failed: {err}", path.display())
        })?;
        Self::from_gguf_reader(&mut file)
    }

    /// Loads a local STT model from an in-memory GGUF byte slice (works on all native and WebAssembly targets).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Complete `cohere_v2` GGUF binary payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Loaded pure-Rust inference model or diagnostic error.
    pub fn from_gguf_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut cursor: Cursor<&[u8]> = Cursor::new(bytes);
        Self::from_gguf_reader(&mut cursor)
    }

    /// Loads or reuses a process-wide cached [`LocalSttModel`] from `path` on native targets, invalidating automatically on byte-size or mtime changes.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local filesystem path to a `cohere_v2` GGUF checkpoint.
    ///
    /// # Returns
    ///
    /// - `Result<Arc<Self>, String>` - Shared cached model handle or diagnostic error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_cached_path(path: &Path) -> Result<Arc<Self>, String> {
        load_or_get_cached_path_stt_model(path)
    }

    /// Loads and caches a [`LocalSttModel`] from in-memory GGUF bytes across all native and WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical model identifier associated with `bytes`.
    /// - `&[u8]` - Complete `cohere_v2` GGUF checkpoint bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Arc<Self>, String>` - Shared cached model handle or parse error.
    pub fn load_cached_bytes(model_id: &str, bytes: &[u8]) -> Result<Arc<Self>, String> {
        let model: Arc<Self> = Arc::new(Self::from_gguf_bytes(bytes)?);
        set_cached_bytes_stt_model(model_id.to_string(), Arc::clone(&model));
        Ok(model)
    }

    /// Returns `true` when any process-wide cached [`LocalSttModel`] is loaded and ready for offline inference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when weights are cached in memory.
    #[must_use]
    pub fn is_cached_ready() -> bool {
        get_cached_stt_model().is_some()
    }

    /// Returns the identifier of the currently cached [`LocalSttModel`], if any.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Loaded bytes cache identifier or native cached path string.
    #[must_use]
    pub fn cached_model_id() -> Option<String> {
        get_cached_stt_model_id()
    }

    /// Evicts all process-wide cached [`LocalSttModel`] weights from memory.
    pub fn clear_cache() {
        clear_cached_stt_models();
    }

    /// Returns the list of supported 2-letter ISO language codes declared by this checkpoint.
    ///
    /// # Returns
    ///
    /// - `&[String]` - Supported language codes (`ar`, `de`, `el`, `en`, `es`, `fr`, `it`, `ja`, `ko`, `nl`, `pl`, `pt`, `vi`, `zh`).
    #[must_use]
    pub fn supported_languages(&self) -> &[String] {
        let Self { hparams, .. } = self;
        hparams.prompt_languages.as_slice()
    }

    /// Transcribes mono 16 kHz `f32` PCM samples (`[-1.0, 1.0]`) offline using pure-Rust Conformer + GQA decoding.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Mono 16 kHz PCM samples.
    /// - `&LocalSttOptions` - Language hint and transcript style configuration.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Decoded UTF-8 transcript text or inference error.
    pub fn transcribe_pcm_f32(
        &self,
        pcm: &[f32],
        options: &LocalSttOptions,
    ) -> Result<String, String> {
        let Self {
            hparams,
            vocab_tokens,
            vocab_types,
            ..
        } = self;
        if pcm.is_empty() {
            return Ok(String::new());
        }
        let n_threads: usize = cohere_worker_threads();
        let language_hint: &str = options.get_language().as_str();
        let clean_style: bool = options.get_style() == SttTranscriptStyle::Clean;
        let norm_lang: Option<String> =
            normalize_cohere_language(language_hint, &hparams.prompt_languages);
        let prompt: Vec<i32> = self.build_decoder_prompt(norm_lang.as_deref(), clean_style)?;
        let chunks: Vec<(usize, usize)> = split_audio_chunks_energy(
            pcm,
            COHERE_SAMPLE_RATE,
            hparams.chunk_max_audio_clip_s,
            hparams.chunk_overlap_s,
            hparams.chunk_energy_window,
        );
        let mut piece_texts: Vec<String> = Vec::with_capacity(chunks.len());
        let mut concat_for_script: String = String::new();
        for (chunk_idx, (start, end)) in chunks.iter().enumerate() {
            let slice: &[f32] = &pcm[*start..*end];
            if slice.len() < self.mel_hop_length().saturating_mul(2) {
                if chunk_idx == 0 && chunks.len() == 1 {
                    return Err(ERR_MEL_AUDIO_TOO_SHORT.to_string());
                }
                continue;
            }
            let (enc_dec, t_valid): (Vec<f32>, usize) = self.run_encoder(slice, n_threads)?;
            let generated: Vec<i32> =
                self.run_decoder_greedy(&enc_dec, t_valid, &prompt, n_threads)?;
            let text: String = detokenize_cohere_ids(&generated, vocab_tokens, vocab_types);
            if !text.is_empty() {
                concat_for_script.push_str(&text);
                piece_texts.push(text);
            }
        }
        let no_space: bool = match norm_lang.as_deref() {
            Some(lang) => hparams
                .no_space_languages
                .iter()
                .any(|ns: &String| ns.as_str() == lang),
            None => is_cjk_or_kana_dominant(&concat_for_script),
        };
        let sep: &str = if no_space { "" } else { " " };
        Ok(piece_texts.join(sep))
    }

    /// Converts captured interleaved `i16` [`AudioCaptureFrame`] slices (any channel count or rate) to 16 kHz mono and transcribes them locally.
    ///
    /// # Arguments
    ///
    /// - `&[AudioCaptureFrame]` - Captured PCM frames from `PlatformAudioBridge`.
    /// - `&LocalSttOptions` - Language hint and transcript style configuration.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Decoded UTF-8 transcript text or inference error.
    pub fn transcribe_audio_frames(
        &self,
        frames: &[AudioCaptureFrame],
        options: &LocalSttOptions,
    ) -> Result<String, String> {
        let pcm: Vec<f32> = audio_frames_to_16k_mono_f32(frames);
        self.transcribe_pcm_f32(&pcm, options)
    }

    /// Decodes a WAV audio buffer (any sample rate / channel count) and transcribes it locally.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Complete RIFF/WAVE file bytes.
    /// - `&LocalSttOptions` - Language hint and transcript style configuration.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Transcribed UTF-8 text or decode/inference error.
    pub fn transcribe_wav_bytes(
        &self,
        wav_bytes: &[u8],
        options: &LocalSttOptions,
    ) -> Result<String, String> {
        let pcm: Vec<f32> = decode_wav_to_16k_mono_f32(wav_bytes)?;
        self.transcribe_pcm_f32(&pcm, options)
    }

    /// Reads a local WAV audio file from disk and transcribes it using the cached local STT model at `model_path`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local path to the `cohere_v2` GGUF checkpoint.
    /// - `&Path` - Local path to the source `.wav` audio file.
    /// - `&LocalSttOptions` - Language hint and transcript style configuration.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Transcribed UTF-8 text or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn transcribe_wav_file(
        model_path: &Path,
        wav_path: &Path,
        options: &LocalSttOptions,
    ) -> Result<String, String> {
        let model: Arc<Self> = Self::load_cached_path(model_path)?;
        let wav_bytes: Vec<u8> = fs::read(wav_path)
            .map_err(|err: io::Error| format!("read wav `{}` failed: {err}", wav_path.display()))?;
        model.transcribe_wav_bytes(&wav_bytes, options)
    }

    /// Transcribes mono 16 kHz `f32` PCM samples using the process-wide cached [`LocalSttModel`] across native and WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Mono 16 kHz PCM samples.
    /// - `&LocalSttOptions` - Language hint and transcript style configuration.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Transcribed UTF-8 text or error when no cached model is loaded.
    pub fn transcribe_cached_pcm(pcm: &[f32], options: &LocalSttOptions) -> Result<String, String> {
        let model: Arc<Self> =
            get_cached_stt_model().ok_or_else(|| ERR_STT_MODEL_UNLOADED.to_string())?;
        model.transcribe_pcm_f32(pcm, options)
    }

    /// Resamples mono floating-point audio linearly from `src_rate` Hz to `dst_rate` Hz.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Mono input PCM samples.
    /// - `u32` - Source sample rate in Hz.
    /// - `u32` - Target sample rate in Hz.
    ///
    /// # Returns
    ///
    /// - `Vec<f32>` - Resampled mono PCM samples.
    #[must_use]
    pub fn resample_mono_linear(samples: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
        resample_mono_linear(samples, src_rate as usize, dst_rate as usize)
    }

    /// Converts captured interleaved `i16` [`AudioCaptureFrame`] slices into normalized 16 kHz mono `f32` PCM samples.
    ///
    /// # Arguments
    ///
    /// - `&[AudioCaptureFrame]` - Ordered captured PCM frames.
    ///
    /// # Returns
    ///
    /// - `Vec<f32>` - Normalized 16 kHz mono `f32` PCM samples.
    #[must_use]
    pub fn frames_to_16k_mono_f32(frames: &[AudioCaptureFrame]) -> Vec<f32> {
        audio_frames_to_16k_mono_f32(frames)
    }

    /// Loads a [`LocalSttModel`] from any seekable GGUF stream.
    ///
    /// # Arguments
    ///
    /// - `&mut R` - Seekable stream positioned at byte 0 of a `cohere_v2` GGUF file.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Loaded model or parse/validation error.
    fn from_gguf_reader<R>(reader: &mut R) -> Result<Self, String>
    where
        R: Read + Seek,
    {
        let header: GgufParsedHeader = parse_gguf_header(reader)?;
        let arch: &str = header.req_str(COHERE_KV_ARCH)?;
        if arch != COHERE_GGUF_ARCH {
            return Err(format!(
                "unexpected GGUF architecture `{arch}` (expected `{COHERE_GGUF_ARCH}`)"
            ));
        }
        let hparams: CohereHParams = Self::parse_hparams(&header)?;
        let vocab_tokens: Vec<String> = header.req_str_array(GGUF_KEY_TOKENIZER_TOKENS)?.to_vec();
        let vocab_types: Vec<i32> = header.req_i32_array(GGUF_KEY_TOKENIZER_TOKEN_TYPE)?;
        if vocab_tokens.len() != hparams.vocab_size {
            return Err(format!(
                "GGUF tokenizer count {} != vocab_size {}",
                vocab_tokens.len(),
                hparams.vocab_size
            ));
        }
        let mut tensors: HashMap<String, QuantTensor> =
            load_gguf_tensors_filtered(reader, &header, |name: &str| {
                !name.starts_with(COHERE_TENSOR_PREFIX_TS)
            })?;
        let mel_fb: Vec<f32> = Self::take_f32(&mut tensors, COHERE_TENSOR_MEL_FB)?;
        let window: Vec<f32> = Self::take_f32(&mut tensors, COHERE_TENSOR_WINDOW)?;
        let mel_cfg: CohereMelConfig = CohereMelConfig {
            sample_rate: header.req_i32(COHERE_KV_FE_SAMPLE_RATE)? as usize,
            num_mels: hparams.n_mels,
            n_fft: header.req_i32(COHERE_KV_FE_N_FFT)? as usize,
            win_length: header.req_i32(COHERE_KV_FE_WIN_LEN)? as usize,
            hop_length: header.req_i32(COHERE_KV_FE_HOP_LEN)? as usize,
            pre_emphasis: header.req_f32(COHERE_KV_FE_PREEMPH)?,
        };
        let mel: CohereMelFrontend = CohereMelFrontend::new(mel_cfg, mel_fb, &window)?;
        let pre_encode: CoherePreEncodeWeights = Self::build_pre_encode(&mut tensors, &hparams)?;
        let mut enc_blocks: Vec<CohereEncoderBlock> = Vec::with_capacity(hparams.enc_n_layers);
        for i in 0..hparams.enc_n_layers {
            enc_blocks.push(Self::build_encoder_block(&mut tensors, i, &hparams)?);
        }
        let enc_final_norm: Vec<f32> = Self::take_f32(&mut tensors, COHERE_TENSOR_ENC_FINAL_NORM)?;
        let enc_dec_proj: QuantTensor = Self::take_quant(&mut tensors, COHERE_TENSOR_ENC_DEC_PROJ)?;
        let dec_embed: QuantTensor = Self::take_quant(&mut tensors, COHERE_TENSOR_DEC_EMBED)?;
        let mut dec_blocks: Vec<CohereDecoderBlock> = Vec::with_capacity(hparams.dec_n_layers);
        for i in 0..hparams.dec_n_layers {
            dec_blocks.push(Self::build_decoder_block(&mut tensors, i)?);
        }
        let dec_final_norm: Vec<f32> = Self::take_f32(&mut tensors, COHERE_TENSOR_DEC_FINAL_NORM)?;
        Ok(Self {
            hparams,
            mel,
            pre_encode,
            enc_blocks,
            enc_final_norm,
            enc_dec_proj,
            dec_embed,
            dec_blocks,
            dec_final_norm,
            vocab_tokens,
            vocab_types,
        })
    }

    /// Returns the configured STFT hop length in samples (`160`).
    ///
    /// # Returns
    ///
    /// - `usize` - STFT hop length.
    #[must_use]
    fn mel_hop_length(&self) -> usize {
        let Self { mel, .. } = self;
        mel.hop_length
    }

    /// Parses all required `stt.cohere_v2.*` hyperparameters from a parsed GGUF header.
    ///
    /// # Arguments
    ///
    /// - `&GgufParsedHeader` - Parsed GGUF metadata table.
    ///
    /// # Returns
    ///
    /// - `Result<CohereHParams, String>` - Validated model hyperparameters.
    fn parse_hparams(header: &GgufParsedHeader) -> Result<CohereHParams, String> {
        let sub_factor: usize = header.req_i32(COHERE_KV_SUB_FACTOR)? as usize;
        let mut sub_n_stages: usize = 0;
        let mut f_tmp: usize = sub_factor;
        while f_tmp > 1 {
            f_tmp >>= 1;
            sub_n_stages += 1;
        }
        if sub_n_stages == 0 || (1usize << sub_n_stages) != sub_factor {
            return Err(format!("invalid subsampling factor {sub_factor}"));
        }
        let hparams: CohereHParams = CohereHParams {
            enc_n_layers: header.req_i32(COHERE_KV_ENC_LAYERS)? as usize,
            enc_d_model: header.req_i32(COHERE_KV_ENC_D_MODEL)? as usize,
            enc_n_heads: header.req_i32(COHERE_KV_ENC_HEADS)? as usize,
            enc_head_dim: header.req_i32(COHERE_KV_ENC_HEAD_DIM)? as usize,
            enc_d_ff: header.req_i32(COHERE_KV_ENC_D_FF)? as usize,
            enc_ffn_scale: header.req_f32(COHERE_KV_ENC_FFN_SCALE)?,
            enc_rms_eps: header.req_f32(COHERE_KV_ENC_RMS_EPS)?,
            enc_rope_theta: header.req_f32(COHERE_KV_ENC_ROPE_THETA)?,
            enc_conv_kernel: header.req_i32(COHERE_KV_ENC_CONV_KERNEL)? as usize,
            enc_bn_eps: header.req_f32(COHERE_KV_ENC_BN_EPS)?,
            sub_n_stages,
            sub_channels: header.req_i32(COHERE_KV_SUB_CHANNELS)? as usize,
            sub_kernel: header.req_i32(COHERE_KV_SUB_KERNEL)? as usize,
            sub_stride: header.req_i32(COHERE_KV_SUB_STRIDE)? as usize,
            n_mels: header.req_i32(COHERE_KV_NUM_MELS)? as usize,
            dec_n_layers: header.req_i32(COHERE_KV_DEC_LAYERS)? as usize,
            dec_d_model: header.req_i32(COHERE_KV_DEC_D_MODEL)? as usize,
            dec_n_heads: header.req_i32(COHERE_KV_DEC_HEADS)? as usize,
            dec_n_kv_heads: header.req_i32(COHERE_KV_DEC_KV_HEADS)? as usize,
            dec_head_dim: header.req_i32(COHERE_KV_DEC_HEAD_DIM)? as usize,
            dec_d_ff: header.req_i32(COHERE_KV_DEC_D_FF)? as usize,
            dec_rms_eps: header.req_f32(COHERE_KV_DEC_RMS_EPS)?,
            dec_rope_theta: header.req_f32(COHERE_KV_DEC_ROPE_THETA)?,
            vocab_size: header.req_i32(COHERE_KV_VOCAB_SIZE)? as usize,
            gen_max_length: header.req_i32(COHERE_KV_GEN_MAX_LEN)? as usize,
            eos_id: header.req_i32(COHERE_KV_EOS_ID)?,
            prompt_prefix_ids: header.req_i32_array(COHERE_KV_PROMPT_PREFIX)?,
            prompt_languages: header.req_str_array(COHERE_KV_PROMPT_LANGS)?.to_vec(),
            prompt_language_ids: header.req_i32_array(COHERE_KV_PROMPT_LANG_IDS)?,
            prompt_auto_language_id: header.req_i32(COHERE_KV_PROMPT_AUTO_LANG)?,
            prompt_styles: header.req_str_array(COHERE_KV_PROMPT_STYLES)?.to_vec(),
            prompt_style_ids: header.req_i32_array(COHERE_KV_PROMPT_STYLE_IDS)?,
            no_space_languages: header.req_str_array(COHERE_KV_NO_SPACE_LANGS)?.to_vec(),
            chunk_max_audio_clip_s: header.req_f32(COHERE_KV_CHUNK_MAX_S)?,
            chunk_overlap_s: header.req_f32(COHERE_KV_CHUNK_OVERLAP_S)?,
            chunk_energy_window: header.req_i32(COHERE_KV_CHUNK_WINDOW)? as usize,
        };
        if hparams.enc_n_heads * hparams.enc_head_dim != hparams.enc_d_model
            || hparams.dec_n_heads * hparams.dec_head_dim != hparams.dec_d_model
            || hparams.enc_d_ff == 0
            || hparams.dec_d_ff == 0
            || hparams.dec_n_kv_heads == 0
            || !hparams.dec_n_heads.is_multiple_of(hparams.dec_n_kv_heads)
        {
            return Err(ERR_STT_INVALID_HEAD_DIMS.to_string());
        }
        Ok(hparams)
    }

    /// Removes a quantized tensor from `map`, returning a missing-tensor diagnostic when absent.
    ///
    /// # Arguments
    ///
    /// - `&mut HashMap<String, QuantTensor>` - Loaded GGUF tensor map.
    /// - `&str` - Required tensor name.
    ///
    /// # Returns
    ///
    /// - `Result<QuantTensor, String>` - Owned quantized tensor.
    fn take_quant(
        map: &mut HashMap<String, QuantTensor>,
        name: &str,
    ) -> Result<QuantTensor, String> {
        map.remove(name)
            .ok_or_else(|| format!("missing required local STT tensor `{name}`"))
    }

    /// Removes and dequantizes a tensor into `Vec<f32>`.
    ///
    /// # Arguments
    ///
    /// - `&mut HashMap<String, QuantTensor>` - Loaded GGUF tensor map.
    /// - `&str` - Required tensor name.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<f32>, String>` - Owned `f32` buffer.
    fn take_f32(map: &mut HashMap<String, QuantTensor>, name: &str) -> Result<Vec<f32>, String> {
        let tensor: QuantTensor = Self::take_quant(map, name)?;
        tensor.to_f32_vec()
    }

    /// Extracts pre-encoder Conv2D subsampling weights from `map`.
    ///
    /// # Arguments
    ///
    /// - `&mut HashMap<String, QuantTensor>` - Loaded tensor map.
    /// - `&CohereHParams` - Model hyperparameters.
    ///
    /// # Returns
    ///
    /// - `Result<CoherePreEncodeWeights, String>` - Pre-encoder weights.
    fn build_pre_encode(
        map: &mut HashMap<String, QuantTensor>,
        hp: &CohereHParams,
    ) -> Result<CoherePreEncodeWeights, String> {
        let conv0_w: Vec<f32> = Self::take_f32(map, COHERE_TENSOR_PRE_CONV0_W)?;
        let conv0_b: Vec<f32> = Self::take_f32(map, COHERE_TENSOR_PRE_CONV0_B)?;
        let n_rest: usize = hp.sub_n_stages.saturating_sub(1);
        let mut stages: Vec<CohereSubsampleStage> = Vec::with_capacity(n_rest);
        for st in 0..n_rest {
            let idw: usize = 3 * (st + 1) - 1;
            let ipw: usize = 3 * (st + 1);
            let dw_w: Vec<f32> = Self::take_f32(map, &format!("enc.pre_encode.conv.{idw}.weight"))?;
            let dw_b: Vec<f32> = Self::take_f32(map, &format!("enc.pre_encode.conv.{idw}.bias"))?;
            let pw_w: Vec<f32> = Self::take_f32(map, &format!("enc.pre_encode.conv.{ipw}.weight"))?;
            let pw_b: Vec<f32> = Self::take_f32(map, &format!("enc.pre_encode.conv.{ipw}.bias"))?;
            stages.push(CohereSubsampleStage {
                dw_w,
                dw_b,
                pw_w,
                pw_b,
            });
        }
        let out_w: QuantTensor = Self::take_quant(map, COHERE_TENSOR_PRE_OUT_W)?;
        let out_b: Vec<f32> = Self::take_f32(map, COHERE_TENSOR_PRE_OUT_B)?;
        Ok(CoherePreEncodeWeights {
            conv0_w,
            conv0_b,
            stages,
            out_w,
            out_b,
        })
    }

    /// Extracts one Conformer encoder block (`layer_idx`) and pre-folds BatchNorm1d into `(alpha, beta)`.
    ///
    /// # Arguments
    ///
    /// - `&mut HashMap<String, QuantTensor>` - Loaded tensor map.
    /// - `usize` - Zero-based encoder layer index.
    /// - `&CohereHParams` - Model hyperparameters providing `enc_bn_eps`.
    ///
    /// # Returns
    ///
    /// - `Result<CohereEncoderBlock, String>` - Assembled encoder block weights.
    fn build_encoder_block(
        map: &mut HashMap<String, QuantTensor>,
        layer_idx: usize,
        hp: &CohereHParams,
    ) -> Result<CohereEncoderBlock, String> {
        let p: String = format!("enc.blocks.{layer_idx}");
        let bn_w: Vec<f32> = Self::take_f32(map, &format!("{p}.conv.bn.weight"))?;
        let bn_b: Vec<f32> = Self::take_f32(map, &format!("{p}.conv.bn.bias"))?;
        let bn_rm: Vec<f32> = Self::take_f32(map, &format!("{p}.conv.bn.running_mean"))?;
        let bn_rv: Vec<f32> = Self::take_f32(map, &format!("{p}.conv.bn.running_var"))?;
        let mut conv_bn_alpha: Vec<f32> = Vec::with_capacity(bn_w.len());
        let mut conv_bn_beta: Vec<f32> = Vec::with_capacity(bn_w.len());
        for c in 0..bn_w.len() {
            let invstd: f32 = 1.0 / (bn_rv[c] + hp.enc_bn_eps).sqrt();
            let alpha: f32 = invstd * bn_w[c];
            conv_bn_alpha.push(alpha);
            conv_bn_beta.push(bn_b[c] - bn_rm[c] * alpha);
        }
        Ok(CohereEncoderBlock {
            norm_ff1: Self::take_f32(map, &format!("{p}.norm_ff1.weight"))?,
            ff1_gate_w: Self::take_quant(map, &format!("{p}.ff1.gate_proj.weight"))?,
            ff1_gate_b: Self::take_f32(map, &format!("{p}.ff1.gate_proj.bias"))?,
            ff1_up_w: Self::take_quant(map, &format!("{p}.ff1.up_proj.weight"))?,
            ff1_up_b: Self::take_f32(map, &format!("{p}.ff1.up_proj.bias"))?,
            ff1_down_w: Self::take_quant(map, &format!("{p}.ff1.down_proj.weight"))?,
            ff1_down_b: Self::take_f32(map, &format!("{p}.ff1.down_proj.bias"))?,
            norm_attn: Self::take_f32(map, &format!("{p}.norm_attn.weight"))?,
            attn_q_w: Self::take_quant(map, &format!("{p}.attn.linear_q.weight"))?,
            attn_k_w: Self::take_quant(map, &format!("{p}.attn.linear_k.weight"))?,
            attn_v_w: Self::take_quant(map, &format!("{p}.attn.linear_v.weight"))?,
            attn_out_w: Self::take_quant(map, &format!("{p}.attn.linear_out.weight"))?,
            attn_out_b: Self::take_f32(map, &format!("{p}.attn.linear_out.bias"))?,
            attn_q_norm: Self::take_f32(map, &format!("{p}.attn.q_norm.weight"))?,
            attn_k_norm: Self::take_f32(map, &format!("{p}.attn.k_norm.weight"))?,
            norm_conv: Self::take_f32(map, &format!("{p}.norm_conv.weight"))?,
            conv_pw1_w: Self::take_quant(map, &format!("{p}.conv.pointwise1.weight"))?,
            conv_pw1_b: Self::take_f32(map, &format!("{p}.conv.pointwise1.bias"))?,
            conv_dw_w: Self::take_f32(map, &format!("{p}.conv.depthwise.weight"))?,
            conv_dw_b: Self::take_f32(map, &format!("{p}.conv.depthwise.bias"))?,
            conv_bn_alpha,
            conv_bn_beta,
            conv_pw2_w: Self::take_quant(map, &format!("{p}.conv.pointwise2.weight"))?,
            conv_pw2_b: Self::take_f32(map, &format!("{p}.conv.pointwise2.bias"))?,
            norm_ff2: Self::take_f32(map, &format!("{p}.norm_ff2.weight"))?,
            ff2_gate_w: Self::take_quant(map, &format!("{p}.ff2.gate_proj.weight"))?,
            ff2_gate_b: Self::take_f32(map, &format!("{p}.ff2.gate_proj.bias"))?,
            ff2_up_w: Self::take_quant(map, &format!("{p}.ff2.up_proj.weight"))?,
            ff2_up_b: Self::take_f32(map, &format!("{p}.ff2.up_proj.bias"))?,
            ff2_down_w: Self::take_quant(map, &format!("{p}.ff2.down_proj.weight"))?,
            ff2_down_b: Self::take_f32(map, &format!("{p}.ff2.down_proj.bias"))?,
        })
    }

    /// Extracts one GQA decoder block (`layer_idx`).
    ///
    /// # Arguments
    ///
    /// - `&mut HashMap<String, QuantTensor>` - Loaded tensor map.
    /// - `usize` - Zero-based decoder layer index.
    ///
    /// # Returns
    ///
    /// - `Result<CohereDecoderBlock, String>` - Assembled decoder block weights.
    fn build_decoder_block(
        map: &mut HashMap<String, QuantTensor>,
        layer_idx: usize,
    ) -> Result<CohereDecoderBlock, String> {
        let p: String = format!("dec.blocks.{layer_idx}");
        Ok(CohereDecoderBlock {
            norm_self: Self::take_f32(map, &format!("{p}.norm_self.weight"))?,
            self_q_w: Self::take_quant(map, &format!("{p}.self_attn.q.weight"))?,
            self_k_w: Self::take_quant(map, &format!("{p}.self_attn.k.weight"))?,
            self_v_w: Self::take_quant(map, &format!("{p}.self_attn.v.weight"))?,
            self_o_w: Self::take_quant(map, &format!("{p}.self_attn.out.weight"))?,
            self_q_norm: Self::take_f32(map, &format!("{p}.self_attn.q_norm.weight"))?,
            self_k_norm: Self::take_f32(map, &format!("{p}.self_attn.k_norm.weight"))?,
            norm_cross: Self::take_f32(map, &format!("{p}.norm_cross.weight"))?,
            cross_q_w: Self::take_quant(map, &format!("{p}.cross_attn.q.weight"))?,
            cross_k_w: Self::take_quant(map, &format!("{p}.cross_attn.k.weight"))?,
            cross_v_w: Self::take_quant(map, &format!("{p}.cross_attn.v.weight"))?,
            cross_o_w: Self::take_quant(map, &format!("{p}.cross_attn.out.weight"))?,
            cross_q_norm: Self::take_f32(map, &format!("{p}.cross_attn.q_norm.weight"))?,
            cross_k_norm: Self::take_f32(map, &format!("{p}.cross_attn.k_norm.weight"))?,
            norm_ff: Self::take_f32(map, &format!("{p}.norm_ff.weight"))?,
            ff_gate_w: Self::take_quant(map, &format!("{p}.ffn.gate_proj.weight"))?,
            ff_up_w: Self::take_quant(map, &format!("{p}.ffn.up_proj.weight"))?,
            ff_down_w: Self::take_quant(map, &format!("{p}.ffn.down_proj.weight"))?,
        })
    }

    /// Assembles the decoder prompt `[prefix..., style_id, lang_id]`.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Normalized 2-letter language code or `None` for `<|unklang|>`.
    /// - `bool` - `true` for `"clean"` transcript style, `false` for `"verbatim"`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<i32>, String>` - Prompt token ID sequence.
    fn build_decoder_prompt(
        &self,
        lang: Option<&str>,
        clean_style: bool,
    ) -> Result<Vec<i32>, String> {
        let Self { hparams, .. } = self;
        let mut prompt: Vec<i32> = hparams.prompt_prefix_ids.clone();
        let wanted_style: &str = if clean_style {
            COHERE_STYLE_CLEAN
        } else {
            COHERE_STYLE_VERBATIM
        };
        let style_id: i32 = hparams
            .prompt_styles
            .iter()
            .zip(hparams.prompt_style_ids.iter())
            .find(|(s, _): &(&String, &i32)| s.as_str() == wanted_style)
            .map(|(_, id): (&String, &i32)| *id)
            .or_else(|| hparams.prompt_style_ids.first().copied())
            .ok_or_else(|| ERR_STT_MISSING_STYLE_TOKEN.to_string())?;
        prompt.push(style_id);
        let lang_id: i32 = match lang {
            Some(code) => hparams
                .prompt_languages
                .iter()
                .zip(hparams.prompt_language_ids.iter())
                .find(|(l, _): &(&String, &i32)| l.as_str() == code)
                .map(|(_, id): (&String, &i32)| *id)
                .unwrap_or(hparams.prompt_auto_language_id),
            None => hparams.prompt_auto_language_id,
        };
        prompt.push(lang_id);
        Ok(prompt)
    }

    /// Runs mel extraction, 8x Conv2D subsampling, Conformer blocks, final RMSNorm, and `enc_dec_proj` returning `[T_valid, dec_d_model]`.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Mono 16 kHz audio chunk samples.
    /// - `usize` - Worker thread count.
    ///
    /// # Returns
    ///
    /// - `Result<(Vec<f32>, usize), String>` - Tuple `(enc_dec [T_valid, dec_d_model], T_valid)`.
    fn run_encoder(&self, pcm: &[f32], n_threads: usize) -> Result<(Vec<f32>, usize), String> {
        let Self {
            hparams,
            mel,
            pre_encode,
            enc_blocks,
            enc_final_norm,
            enc_dec_proj,
            ..
        } = self;
        let (mel_buf, t_mel, t_mel_valid): (Vec<f32>, usize, usize) = mel.compute(pcm)?;
        let (mut x, t_full, t_valid): (Vec<f32>, usize, usize) =
            run_cohere_pre_encode(&mel_buf, t_mel, t_mel_valid, pre_encode, hparams, n_threads);
        if t_valid == 0 {
            return Err(ERR_MEL_AUDIO_TOO_SHORT.to_string());
        }
        let (rope_cos, rope_sin): (Vec<f32>, Vec<f32>) =
            build_rope_tables(hparams.enc_rope_theta, hparams.enc_head_dim, 0, t_full);
        let mut norm_buf: Vec<f32> = vec![0.0; t_full * hparams.enc_d_model];
        for block in enc_blocks {
            rms_norm_rows(
                &x,
                &block.norm_ff1,
                hparams.enc_rms_eps,
                t_full,
                &mut norm_buf,
            );
            run_swiglu_residual(
                &mut x,
                &norm_buf,
                (&block.ff1_gate_w, Some(block.ff1_gate_b.as_slice())),
                (&block.ff1_up_w, Some(block.ff1_up_b.as_slice())),
                (&block.ff1_down_w, Some(block.ff1_down_b.as_slice())),
                (hparams.enc_ffn_scale, t_full, n_threads),
            );
            rms_norm_rows(
                &x,
                &block.norm_attn,
                hparams.enc_rms_eps,
                t_full,
                &mut norm_buf,
            );
            run_encoder_self_attn(
                &mut x,
                &norm_buf,
                block,
                hparams,
                (&rope_cos, &rope_sin),
                (t_full, t_valid),
                n_threads,
            );
            rms_norm_rows(
                &x,
                &block.norm_conv,
                hparams.enc_rms_eps,
                t_full,
                &mut norm_buf,
            );
            run_encoder_conv_module(
                &mut x,
                &norm_buf,
                block,
                hparams,
                (t_full, t_valid),
                n_threads,
            );
            rms_norm_rows(
                &x,
                &block.norm_ff2,
                hparams.enc_rms_eps,
                t_full,
                &mut norm_buf,
            );
            run_swiglu_residual(
                &mut x,
                &norm_buf,
                (&block.ff2_gate_w, Some(block.ff2_gate_b.as_slice())),
                (&block.ff2_up_w, Some(block.ff2_up_b.as_slice())),
                (&block.ff2_down_w, Some(block.ff2_down_b.as_slice())),
                (hparams.enc_ffn_scale, t_full, n_threads),
            );
        }
        rms_norm_rows(
            &x,
            enc_final_norm,
            hparams.enc_rms_eps,
            t_valid,
            &mut norm_buf,
        );
        let valid_norm: &[f32] = &norm_buf[..t_valid * hparams.enc_d_model];
        let mut enc_dec: Vec<f32> = vec![0.0; t_valid * hparams.dec_d_model];
        linear_quant(
            enc_dec_proj,
            None,
            valid_norm,
            t_valid,
            &mut enc_dec,
            n_threads,
        );
        Ok((enc_dec, t_valid))
    }

    /// Precomputes cross-attention K/V projections across all decoder layers for one encoded chunk.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Projected encoder representations `[enc_len, dec_d_model]`.
    /// - `usize` - Valid encoder frame count `enc_len`.
    /// - `usize` - Worker thread count.
    ///
    /// # Returns
    ///
    /// - `CohereDecoderKvCache` - Initialized decoder KV cache with populated cross K/V.
    fn init_decoder_kv_cache(
        &self,
        enc_dec: &[f32],
        enc_len: usize,
        n_threads: usize,
    ) -> CohereDecoderKvCache {
        let Self {
            hparams,
            dec_blocks,
            ..
        } = self;
        let d: usize = hparams.dec_d_model;
        let nh: usize = hparams.dec_n_heads;
        let kv_dim: usize = hparams.dec_n_kv_heads * hparams.dec_head_dim;
        let mut cross_k: Vec<Vec<f32>> = Vec::with_capacity(dec_blocks.len());
        let mut cross_v: Vec<Vec<f32>> = Vec::with_capacity(dec_blocks.len());
        let mut self_k: Vec<Vec<f32>> = Vec::with_capacity(dec_blocks.len());
        let mut self_v: Vec<Vec<f32>> = Vec::with_capacity(dec_blocks.len());
        for block in dec_blocks {
            let mut ck: Vec<f32> = vec![0.0; enc_len * d];
            let mut cv: Vec<f32> = vec![0.0; enc_len * d];
            linear_quant(&block.cross_k_w, None, enc_dec, enc_len, &mut ck, n_threads);
            rms_norm_heads_inplace(
                &mut ck,
                &block.cross_k_norm,
                hparams.dec_rms_eps,
                enc_len,
                nh,
            );
            linear_quant(&block.cross_v_w, None, enc_dec, enc_len, &mut cv, n_threads);
            cross_k.push(ck);
            cross_v.push(cv);
            self_k.push(Vec::with_capacity(hparams.gen_max_length * kv_dim));
            self_v.push(Vec::with_capacity(hparams.gen_max_length * kv_dim));
        }
        CohereDecoderKvCache {
            enc_len,
            cross_k,
            cross_v,
            self_k,
            self_v,
            n_past: 0,
        }
    }

    /// Runs one prefill or single-token autoregressive step through all GQA decoder layers and returns the argmax next token ID.
    ///
    /// # Arguments
    ///
    /// - `&[i32]` - Input token IDs (`prompt` on step 0, `[last_tok]` on subsequent steps).
    /// - `&mut CohereDecoderKvCache` - Mutable self/cross KV cache updated in-place.
    /// - `usize` - Worker thread count.
    ///
    /// # Returns
    ///
    /// - `Result<i32, String>` - Next greedy token ID (`0..vocab_size`).
    fn decoder_step_argmax(
        &self,
        tokens: &[i32],
        cache: &mut CohereDecoderKvCache,
        n_threads: usize,
    ) -> Result<i32, String> {
        let Self {
            hparams,
            dec_embed,
            dec_blocks,
            dec_final_norm,
            ..
        } = self;
        let n_tok: usize = tokens.len();
        let d: usize = hparams.dec_d_model;
        let nh: usize = hparams.dec_n_heads;
        let n_kv: usize = hparams.dec_n_kv_heads;
        let hd: usize = hparams.dec_head_dim;
        let kv_dim: usize = n_kv * hd;
        let gqa_group: usize = nh / n_kv;
        let pos0: usize = cache.n_past;
        let mut x: Vec<f32> = vec![0.0; n_tok * d];
        for (ti, &tok) in tokens.iter().enumerate() {
            if tok < 0 || (tok as usize) >= hparams.vocab_size {
                return Err(format!("decoder token id {tok} out of vocab bounds"));
            }
            dec_embed.dequantize_row_into(tok as usize, &mut x[ti * d..(ti + 1) * d])?;
        }
        let (rope_cos, rope_sin): (Vec<f32>, Vec<f32>) =
            build_rope_tables(hparams.dec_rope_theta, hd, pos0, n_tok);
        let scale: f32 = (f64::from(hd as u32).powf(-0.5)) as f32;
        let mut h_norm: Vec<f32> = vec![0.0; n_tok * d];
        for (layer_idx, block) in dec_blocks.iter().enumerate() {
            rms_norm_rows(
                &x,
                &block.norm_self,
                hparams.dec_rms_eps,
                n_tok,
                &mut h_norm,
            );
            let mut q: Vec<f32> = vec![0.0; n_tok * d];
            let mut k: Vec<f32> = vec![0.0; n_tok * kv_dim];
            let mut v: Vec<f32> = vec![0.0; n_tok * kv_dim];
            linear_quant(&block.self_q_w, None, &h_norm, n_tok, &mut q, n_threads);
            linear_quant(&block.self_k_w, None, &h_norm, n_tok, &mut k, n_threads);
            linear_quant(&block.self_v_w, None, &h_norm, n_tok, &mut v, n_threads);
            rms_norm_heads_inplace(&mut q, &block.self_q_norm, hparams.dec_rms_eps, n_tok, nh);
            rms_norm_heads_inplace(&mut k, &block.self_k_norm, hparams.dec_rms_eps, n_tok, n_kv);
            for ti in 0..n_tok {
                let cos_t: &[f32] = &rope_cos[ti * hd..(ti + 1) * hd];
                let sin_t: &[f32] = &rope_sin[ti * hd..(ti + 1) * hd];
                for hi in 0..nh {
                    let off: usize = (ti * nh + hi) * hd;
                    apply_rope_neox_head(&mut q[off..off + hd], cos_t, sin_t);
                }
                for hi in 0..n_kv {
                    let off: usize = (ti * n_kv + hi) * hd;
                    apply_rope_neox_head(&mut k[off..off + hd], cos_t, sin_t);
                }
            }
            cache.self_k[layer_idx].extend_from_slice(&k);
            cache.self_v[layer_idx].extend_from_slice(&v);
            let sk_all: &[f32] = cache.self_k[layer_idx].as_slice();
            let sv_all: &[f32] = cache.self_v[layer_idx].as_slice();
            let mut self_cat: Vec<f32> = vec![0.0; n_tok * d];
            let mut scores: Vec<f32> = Vec::with_capacity(pos0 + n_tok);
            for ti in 0..n_tok {
                let n_kv_vis: usize = pos0 + ti + 1;
                scores.resize(n_kv_vis, 0.0);
                for hi in 0..nh {
                    let kvh: usize = hi / gqa_group;
                    let q_vec: &[f32] = &q[(ti * nh + hi) * hd..(ti * nh + hi + 1) * hd];
                    for (tk, slot) in scores.iter_mut().enumerate().take(n_kv_vis) {
                        let k_off: usize = tk * kv_dim + kvh * hd;
                        *slot = dot_f32_fast(q_vec, &sk_all[k_off..k_off + hd]) * scale;
                    }
                    softmax_inplace(&mut scores);
                    let dst: &mut [f32] =
                        &mut self_cat[(ti * nh + hi) * hd..(ti * nh + hi + 1) * hd];
                    for (tk, &w) in scores.iter().enumerate().take(n_kv_vis) {
                        let v_off: usize = tk * kv_dim + kvh * hd;
                        let v_vec: &[f32] = &sv_all[v_off..v_off + hd];
                        for j in 0..hd {
                            dst[j] += w * v_vec[j];
                        }
                    }
                }
            }
            let mut self_out: Vec<f32> = vec![0.0; n_tok * d];
            linear_quant(
                &block.self_o_w,
                None,
                &self_cat,
                n_tok,
                &mut self_out,
                n_threads,
            );
            for i in 0..x.len() {
                x[i] += self_out[i];
            }
            rms_norm_rows(
                &x,
                &block.norm_cross,
                hparams.dec_rms_eps,
                n_tok,
                &mut h_norm,
            );
            let mut cq: Vec<f32> = vec![0.0; n_tok * d];
            linear_quant(&block.cross_q_w, None, &h_norm, n_tok, &mut cq, n_threads);
            rms_norm_heads_inplace(&mut cq, &block.cross_q_norm, hparams.dec_rms_eps, n_tok, nh);
            let ck_all: &[f32] = cache.cross_k[layer_idx].as_slice();
            let cv_all: &[f32] = cache.cross_v[layer_idx].as_slice();
            let mut cross_cat: Vec<f32> = vec![0.0; n_tok * d];
            let mut c_scores: Vec<f32> = vec![0.0; cache.enc_len];
            for ti in 0..n_tok {
                for hi in 0..nh {
                    let q_vec: &[f32] = &cq[(ti * nh + hi) * hd..(ti * nh + hi + 1) * hd];
                    for (tk, slot) in c_scores.iter_mut().enumerate().take(cache.enc_len) {
                        let k_off: usize = tk * d + hi * hd;
                        *slot = dot_f32_fast(q_vec, &ck_all[k_off..k_off + hd]) * scale;
                    }
                    softmax_inplace(&mut c_scores);
                    let dst: &mut [f32] =
                        &mut cross_cat[(ti * nh + hi) * hd..(ti * nh + hi + 1) * hd];
                    for (tk, &w) in c_scores.iter().enumerate().take(cache.enc_len) {
                        let v_off: usize = tk * d + hi * hd;
                        let v_vec: &[f32] = &cv_all[v_off..v_off + hd];
                        for j in 0..hd {
                            dst[j] += w * v_vec[j];
                        }
                    }
                }
            }
            let mut cross_out: Vec<f32> = vec![0.0; n_tok * d];
            linear_quant(
                &block.cross_o_w,
                None,
                &cross_cat,
                n_tok,
                &mut cross_out,
                n_threads,
            );
            for i in 0..x.len() {
                x[i] += cross_out[i];
            }
            rms_norm_rows(&x, &block.norm_ff, hparams.dec_rms_eps, n_tok, &mut h_norm);
            run_swiglu_residual(
                &mut x,
                &h_norm,
                (&block.ff_gate_w, None),
                (&block.ff_up_w, None),
                (&block.ff_down_w, None),
                (1.0, n_tok, n_threads),
            );
        }
        cache.n_past += n_tok;
        let last_in: &[f32] = &x[(n_tok - 1) * d..n_tok * d];
        let mut last_norm: Vec<f32> = vec![0.0; d];
        rms_norm_rows(
            last_in,
            dec_final_norm,
            hparams.dec_rms_eps,
            1,
            &mut last_norm,
        );
        let mut logits: Vec<f32> = vec![0.0; hparams.vocab_size];
        linear_quant(dec_embed, None, &last_norm, 1, &mut logits, n_threads);
        let mut best_id: usize = 0;
        let mut best_val: f32 = f32::NEG_INFINITY;
        for (idx, &val) in logits.iter().enumerate() {
            if val > best_val {
                best_val = val;
                best_id = idx;
            }
        }
        Ok(best_id as i32)
    }

    /// Runs greedy autoregressive decoding from `prompt` up to `eos_id` or `gen_max_length`.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Encoded acoustic features `[enc_len, dec_d_model]`.
    /// - `usize` - Valid encoder frame count.
    /// - `&[i32]` - Initial decoder prompt token IDs.
    /// - `usize` - Worker thread count.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<i32>, String>` - Generated token IDs excluding prompt and EOS.
    fn run_decoder_greedy(
        &self,
        enc_dec: &[f32],
        enc_len: usize,
        prompt: &[i32],
        n_threads: usize,
    ) -> Result<Vec<i32>, String> {
        let Self { hparams, .. } = self;
        let mut cache: CohereDecoderKvCache =
            self.init_decoder_kv_cache(enc_dec, enc_len, n_threads);
        let mut next_tok: i32 = self.decoder_step_argmax(prompt, &mut cache, n_threads)?;
        let mut generated: Vec<i32> = Vec::new();
        while next_tok != hparams.eos_id && cache.n_past + 1 < hparams.gen_max_length {
            generated.push(next_tok);
            let step_in: [i32; 1] = [next_tok];
            next_tok = self.decoder_step_argmax(&step_in, &mut cache, n_threads)?;
        }
        Ok(generated)
    }
}
