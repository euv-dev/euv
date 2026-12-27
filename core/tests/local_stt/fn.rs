use super::*;

fn push_gguf_str(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

fn push_kv_str(buf: &mut Vec<u8>, key: &str, val: &str) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_STRING.to_le_bytes());
    push_gguf_str(buf, val);
}

fn push_kv_u32(buf: &mut Vec<u8>, key: &str, val: u32) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_UINT32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_u64(buf: &mut Vec<u8>, key: &str, val: u64) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_UINT64.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_i32(buf: &mut Vec<u8>, key: &str, val: i32) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_INT32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_f32(buf: &mut Vec<u8>, key: &str, val: f32) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_FLOAT32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_str_array(buf: &mut Vec<u8>, key: &str, vals: &[&str]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_STRING.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        push_gguf_str(buf, v);
    }
}

fn push_kv_i32_array(buf: &mut Vec<u8>, key: &str, vals: &[i32]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_INT32.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        buf.extend_from_slice(&v.to_le_bytes());
    }
}

fn push_kv_u32_array(buf: &mut Vec<u8>, key: &str, vals: &[u32]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_UINT32.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        buf.extend_from_slice(&v.to_le_bytes());
    }
}

fn push_kv_u8_array(buf: &mut Vec<u8>, key: &str, vals: &[u8]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_UINT8.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    buf.extend_from_slice(vals);
}

fn push_synth_tensor(
    tensors: &mut Vec<(String, Vec<u64>, Vec<f32>)>,
    name: &str,
    dims: &[u64],
    fill: f32,
) {
    let count: usize = dims.iter().copied().product::<u64>() as usize;
    tensors.push((name.to_string(), dims.to_vec(), vec![fill; count]));
}

fn build_synthetic_stt_gguf(
    version: u32,
    arch_override: Option<&str>,
    use_u64_align: bool,
    sub_factor: i32,
    vocab_override: Option<i32>,
) -> Vec<u8> {
    let mut kv_entries: Vec<u8> = Vec::new();
    let mut kv_count: u64 = 0;
    let arch: &str = arch_override.unwrap_or(COHERE_GGUF_ARCH);
    push_kv_str(&mut kv_entries, COHERE_KV_ARCH, arch);
    kv_count += 1;
    if use_u64_align {
        push_kv_u64(&mut kv_entries, GGUF_KEY_GENERAL_ALIGNMENT, 32);
    } else {
        push_kv_u32(&mut kv_entries, GGUF_KEY_GENERAL_ALIGNMENT, 32);
    }
    kv_count += 1;
    push_kv_u8_array(
        &mut kv_entries,
        "tokenizer.ggml.precompiled_charsmap",
        &[1, 2, 3, 4],
    );
    kv_count += 1;
    push_kv_str_array(&mut kv_entries, "tokenizer.ggml.merges", &["a b"]);
    kv_count += 1;
    push_kv_u8_array(&mut kv_entries, "stt.cohere_v2.extra_bytes", &[9, 8]);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_u8");
    kv_entries.extend_from_slice(&GGUF_VAL_UINT8.to_le_bytes());
    kv_entries.push(7);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_i8");
    kv_entries.extend_from_slice(&GGUF_VAL_INT8.to_le_bytes());
    kv_entries.push(0xFE);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_u16");
    kv_entries.extend_from_slice(&GGUF_VAL_UINT16.to_le_bytes());
    kv_entries.extend_from_slice(&12u16.to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_i16");
    kv_entries.extend_from_slice(&GGUF_VAL_INT16.to_le_bytes());
    kv_entries.extend_from_slice(&(-3i16).to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_bool");
    kv_entries.extend_from_slice(&GGUF_VAL_BOOL.to_le_bytes());
    kv_entries.push(1);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_u64");
    kv_entries.extend_from_slice(&GGUF_VAL_UINT64.to_le_bytes());
    kv_entries.extend_from_slice(&42u64.to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_i64");
    kv_entries.extend_from_slice(&GGUF_VAL_INT64.to_le_bytes());
    kv_entries.extend_from_slice(&(-9i64).to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_f64");
    kv_entries.extend_from_slice(&GGUF_VAL_FLOAT64.to_le_bytes());
    kv_entries.extend_from_slice(&1.5f64.to_le_bytes());
    kv_count += 1;
    push_kv_u32_array(&mut kv_entries, "stt.cohere_v2.extra_u32_arr", &[1, 2]);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_LAYERS, 1);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_D_MODEL, 4);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_HEADS, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_HEAD_DIM, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_D_FF, 4);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_FFN_SCALE, 0.5);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_RMS_EPS, 1e-5);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_ROPE_THETA, 10_000.0);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_CONV_KERNEL, 3);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_BN_EPS, 1e-5);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_FACTOR, sub_factor);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_CHANNELS, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_KERNEL, 3);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_STRIDE, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_NUM_MELS, 4);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_LAYERS, 1);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_D_MODEL, 4);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_HEADS, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_KV_HEADS, 1);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_HEAD_DIM, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_D_FF, 4);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_DEC_RMS_EPS, 1e-5);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_DEC_ROPE_THETA, 10_000.0);
    kv_count += 1;
    push_kv_i32(
        &mut kv_entries,
        COHERE_KV_VOCAB_SIZE,
        vocab_override.unwrap_or(8),
    );
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_GEN_MAX_LEN, 8);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_EOS_ID, 3);
    kv_count += 1;
    push_kv_i32_array(&mut kv_entries, COHERE_KV_PROMPT_PREFIX, &[0, 1]);
    kv_count += 1;
    push_kv_str_array(&mut kv_entries, COHERE_KV_PROMPT_LANGS, &["en", "zh"]);
    kv_count += 1;
    push_kv_i32_array(&mut kv_entries, COHERE_KV_PROMPT_LANG_IDS, &[4, 5]);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_PROMPT_AUTO_LANG, 6);
    kv_count += 1;
    push_kv_str_array(
        &mut kv_entries,
        COHERE_KV_PROMPT_STYLES,
        &["verbatim", "clean"],
    );
    kv_count += 1;
    push_kv_i32_array(&mut kv_entries, COHERE_KV_PROMPT_STYLE_IDS, &[1, 2]);
    kv_count += 1;
    push_kv_str_array(&mut kv_entries, COHERE_KV_NO_SPACE_LANGS, &["zh"]);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_CHUNK_MAX_S, 1.0);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_CHUNK_OVERLAP_S, 0.2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_CHUNK_WINDOW, 160);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_SAMPLE_RATE, 16_000);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_N_FFT, 64);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_WIN_LEN, 32);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_HOP_LEN, 16);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_FE_PREEMPH, 0.97);
    kv_count += 1;
    push_kv_str_array(
        &mut kv_entries,
        GGUF_KEY_TOKENIZER_TOKENS,
        &[
            "<pad>",
            "<bos>",
            "<style>",
            "<|endoftext|>",
            "<|en|>",
            "<|zh|>",
            "<|unklang|>",
            "\u{2581}hello",
        ],
    );
    kv_count += 1;
    push_kv_i32_array(
        &mut kv_entries,
        GGUF_KEY_TOKENIZER_TOKEN_TYPE,
        &[3, 3, 3, 3, 3, 3, 3, 1],
    );
    kv_count += 1;
    let mut tensors: Vec<(String, Vec<u64>, Vec<f32>)> = Vec::new();
    let mut mel_fb: Vec<f32> = vec![0.0; 33 * 4];
    mel_fb[1] = 1.0;
    mel_fb[33 + 2] = 1.0;
    mel_fb[66 + 3] = 1.0;
    mel_fb[99 + 4] = 1.0;
    tensors.push((COHERE_TENSOR_MEL_FB.to_string(), vec![33, 4], mel_fb));
    push_synth_tensor(&mut tensors, COHERE_TENSOR_WINDOW, &[32], 1.0);
    push_synth_tensor(&mut tensors, "ts.ignored.weight", &[4], 0.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_CONV0_W, &[3, 3, 1, 2], 0.05);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_CONV0_B, &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.2.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.2.bias", &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.3.weight",
        &[1, 1, 2, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.3.bias", &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.5.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.5.bias", &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.6.weight",
        &[1, 1, 2, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.6.bias", &[2], 0.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_OUT_W, &[2, 4], 0.05);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_OUT_B, &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_ff1.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff1.gate_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff1.up_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff1.down_proj.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_attn.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_q.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_k.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_v.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_out.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.attn.linear_out.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.attn.q_norm.weight", &[2], 1.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.attn.k_norm.weight", &[2], 1.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_conv.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.pointwise1.weight",
        &[4, 8],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.pointwise1.bias", &[8], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.depthwise.weight",
        &[3, 1, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.depthwise.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.weight", &[4], 1.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.running_mean", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.running_var", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.pointwise2.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.pointwise2.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_ff2.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff2.gate_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff2.up_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff2.down_proj.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_ENC_FINAL_NORM, &[4], 1.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_ENC_DEC_PROJ, &[4, 4], 0.05);
    let mut dec_embed: Vec<f32> = vec![0.01; 4 * 8];
    dec_embed[3 * 4] = 2.0;
    dec_embed[7 * 4 + 1] = 2.5;
    tensors.push((COHERE_TENSOR_DEC_EMBED.to_string(), vec![4, 8], dec_embed));
    push_synth_tensor(&mut tensors, "dec.blocks.0.norm_self.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.q.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.k.weight",
        &[4, 2],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.v.weight",
        &[4, 2],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.out.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.q_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.k_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(&mut tensors, "dec.blocks.0.norm_cross.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.q.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.k.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.v.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.out.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.q_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.k_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(&mut tensors, "dec.blocks.0.norm_ff.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, COHERE_TENSOR_DEC_FINAL_NORM, &[4], 1.0);
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(GGUF_MAGIC);
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&(tensors.len() as u64).to_le_bytes());
    out.extend_from_slice(&kv_count.to_le_bytes());
    out.extend_from_slice(&kv_entries);
    let mut rel_off: u64 = 0;
    let mut data_blob: Vec<u8> = Vec::new();
    for (name, dims, values) in tensors.iter() {
        push_gguf_str(&mut out, name);
        out.extend_from_slice(&(dims.len() as u32).to_le_bytes());
        for d in dims {
            out.extend_from_slice(&d.to_le_bytes());
        }
        out.extend_from_slice(&GGML_TYPE_F32.to_le_bytes());
        out.extend_from_slice(&rel_off.to_le_bytes());
        for v in values {
            data_blob.extend_from_slice(&v.to_le_bytes());
        }
        let rem: usize = data_blob.len() % 32;
        if rem != 0 {
            data_blob.resize(data_blob.len() + (32 - rem), 0);
        }
        rel_off = data_blob.len() as u64;
    }
    let hdr_rem: usize = out.len() % 32;
    if hdr_rem != 0 {
        out.resize(out.len() + (32 - hdr_rem), 0);
    }
    out.extend_from_slice(&data_blob);
    out
}

fn build_wav_bytes(
    format_code: u16,
    channels: u16,
    sample_rate: u32,
    bits: u16,
    pcm: &[u8],
) -> Vec<u8> {
    let mut wav: Vec<u8> = Vec::new();
    let data_bytes: u32 = pcm.len() as u32;
    let block_align: u16 = channels * (bits / 8);
    let byte_rate: u32 = sample_rate * u32::from(block_align);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&format_code.to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    wav.extend_from_slice(pcm);
    wav
}

#[cfg(not(target_arch = "wasm32"))]
fn make_stt_temp_dir(label: &str) -> PathBuf {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    let dir: PathBuf = env::temp_dir().join(format!("euv-local-stt-{label}-{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn test_ggml_quant_type_codes_sizes_and_errors() {
    assert_eq!(GgmlQuantType::from_gguf_code(0), Ok(GgmlQuantType::F32));
    assert_eq!(GgmlQuantType::from_gguf_code(1), Ok(GgmlQuantType::F16));
    assert_eq!(GgmlQuantType::from_gguf_code(2), Ok(GgmlQuantType::Q4_0));
    assert_eq!(GgmlQuantType::from_gguf_code(8), Ok(GgmlQuantType::Q8_0));
    assert_eq!(GgmlQuantType::from_gguf_code(10), Ok(GgmlQuantType::Q2K));
    assert_eq!(GgmlQuantType::from_gguf_code(11), Ok(GgmlQuantType::Q3K));
    assert_eq!(GgmlQuantType::from_gguf_code(12), Ok(GgmlQuantType::Q4K));
    assert_eq!(GgmlQuantType::from_gguf_code(13), Ok(GgmlQuantType::Q5K));
    assert_eq!(GgmlQuantType::from_gguf_code(14), Ok(GgmlQuantType::Q6K));
    assert_eq!(GgmlQuantType::from_gguf_code(30), Ok(GgmlQuantType::Bf16));
    assert!(GgmlQuantType::from_gguf_code(999).is_err());
    assert!(GgmlQuantType::from_gguf_code(3).is_err());
    assert_eq!(GgmlQuantType::F32.block_elems(), 1);
    assert_eq!(GgmlQuantType::F16.block_elems(), 1);
    assert_eq!(GgmlQuantType::Bf16.block_elems(), 1);
    assert_eq!(GgmlQuantType::Q4_0.block_elems(), 32);
    assert_eq!(GgmlQuantType::Q8_0.block_elems(), 32);
    assert_eq!(GgmlQuantType::Q2K.block_elems(), 256);
    assert_eq!(GgmlQuantType::Q3K.block_elems(), 256);
    assert_eq!(GgmlQuantType::Q4K.block_elems(), 256);
    assert_eq!(GgmlQuantType::Q5K.block_elems(), 256);
    assert_eq!(GgmlQuantType::Q6K.block_elems(), 256);
    assert_eq!(GgmlQuantType::F32.block_bytes(), 4);
    assert_eq!(GgmlQuantType::F16.block_bytes(), 2);
    assert_eq!(GgmlQuantType::Bf16.block_bytes(), 2);
    assert_eq!(GgmlQuantType::Q4_0.block_bytes(), 18);
    assert_eq!(GgmlQuantType::Q8_0.block_bytes(), 34);
    assert_eq!(GgmlQuantType::Q2K.block_bytes(), 84);
    assert_eq!(GgmlQuantType::Q3K.block_bytes(), 110);
    assert_eq!(GgmlQuantType::Q4K.block_bytes(), 144);
    assert_eq!(GgmlQuantType::Q5K.block_bytes(), 176);
    assert_eq!(GgmlQuantType::Q6K.block_bytes(), 210);
    assert_eq!(GgmlQuantType::Q4K.row_bytes(768), Ok(3 * 144));
    assert_eq!(GgmlQuantType::Q5K.row_bytes(2304), Ok(9 * 176));
    assert_eq!(GgmlQuantType::Q6K.row_bytes(1024), Ok(4 * 210));
    assert_eq!(GgmlQuantType::Q8_0.row_bytes(768), Ok(24 * 34));
    assert_eq!(GgmlQuantType::Q2K.row_bytes(512), Ok(2 * 84));
    assert_eq!(GgmlQuantType::Q3K.row_bytes(512), Ok(2 * 110));
    assert!(GgmlQuantType::Q4K.row_bytes(100).is_err());
    assert!(GgmlQuantType::Q4_0.row_bytes(17).is_err());
    assert!(GgmlQuantType::F32.row_bytes(usize::MAX).is_err());
}

#[test]
fn test_f16_bf16_all_dequantizers_and_quant_tensor_helpers() {
    assert!((f16_to_f32(0x3C00) - 1.0).abs() < 1e-6);
    assert!((f16_to_f32(0xC000) + 2.0).abs() < 1e-6);
    assert_eq!(f16_to_f32(0x0000), 0.0);
    assert_eq!(f16_to_f32(0x8000), -0.0);
    assert!(f16_to_f32(0x0001) > 0.0);
    assert!(f16_to_f32(0x0200) > 0.0);
    assert!(f16_to_f32(0x7C00).is_infinite());
    assert!(f16_to_f32(0xFC00).is_infinite());
    assert!(f16_to_f32(0x7E00).is_nan());
    assert!((bf16_to_f32(0x3F80) - 1.0).abs() < 1e-6);
    assert!((bf16_to_f32(0xBF80) + 1.0).abs() < 1e-6);
    let scales12: [u8; 12] = [
        0xC1, 0x82, 0x43, 0x04, 0xC5, 0x86, 0x47, 0x08, 0x21, 0x43, 0x65, 0x87,
    ];
    for j in 0..8 {
        let (sc, mn): (u8, u8) = get_scale_min_k4(j, &scales12);
        assert!(sc <= 63 && mn <= 63);
    }
    let mut f32_bytes: Vec<u8> = Vec::new();
    f32_bytes.extend_from_slice(&1.5f32.to_le_bytes());
    f32_bytes.extend_from_slice(&(-2.25f32).to_le_bytes());
    let mut out2: [f32; 2] = [0.0; 2];
    assert!(dequantize_row(GgmlQuantType::F32, &f32_bytes, &mut out2).is_ok());
    assert!((out2[0] - 1.5).abs() < 1e-6);
    assert!((out2[1] + 2.25).abs() < 1e-6);
    let mut f16_bytes: Vec<u8> = Vec::new();
    f16_bytes.extend_from_slice(&0x3C00u16.to_le_bytes());
    f16_bytes.extend_from_slice(&0xC000u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::F16, &f16_bytes, &mut out2).is_ok());
    assert!((out2[0] - 1.0).abs() < 1e-6);
    assert!((out2[1] + 2.0).abs() < 1e-6);
    let mut bf16_bytes: Vec<u8> = Vec::new();
    bf16_bytes.extend_from_slice(&0x3F80u16.to_le_bytes());
    bf16_bytes.extend_from_slice(&0xBF80u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Bf16, &bf16_bytes, &mut out2).is_ok());
    assert!((out2[0] - 1.0).abs() < 1e-6);
    assert!((out2[1] + 1.0).abs() < 1e-6);
    let mut q8_blk: Vec<u8> = vec![0u8; 34];
    q8_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q8_blk[2] = 5;
    q8_blk[3] = (-3i8) as u8;
    let mut out32: [f32; 32] = [0.0; 32];
    assert!(dequantize_row(GgmlQuantType::Q8_0, &q8_blk, &mut out32).is_ok());
    assert!((out32[0] - 5.0).abs() < 1e-5);
    assert!((out32[1] + 3.0).abs() < 1e-5);
    let mut q4_0_blk: Vec<u8> = vec![0u8; 18];
    q4_0_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q4_0_blk[2] = 0xA9;
    assert!(dequantize_row(GgmlQuantType::Q4_0, &q4_0_blk, &mut out32).is_ok());
    assert!((out32[0] - 1.0).abs() < 1e-5);
    assert!((out32[16] - 2.0).abs() < 1e-5);
    let mut out256: [f32; 256] = [0.0; 256];
    let mut q2k_blk: Vec<u8> = vec![0u8; 84];
    q2k_blk[0] = 0x12;
    q2k_blk[16] = 0x03;
    q2k_blk[80..82].copy_from_slice(&0x3C00u16.to_le_bytes());
    q2k_blk[82..84].copy_from_slice(&0x3C00u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Q2K, &q2k_blk, &mut out256).is_ok());
    assert!((out256[0] - 5.0).abs() < 1e-5);
    let mut q3k_blk: Vec<u8> = vec![0u8; 110];
    q3k_blk[0] = 0x55;
    q3k_blk[16] = 0xAA;
    q3k_blk[32] = 0xFF;
    q3k_blk[96] = 0x33;
    q3k_blk[108..110].copy_from_slice(&0x3C00u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Q3K, &q3k_blk, &mut out256).is_ok());
    let mut q4k_blk: Vec<u8> = vec![0u8; 144];
    q4k_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q4k_blk[4] = 2;
    q4k_blk[16] = 0x03;
    assert!(dequantize_row(GgmlQuantType::Q4K, &q4k_blk, &mut out256).is_ok());
    assert!((out256[0] - 6.0).abs() < 1e-5);
    let mut q5k_blk: Vec<u8> = vec![0u8; 176];
    q5k_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q5k_blk[4] = 1;
    q5k_blk[16] = 0x03;
    q5k_blk[48] = 0x12;
    assert!(dequantize_row(GgmlQuantType::Q5K, &q5k_blk, &mut out256).is_ok());
    assert!((out256[0] - 18.0).abs() < 1e-5);
    let mut q6k_blk: Vec<u8> = vec![0u8; 210];
    q6k_blk[0] = 0x01;
    q6k_blk[128] = 0x02;
    q6k_blk[192] = 1;
    q6k_blk[208..210].copy_from_slice(&0x3C00u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Q6K, &q6k_blk, &mut out256).is_ok());
    assert!((out256[0] - 1.0).abs() < 1e-5);
    assert!(dequantize_row(GgmlQuantType::F32, &[0u8; 3], &mut out2).is_err());
    let empty_qt: QuantTensor = QuantTensor {
        dims: Vec::new(),
        quant: GgmlQuantType::F32,
        data: Vec::new(),
    };
    assert_eq!(empty_qt.ne0(), 0);
    assert_eq!(empty_qt.n_rows(), 0);
    let qt2: QuantTensor = QuantTensor {
        dims: vec![2],
        quant: GgmlQuantType::F32,
        data: f32_bytes,
    };
    assert_eq!(qt2.ne0(), 2);
    assert_eq!(qt2.n_rows(), 1);
    assert_eq!(qt2.to_f32_vec().unwrap(), vec![1.5, -2.25]);
    let mut wrong_out: [f32; 1] = [0.0];
    assert!(qt2.dequantize_row_into(0, &mut wrong_out).is_err());
    assert!(qt2.dequantize_row_into(5, &mut out2).is_err());
}

#[test]
fn test_gguf_v2_v3_parsing_metadata_and_validation_errors() {
    let v2_bytes: Vec<u8> = build_synthetic_stt_gguf(2, None, true, 8, None);
    let mut cur_v2: Cursor<&[u8]> = Cursor::new(&v2_bytes);
    let hdr_v2: GgufParsedHeader = parse_gguf_header(&mut cur_v2).unwrap();
    assert_eq!(hdr_v2.req_i32("meta.extra_u8"), Ok(7));
    assert_eq!(hdr_v2.req_i32("meta.extra_u16"), Ok(12));
    assert_eq!(hdr_v2.req_i32("meta.extra_u64"), Ok(42));
    assert_eq!(hdr_v2.req_i32("meta.extra_i64"), Ok(-9));
    assert_eq!(hdr_v2.req_f32("meta.extra_f64"), Ok(1.5));
    assert_eq!(
        hdr_v2.req_i32_array("stt.cohere_v2.extra_u32_arr"),
        Ok(vec![1, 2])
    );
    assert!(hdr_v2.req_i32("missing.key").is_err());
    assert!(hdr_v2.req_f32("missing.key").is_err());
    assert!(hdr_v2.req_str("missing.key").is_err());
    assert!(hdr_v2.req_str_array("missing.key").is_err());
    assert!(hdr_v2.req_i32_array("missing.key").is_err());
    let model_v2: LocalSttModel = LocalSttModel::from_gguf_bytes(&v2_bytes).unwrap();
    assert_eq!(
        model_v2.supported_languages(),
        &["en".to_string(), "zh".to_string()]
    );
    assert!(LocalSttModel::from_gguf_bytes(b"BAD!").is_err());
    assert!(LocalSttModel::from_gguf_bytes(b"GG").is_err());
    let wrong_arch: Vec<u8> = build_synthetic_stt_gguf(3, Some("whisper"), false, 8, None);
    assert!(LocalSttModel::from_gguf_bytes(&wrong_arch).is_err());
    let bad_sub: Vec<u8> = build_synthetic_stt_gguf(3, None, false, 3, None);
    assert!(LocalSttModel::from_gguf_bytes(&bad_sub).is_err());
    let bad_vocab: Vec<u8> = build_synthetic_stt_gguf(3, None, false, 8, Some(99));
    assert!(LocalSttModel::from_gguf_bytes(&bad_vocab).is_err());
    let mut bad_ver: Vec<u8> = Vec::new();
    bad_ver.extend_from_slice(GGUF_MAGIC);
    bad_ver.extend_from_slice(&99u32.to_le_bytes());
    bad_ver.extend_from_slice(&0u64.to_le_bytes());
    bad_ver.extend_from_slice(&0u64.to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&bad_ver).is_err());
    let mut huge_hdr: Vec<u8> = Vec::new();
    huge_hdr.extend_from_slice(GGUF_MAGIC);
    huge_hdr.extend_from_slice(&3u32.to_le_bytes());
    huge_hdr.extend_from_slice(&1_000_000u64.to_le_bytes());
    huge_hdr.extend_from_slice(&0u64.to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&huge_hdr).is_err());
    let mut bad_str_len: Vec<u8> = Vec::new();
    bad_str_len.extend_from_slice(GGUF_MAGIC);
    bad_str_len.extend_from_slice(&3u32.to_le_bytes());
    bad_str_len.extend_from_slice(&0u64.to_le_bytes());
    bad_str_len.extend_from_slice(&1u64.to_le_bytes());
    bad_str_len.extend_from_slice(&(GGUF_MAX_STRING_BYTES + 1).to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&bad_str_len).is_err());
    let mut bad_vtype: Vec<u8> = Vec::new();
    bad_vtype.extend_from_slice(GGUF_MAGIC);
    bad_vtype.extend_from_slice(&3u32.to_le_bytes());
    bad_vtype.extend_from_slice(&0u64.to_le_bytes());
    bad_vtype.extend_from_slice(&1u64.to_le_bytes());
    push_gguf_str(&mut bad_vtype, "k");
    bad_vtype.extend_from_slice(&99u32.to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&bad_vtype).is_err());
    let mut bad_dims: Vec<u8> = Vec::new();
    bad_dims.extend_from_slice(GGUF_MAGIC);
    bad_dims.extend_from_slice(&3u32.to_le_bytes());
    bad_dims.extend_from_slice(&1u64.to_le_bytes());
    bad_dims.extend_from_slice(&0u64.to_le_bytes());
    push_gguf_str(&mut bad_dims, "t");
    bad_dims.extend_from_slice(&0u32.to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&bad_dims).is_err());
    let mut bad_ret_arr: Vec<u8> = Vec::new();
    bad_ret_arr.extend_from_slice(GGUF_MAGIC);
    bad_ret_arr.extend_from_slice(&3u32.to_le_bytes());
    bad_ret_arr.extend_from_slice(&0u64.to_le_bytes());
    bad_ret_arr.extend_from_slice(&1u64.to_le_bytes());
    push_gguf_str(&mut bad_ret_arr, "stt.cohere_v2.bad_arr");
    bad_ret_arr.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    bad_ret_arr.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    bad_ret_arr.extend_from_slice(&0u64.to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&bad_ret_arr).is_err());
}

#[test]
fn test_linear_quant_wav_mel_resampler_and_audio_frames() {
    let mut w_data: Vec<u8> = Vec::new();
    let weights: [f32; 20] = [
        1.0, 2.0, 3.0, 4.0, 2.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 2.0, -1.0, 1.0, -1.0, 1.0, 0.5, 0.5,
        0.5, 0.5,
    ];
    for w in weights {
        w_data.extend_from_slice(&w.to_le_bytes());
    }
    let qt: QuantTensor = QuantTensor {
        dims: vec![4, 5],
        quant: GgmlQuantType::F32,
        data: w_data,
    };
    let bias: [f32; 5] = [0.5, -0.5, 1.0, 2.0, 0.0];
    let x: [f32; 20] = [
        1.0, 1.0, 1.0, 1.0, 2.0, 0.0, 1.0, -1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
        1.0, 0.0,
    ];
    let mut y: [f32; 25] = [0.0; 25];
    linear_quant(&qt, Some(&bias), &x, 5, &mut y, 2);
    assert!((y[0] - 10.5).abs() < 1e-5);
    assert!((y[1] - 2.5).abs() < 1e-5);
    assert!((y[2] - 4.0).abs() < 1e-5);
    assert!((y[3] - 2.0).abs() < 1e-5);
    assert!((y[4] - 2.0).abs() < 1e-5);
    assert!((y[5] - 1.5).abs() < 1e-5);
    let in_dim: usize = 16;
    let out_dim: usize = 129;
    let mut pw_data: Vec<u8> = Vec::with_capacity(in_dim * out_dim * 4);
    for r in 0..out_dim {
        for c in 0..in_dim {
            let val: f32 = if c == (r % in_dim) { 1.0 } else { 0.0 };
            pw_data.extend_from_slice(&val.to_le_bytes());
        }
    }
    let pqt: QuantTensor = QuantTensor {
        dims: vec![in_dim, out_dim],
        quant: GgmlQuantType::F32,
        data: pw_data,
    };
    let mut empty_out: [f32; 0] = [];
    linear_quant(&pqt, None, &[], 0, &mut empty_out, 2);
    let x1: Vec<f32> = (0..in_dim).map(|i: usize| (i + 1) as f32).collect();
    let mut y1: Vec<f32> = vec![0.0; out_dim];
    linear_quant(&pqt, None, &x1, 1, &mut y1, 2);
    assert!((y1[0] - 1.0).abs() < 1e-5);
    assert!((y1[128] - 1.0).abs() < 1e-5);
    let seq_len: usize = 5;
    let mut x5: Vec<f32> = Vec::with_capacity(seq_len * in_dim);
    for t in 0..seq_len {
        for c in 0..in_dim {
            x5.push((t + c + 1) as f32);
        }
    }
    let pbias: Vec<f32> = vec![0.5; out_dim];
    let mut y5: Vec<f32> = vec![0.0; seq_len * out_dim];
    linear_quant(&pqt, Some(&pbias), &x5, seq_len, &mut y5, 2);
    assert!((y5[0] - 1.5).abs() < 1e-5);
    assert!((y5[4 * out_dim + 128] - 5.5).abs() < 1e-5);
    let bad_mel_cfg: CohereMelConfig = CohereMelConfig {
        sample_rate: 0,
        num_mels: 4,
        n_fft: 64,
        win_length: 32,
        hop_length: 16,
        pre_emphasis: 0.0,
    };
    assert!(CohereMelFrontend::new(bad_mel_cfg, vec![0.0; 132], &[1.0; 32]).is_err());
    let valid_mel_cfg: CohereMelConfig = CohereMelConfig {
        sample_rate: 16_000,
        num_mels: 2,
        n_fft: 64,
        win_length: 32,
        hop_length: 16,
        pre_emphasis: 0.0,
    };
    let mut fb2: Vec<f32> = vec![0.0; 66];
    fb2[1] = 1.0;
    fb2[35] = 1.0;
    let mel_fe: CohereMelFrontend = CohereMelFrontend::new(valid_mel_cfg, fb2, &[1.0; 32]).unwrap();
    assert!(mel_fe.compute(&[0.0; 10]).is_err());
    let (mel_vals, nf, nv): (Vec<f32>, usize, usize) = mel_fe.compute(&[0.1; 128]).unwrap();
    assert_eq!(nv, 8);
    assert_eq!(nf, 9);
    assert_eq!(mel_vals.len(), 2 * 9);
    let mut pcm16: Vec<u8> = Vec::new();
    for _ in 0..400 {
        pcm16.extend_from_slice(&1000i16.to_le_bytes());
    }
    let wav16: Vec<u8> = build_wav_bytes(1, 1, 16_000, 16, &pcm16);
    let decoded16: Vec<f32> = decode_wav_to_16k_mono_f32(&wav16).unwrap();
    assert_eq!(decoded16.len(), 400);
    assert!((decoded16[0] - (1000.0 / 32_768.0)).abs() < 1e-4);
    let mut wav_with_junk: Vec<u8> = Vec::new();
    wav_with_junk.extend_from_slice(b"RIFF");
    wav_with_junk.extend_from_slice(&100u32.to_le_bytes());
    wav_with_junk.extend_from_slice(b"WAVE");
    wav_with_junk.extend_from_slice(b"JUNK");
    wav_with_junk.extend_from_slice(&3u32.to_le_bytes());
    wav_with_junk.extend_from_slice(&[1, 2, 3, 0]);
    wav_with_junk.extend_from_slice(&wav16[12..]);
    assert_eq!(
        decode_wav_to_16k_mono_f32(&wav_with_junk).unwrap().len(),
        400
    );
    let mut pcm24: Vec<u8> = Vec::new();
    for i in 0..48 {
        if i % 2 == 0 {
            pcm24.extend_from_slice(&[0x00, 0x00, 0x40, 0x00, 0x00, 0x40]);
        } else {
            pcm24.extend_from_slice(&[0x00, 0x00, 0xC0, 0x00, 0x00, 0xC0]);
        }
    }
    let wav24: Vec<u8> = build_wav_bytes(1, 2, 48_000, 24, &pcm24);
    let decoded24: Vec<f32> = decode_wav_to_16k_mono_f32(&wav24).unwrap();
    assert_eq!(decoded24.len(), 16);
    let mut pcm32: Vec<u8> = Vec::new();
    for _ in 0..16 {
        pcm32.extend_from_slice(&(1_073_741_824i32).to_le_bytes());
    }
    let wav32: Vec<u8> = build_wav_bytes(1, 1, 16_000, 32, &pcm32);
    assert_eq!(decode_wav_to_16k_mono_f32(&wav32).unwrap().len(), 16);
    let mut pcmf32: Vec<u8> = Vec::new();
    for _ in 0..16 {
        pcmf32.extend_from_slice(&0.25f32.to_le_bytes());
    }
    let wavf32: Vec<u8> = build_wav_bytes(3, 1, 16_000, 32, &pcmf32);
    assert_eq!(decode_wav_to_16k_mono_f32(&wavf32).unwrap().len(), 16);
    assert!(decode_wav_to_16k_mono_f32(b"BAD_WAV").is_err());
    let zero_ch_wav: Vec<u8> = build_wav_bytes(1, 0, 16_000, 16, &[0u8; 8]);
    assert!(decode_wav_to_16k_mono_f32(&zero_ch_wav).is_err());
    let bad_codec: Vec<u8> = build_wav_bytes(7, 1, 16_000, 8, &[0u8; 16]);
    assert!(decode_wav_to_16k_mono_f32(&bad_codec).is_err());
    assert!(LocalSttModel::resample_mono_linear(&[], 48_000, 16_000).is_empty());
    assert_eq!(
        LocalSttModel::resample_mono_linear(&[0.25, -0.5], 0, 16_000),
        vec![0.25, -0.5]
    );
    assert_eq!(
        LocalSttModel::resample_mono_linear(&[0.25, -0.5], 16_000, 0),
        vec![0.25, -0.5]
    );
    assert_eq!(
        LocalSttModel::resample_mono_linear(&[0.25, -0.5], 16_000, 16_000),
        vec![0.25, -0.5]
    );
    let down: Vec<f32> =
        LocalSttModel::resample_mono_linear(&[0.0, 0.5, 1.0, 0.5, 0.0, -0.5], 48_000, 16_000);
    assert_eq!(down.len(), 2);
    let up: Vec<f32> = LocalSttModel::resample_mono_linear(&[0.0, 1.0], 8_000, 16_000);
    assert_eq!(up.len(), 4);
    assert!((up[1] - 0.5).abs() < 1e-5);
    assert!(LocalSttModel::frames_to_16k_mono_f32(&[]).is_empty());
    let empty_frame: AudioCaptureFrame = AudioCaptureFrame::new(16_000, 1, Vec::new(), 0);
    let stereo_48k: AudioCaptureFrame = AudioCaptureFrame::new(
        48_000,
        2,
        vec![
            16_384, 0, 16_384, 0, 16_384, 0, 16_384, 0, 16_384, 0, 16_384, 0,
        ],
        10,
    );
    let mono_16k: AudioCaptureFrame = AudioCaptureFrame::new(16_000, 1, vec![16_384, -32_768], 20);
    let fallback_frame: AudioCaptureFrame = AudioCaptureFrame::new(0, 0, vec![8_192], 30);
    let converted: Vec<f32> =
        LocalSttModel::frames_to_16k_mono_f32(&[empty_frame, stereo_48k, mono_16k, fallback_frame]);
    assert_eq!(converted.len(), 5);
    assert!((converted[0] - 0.25).abs() < 1e-4);
    assert!((converted[1] - 0.25).abs() < 1e-4);
    assert!((converted[2] - 0.5).abs() < 1e-4);
    assert!((converted[3] + 1.0).abs() < 1e-4);
    assert!((converted[4] - 0.25).abs() < 1e-4);
    assert!(split_audio_chunks_energy(&[], 16_000, 35.0, 5.0, 1600).is_empty());
    assert!(split_audio_chunks_energy(&[0.1; 10], 0, 35.0, 5.0, 1600).is_empty());
    assert_eq!(
        split_audio_chunks_energy(&[0.1; 100], 16_000, 35.0, 5.0, 1600),
        vec![(0, 100)]
    );
    let mut pcm_40s: Vec<f32> = vec![0.2; 16_000 * 40];
    for sample in pcm_40s.iter_mut().take(16_000 * 33).skip(16_000 * 32) {
        *sample = 0.0;
    }
    let spans: Vec<(usize, usize)> = split_audio_chunks_energy(&pcm_40s, 16_000, 35.0, 5.0, 1600);
    assert_eq!(spans.len(), 2);
    assert_eq!(spans[0].0, 0);
    assert_eq!(spans[1].1, pcm_40s.len());
    let tiny_spans: Vec<(usize, usize)> = split_audio_chunks_energy(&[0.1; 20], 10, 1.0, 1.0, 100);
    assert!(tiny_spans.len() >= 2);
}

#[test]
fn test_detokenizer_language_normalization_and_options() {
    let default_opts: LocalSttOptions = LocalSttOptions::default();
    assert_eq!(default_opts.get_language().as_str(), "auto");
    assert_eq!(default_opts.get_style(), SttTranscriptStyle::Clean);
    assert_eq!(SttTranscriptStyle::default(), SttTranscriptStyle::Clean);
    let mut opts: LocalSttOptions =
        LocalSttOptions::new("en-US".to_string(), SttTranscriptStyle::Verbatim);
    assert_eq!(opts.get_language().as_str(), "en-US");
    assert_eq!(opts.get_style(), SttTranscriptStyle::Verbatim);
    let _: &mut LocalSttOptions = opts.set_language("zh-CN".to_string());
    let _: &mut LocalSttOptions = opts.set_style(SttTranscriptStyle::Clean);
    let json: String = to_string(&opts).unwrap();
    let roundtrip: LocalSttOptions = from_str(&json).unwrap();
    assert_eq!(roundtrip, opts);
    let vocab: Vec<String> = vec![
        "<unk>".to_string(),
        "<|endoftext|>".to_string(),
        "\u{2581}Hello".to_string(),
        "\u{2581}world".to_string(),
        "<0xE4>".to_string(),
        "<0xB8>".to_string(),
        "<0xAD>".to_string(),
        "<0x+a>".to_string(),
        "<0x6a>".to_string(),
        "<0xFF>".to_string(),
        "<0xZZ>".to_string(),
        "\u{2581}ok".to_string(),
    ];
    let types: Vec<i32> = vec![2, 3, 1, 1, 6, 6, 6, 6, 6, 6, 1, 1];
    let decoded: String = detokenize_cohere_ids(&[1, 2, 3, 4, 5, 6, 0], &vocab, &types);
    assert_eq!(decoded, "Hello world中");
    let dec_edge: String = detokenize_cohere_ids(&[-1, 99, 7, 8, 9, 10, 11], &vocab, &types);
    assert!(dec_edge.contains('\u{FFFD}'));
    assert!(dec_edge.contains("<0xZZ>"));
    assert!(dec_edge.contains("ok"));
    let langs: Vec<String> = vec![
        "en".to_string(),
        "zh".to_string(),
        "ja".to_string(),
        "ko".to_string(),
        "fr".to_string(),
        "de".to_string(),
        "es".to_string(),
        "pt".to_string(),
        "it".to_string(),
        "nl".to_string(),
        "pl".to_string(),
        "ar".to_string(),
        "vi".to_string(),
        "el".to_string(),
    ];
    assert_eq!(normalize_cohere_language("", &langs), None);
    assert_eq!(normalize_cohere_language("auto", &langs), None);
    assert_eq!(
        normalize_cohere_language("zh-CN", &langs).as_deref(),
        Some("zh")
    );
    assert_eq!(
        normalize_cohere_language("cmn-Hans", &langs).as_deref(),
        Some("zh")
    );
    assert_eq!(
        normalize_cohere_language("yue", &langs).as_deref(),
        Some("zh")
    );
    assert_eq!(
        normalize_cohere_language("eng", &langs).as_deref(),
        Some("en")
    );
    assert_eq!(
        normalize_cohere_language("jpn", &langs).as_deref(),
        Some("ja")
    );
    assert_eq!(
        normalize_cohere_language("kor", &langs).as_deref(),
        Some("ko")
    );
    assert_eq!(
        normalize_cohere_language("deu", &langs).as_deref(),
        Some("de")
    );
    assert_eq!(
        normalize_cohere_language("fra", &langs).as_deref(),
        Some("fr")
    );
    assert_eq!(
        normalize_cohere_language("spa", &langs).as_deref(),
        Some("es")
    );
    assert_eq!(
        normalize_cohere_language("ita", &langs).as_deref(),
        Some("it")
    );
    assert_eq!(
        normalize_cohere_language("por", &langs).as_deref(),
        Some("pt")
    );
    assert_eq!(
        normalize_cohere_language("nld", &langs).as_deref(),
        Some("nl")
    );
    assert_eq!(
        normalize_cohere_language("pol", &langs).as_deref(),
        Some("pl")
    );
    assert_eq!(
        normalize_cohere_language("vie", &langs).as_deref(),
        Some("vi")
    );
    assert_eq!(
        normalize_cohere_language("ara", &langs).as_deref(),
        Some("ar")
    );
    assert_eq!(
        normalize_cohere_language("ell", &langs).as_deref(),
        Some("el")
    );
    assert_eq!(normalize_cohere_language("xx-YY", &langs), None);
    assert!(is_cjk_or_kana_dominant("你好世界"));
    assert!(is_cjk_or_kana_dominant("こんにちは!"));
    assert!(!is_cjk_or_kana_dominant("Hello world 123"));
    assert!(!is_cjk_or_kana_dominant("12345!!!"));
    let mut empty_scores: [f32; 0] = [];
    softmax_inplace(&mut empty_scores);
    assert_eq!(cohere_subsample_stage_len(0, 3, 2), 0);
    assert_eq!(cohere_subsample_stage_len(1, 4, 2), 0);
}

#[test]
fn test_synthetic_tiny_model_forward_pass_wav_and_audio_frames() {
    let gguf_bytes: Vec<u8> = build_synthetic_stt_gguf(3, None, false, 8, None);
    let model: LocalSttModel = LocalSttModel::from_gguf_bytes(&gguf_bytes).unwrap();
    assert_eq!(
        model.supported_languages(),
        &["en".to_string(), "zh".to_string()]
    );
    let opts_auto: LocalSttOptions = LocalSttOptions::default();
    let opts_en_clean: LocalSttOptions =
        LocalSttOptions::new("en-US".to_string(), SttTranscriptStyle::Clean);
    let opts_zh_verb: LocalSttOptions =
        LocalSttOptions::new("zh-CN".to_string(), SttTranscriptStyle::Verbatim);
    assert_eq!(
        model.transcribe_pcm_f32(&[], &opts_en_clean),
        Ok(String::new())
    );
    assert!(
        model
            .transcribe_pcm_f32(&[0.0; 10], &opts_en_clean)
            .is_err()
    );
    let short_pcm: Vec<f32> = (0..1_600)
        .map(|i: usize| ((i as f32) * 0.05).sin() * 0.25)
        .collect();
    let en_out: String = model
        .transcribe_pcm_f32(&short_pcm, &opts_en_clean)
        .unwrap();
    let zh_out: String = model.transcribe_pcm_f32(&short_pcm, &opts_zh_verb).unwrap();
    let auto_out: String = model.transcribe_pcm_f32(&short_pcm, &opts_auto).unwrap();
    assert!(en_out.len() <= 64 && zh_out.len() <= 64 && auto_out.len() <= 64);
    let long_pcm: Vec<f32> = (0..20_000)
        .map(|i: usize| ((i as f32) * 0.03).sin() * 0.2)
        .collect();
    let multi_en: String = model.transcribe_pcm_f32(&long_pcm, &opts_en_clean).unwrap();
    let multi_zh: String = model.transcribe_pcm_f32(&long_pcm, &opts_zh_verb).unwrap();
    let multi_auto: String = model.transcribe_pcm_f32(&long_pcm, &opts_auto).unwrap();
    assert!(multi_en.len() <= 128 && multi_zh.len() <= 128 && multi_auto.len() <= 128);
    let mut pcm16: Vec<u8> = Vec::new();
    for s in short_pcm.iter() {
        pcm16.extend_from_slice(&((s * 16_000.0) as i16).to_le_bytes());
    }
    let wav_bytes: Vec<u8> = build_wav_bytes(1, 1, 16_000, 16, &pcm16);
    assert!(
        model
            .transcribe_wav_bytes(&wav_bytes, &opts_en_clean)
            .is_ok()
    );
    assert!(
        model
            .transcribe_wav_bytes(b"NO_WAV", &opts_en_clean)
            .is_err()
    );
    assert_eq!(
        model.transcribe_audio_frames(&[], &opts_auto),
        Ok(String::new())
    );
    let mut stereo_frames: Vec<AudioCaptureFrame> = Vec::new();
    for fi in 0..5 {
        let mut samples: Vec<i16> = Vec::with_capacity(960 * 2);
        for si in 0..960 {
            let t: usize = fi * 960 + si;
            let val: i16 = (((t as f32) * 0.02).sin() * 8_000.0) as i16;
            samples.push(val);
            samples.push(val);
        }
        stereo_frames.push(AudioCaptureFrame::new(48_000, 2, samples, (fi as u64) * 20));
    }
    let frames_out: String = model
        .transcribe_audio_frames(&stereo_frames, &opts_auto)
        .unwrap();
    assert!(frames_out.len() <= 64);
}

#[test]
fn test_local_stt_unified_cache_lifecycle_and_path_invalidation() {
    let gguf_bytes: Vec<u8> = build_synthetic_stt_gguf(3, None, false, 8, None);
    let opts: LocalSttOptions = LocalSttOptions::default();
    let short_pcm: Vec<f32> = (0..1_600)
        .map(|i: usize| ((i as f32) * 0.05).sin() * 0.25)
        .collect();
    LocalSttModel::clear_cache();
    assert!(!LocalSttModel::is_cached_ready());
    assert_eq!(LocalSttModel::cached_model_id(), None);
    assert!(LocalSttModel::transcribe_cached_pcm(&short_pcm, &opts).is_err());
    assert!(LocalSttModel::load_cached_bytes("bad-id", b"BAD!").is_err());
    assert!(!LocalSttModel::is_cached_ready());
    let loaded_v1: Arc<LocalSttModel> =
        LocalSttModel::load_cached_bytes("tiny-stt-v1", &gguf_bytes).unwrap();
    assert!(LocalSttModel::is_cached_ready());
    assert_eq!(
        LocalSttModel::cached_model_id().as_deref(),
        Some("tiny-stt-v1")
    );
    assert!(LocalSttModel::transcribe_cached_pcm(&short_pcm, &opts).is_ok());
    let loaded_v2: Arc<LocalSttModel> =
        LocalSttModel::load_cached_bytes("tiny-stt-v2", &gguf_bytes).unwrap();
    assert!(!Arc::ptr_eq(&loaded_v1, &loaded_v2));
    assert_eq!(
        LocalSttModel::cached_model_id().as_deref(),
        Some("tiny-stt-v2")
    );
    LocalSttModel::clear_cache();
    assert!(!LocalSttModel::is_cached_ready());
    assert_eq!(LocalSttModel::cached_model_id(), None);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir: PathBuf = make_stt_temp_dir("cache-invalidation");
        let model_path: PathBuf = dir.join("tiny-stt.gguf");
        let wav_path: PathBuf = dir.join("clip.wav");
        fs::write(&model_path, &gguf_bytes).unwrap();
        let mut pcm16: Vec<u8> = Vec::new();
        for s in short_pcm.iter() {
            pcm16.extend_from_slice(&((s * 16_000.0) as i16).to_le_bytes());
        }
        let wav_bytes: Vec<u8> = build_wav_bytes(1, 1, 16_000, 16, &pcm16);
        fs::write(&wav_path, &wav_bytes).unwrap();
        assert!(LocalSttModel::from_gguf_path(&model_path).is_ok());
        assert!(LocalSttModel::from_gguf_path(&dir.join("missing.gguf")).is_err());
        assert!(LocalSttModel::load_cached_path(&dir.join("missing.gguf")).is_err());
        let cached1: Arc<LocalSttModel> = LocalSttModel::load_cached_path(&model_path).unwrap();
        let cached2: Arc<LocalSttModel> = LocalSttModel::load_cached_path(&model_path).unwrap();
        assert!(Arc::ptr_eq(&cached1, &cached2));
        assert!(LocalSttModel::is_cached_ready());
        assert!(LocalSttModel::cached_model_id().is_some());
        assert!(LocalSttModel::transcribe_cached_pcm(&short_pcm, &opts).is_ok());
        assert!(LocalSttModel::transcribe_wav_file(&model_path, &wav_path, &opts).is_ok());
        assert!(
            LocalSttModel::transcribe_wav_file(&model_path, &dir.join("missing.wav"), &opts)
                .is_err()
        );
        let mut padded_gguf: Vec<u8> = gguf_bytes.clone();
        padded_gguf.extend_from_slice(&[0u8; 64]);
        fs::write(&model_path, &padded_gguf).unwrap();
        let cached3: Arc<LocalSttModel> = LocalSttModel::load_cached_path(&model_path).unwrap();
        assert!(!Arc::ptr_eq(&cached1, &cached3));
        thread::sleep(Duration::from_millis(25));
        fs::write(&model_path, &padded_gguf).unwrap();
        let cached4: Arc<LocalSttModel> = LocalSttModel::load_cached_path(&model_path).unwrap();
        assert!(!Arc::ptr_eq(&cached3, &cached4));
        LocalSttModel::clear_cache();
        assert!(!LocalSttModel::is_cached_ready());
        let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    }
}

#[test]
fn f16_to_f32_and_options_cover_subnormals_infinities_nan_and_verbatim() {
    let f16_inputs: Vec<u16> = vec![
        0x0000, 0x8000, 0x0001, 0x03FF, 0x3C00, 0xBC00, 0x7C00, 0xFC00, 0x7E00,
    ];
    let f32_outs: Vec<f32> = f16_inputs
        .iter()
        .map(|bits: &u16| f16_to_f32(*bits))
        .collect();
    assert_eq!(f32_outs[0].to_bits(), 0x0000_0000);
    assert_eq!(f32_outs[1].to_bits(), 0x8000_0000);
    assert!(f32_outs[2] > 0.0 && f32_outs[2] < 1e-6);
    assert!(f32_outs[3] > f32_outs[2] && f32_outs[3] < 1e-4);
    assert!((f32_outs[4] - 1.0).abs() < 1e-6);
    assert!((f32_outs[5] + 1.0).abs() < 1e-6);
    assert!(f32_outs[6].is_infinite() && f32_outs[6].is_sign_positive());
    assert!(f32_outs[7].is_infinite() && f32_outs[7].is_sign_negative());
    assert!(f32_outs[8].is_nan());
    assert!(GgmlQuantType::from_gguf_code(999).is_err());
    let valid_mel_cfg: CohereMelConfig = CohereMelConfig {
        sample_rate: 16_000,
        num_mels: 2,
        n_fft: 64,
        win_length: 32,
        hop_length: 16,
        pre_emphasis: 0.97,
    };
    let good_fb: Vec<f32> = vec![0.0; 2 * 33];
    let good_win: Vec<f32> = vec![1.0; 32];
    let bad_cfgs: Vec<(CohereMelConfig, Vec<f32>, Vec<f32>)> = vec![
        (
            CohereMelConfig {
                sample_rate: 0,
                ..valid_mel_cfg
            },
            good_fb.clone(),
            good_win.clone(),
        ),
        (
            CohereMelConfig {
                n_fft: 0,
                ..valid_mel_cfg
            },
            good_fb.clone(),
            good_win.clone(),
        ),
        (
            CohereMelConfig {
                n_fft: 48,
                ..valid_mel_cfg
            },
            vec![0.0; 2 * 25],
            good_win.clone(),
        ),
        (
            CohereMelConfig {
                win_length: 0,
                ..valid_mel_cfg
            },
            good_fb.clone(),
            Vec::new(),
        ),
        (
            CohereMelConfig {
                win_length: 128,
                ..valid_mel_cfg
            },
            good_fb.clone(),
            vec![1.0; 128],
        ),
        (
            CohereMelConfig {
                hop_length: 0,
                ..valid_mel_cfg
            },
            good_fb.clone(),
            good_win.clone(),
        ),
        (valid_mel_cfg, vec![0.0; 4], good_win.clone()),
        (valid_mel_cfg, good_fb.clone(), vec![1.0; 4]),
    ];
    for (cfg, fb, win) in bad_cfgs.into_iter() {
        assert!(CohereMelFrontend::new(cfg, fb, &win).is_err());
    }
    let mut mixed_fb: Vec<f32> = good_fb;
    mixed_fb[2] = 0.5;
    mixed_fb[5] = 0.25;
    let mel_ok: CohereMelFrontend =
        CohereMelFrontend::new(valid_mel_cfg, mixed_fb, &good_win).unwrap();
    assert_eq!(mel_ok.fb_lo[0], 2);
    assert_eq!(mel_ok.fb_hi[0], 6);
    assert_eq!(mel_ok.fb_lo[1], 0);
    assert_eq!(mel_ok.fb_hi[1], 0);
    let mut opts: LocalSttOptions =
        LocalSttOptions::new("zh".to_string(), SttTranscriptStyle::Verbatim);
    assert_eq!(opts.get_language(), "zh");
    assert_eq!(opts.get_style(), SttTranscriptStyle::Verbatim);
    let _: &mut LocalSttOptions = opts
        .set_language("en".to_string())
        .set_style(SttTranscriptStyle::Clean);
    assert_eq!(opts.get_language(), "en");
    assert_eq!(opts.get_style(), SttTranscriptStyle::Clean);
    let gguf_bytes: Vec<u8> = build_synthetic_stt_gguf(3, None, false, 8, None);
    let model: LocalSttModel = LocalSttModel::from_gguf_bytes(&gguf_bytes).unwrap();
    assert!(model.transcribe_pcm_f32(&[0.0; 4], &opts).is_err());
    let pcm: Vec<f32> = (0..1_600)
        .map(|i: usize| ((i as f32) * 0.07).sin() * 0.3)
        .collect();
    let zh_opts: LocalSttOptions =
        LocalSttOptions::new("zh".to_string(), SttTranscriptStyle::Verbatim);
    assert!(model.transcribe_pcm_f32(&pcm, &zh_opts).is_ok());
    let auto_opts: LocalSttOptions = LocalSttOptions::new(String::new(), SttTranscriptStyle::Clean);
    assert!(model.transcribe_pcm_f32(&pcm, &auto_opts).is_ok());
    assert!(decode_wav_to_16k_mono_f32(b"short").is_err());
    assert!(decode_wav_to_16k_mono_f32(b"NOPE0000WAVE").is_err());
    assert!(decode_wav_to_16k_mono_f32(b"RIFF0000NOPE").is_err());
    let mut wav_no_data: Vec<u8> =
        b"RIFF\x24\x00\x00\x00WAVEfmt \x08\x00\x00\x00\x01\x00\x01\x00\x80\x3e\x00\x00".to_vec();
    assert!(decode_wav_to_16k_mono_f32(&wav_no_data).is_err());
    wav_no_data.extend_from_slice(b"data\x02\x00\x00\x00\x00\x00");
    assert!(decode_wav_to_16k_mono_f32(&wav_no_data).is_err());
    let mut wav_zero_sr: Vec<u8> = b"RIFF\x2c\x00\x00\x00WAVEfmt \x10\x00\x00\x00".to_vec();
    wav_zero_sr.extend_from_slice(&1u16.to_le_bytes());
    wav_zero_sr.extend_from_slice(&1u16.to_le_bytes());
    wav_zero_sr.extend_from_slice(&0u32.to_le_bytes());
    wav_zero_sr.extend_from_slice(&0u32.to_le_bytes());
    wav_zero_sr.extend_from_slice(&2u16.to_le_bytes());
    wav_zero_sr.extend_from_slice(&16u16.to_le_bytes());
    wav_zero_sr.extend_from_slice(b"data\x02\x00\x00\x00\x00\x00");
    assert!(decode_wav_to_16k_mono_f32(&wav_zero_sr).is_err());
    let mut bad_kv_cnt: Vec<u8> = Vec::new();
    bad_kv_cnt.extend_from_slice(GGUF_MAGIC);
    bad_kv_cnt.extend_from_slice(&3u32.to_le_bytes());
    bad_kv_cnt.extend_from_slice(&0u64.to_le_bytes());
    bad_kv_cnt.extend_from_slice(&(GGUF_MAX_KV_COUNT + 1).to_le_bytes());
    assert!(LocalSttModel::from_gguf_bytes(&bad_kv_cnt).is_err());
    let mut align_cases: Vec<Vec<u8>> = Vec::new();
    for (use_u64, align_val, bad_dims) in [
        (false, 0u64, 0u32),
        (false, 64u64, 5u32),
        (true, 0u64, 0u32),
        (true, 64u64, 5u32),
    ] {
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(GGUF_MAGIC);
        buf.extend_from_slice(&3u32.to_le_bytes());
        buf.extend_from_slice(&1u64.to_le_bytes());
        buf.extend_from_slice(&1u64.to_le_bytes());
        if use_u64 {
            push_kv_u64(&mut buf, GGUF_KEY_GENERAL_ALIGNMENT, align_val);
        } else {
            push_kv_u32(&mut buf, GGUF_KEY_GENERAL_ALIGNMENT, align_val as u32);
        }
        push_gguf_str(&mut buf, "bad_tensor");
        buf.extend_from_slice(&bad_dims.to_le_bytes());
        align_cases.push(buf);
    }
    for bad_buf in align_cases.iter() {
        assert!(LocalSttModel::from_gguf_bytes(bad_buf).is_err());
    }
    clear_cached_stt_models();
    assert!(get_cached_stt_model().is_none());
    assert!(get_cached_stt_model_id().is_none());
    let arc_model: Arc<LocalSttModel> = Arc::new(model);
    set_cached_bytes_stt_model("synth-v1".to_string(), Arc::clone(&arc_model));
    assert!(get_cached_stt_model().is_some());
    assert_eq!(get_cached_stt_model_id().as_deref(), Some("synth-v1"));
    clear_cached_stt_models();
    assert!(get_cached_stt_model().is_none());
}
