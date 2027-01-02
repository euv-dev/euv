use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn push_leb_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn push_leb_i32(out: &mut Vec<u8>, mut value: i32) {
    loop {
        let byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn push_leb_i64(out: &mut Vec<u8>, mut value: i64) {
    loop {
        let byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn push_wasm_str(out: &mut Vec<u8>, text: &str) {
    push_leb_u32(out, text.len() as u32);
    out.extend_from_slice(text.as_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn push_wasm_section(module: &mut Vec<u8>, section_id: u8, payload: &[u8]) {
    module.push(section_id);
    push_leb_u32(module, payload.len() as u32);
    module.extend_from_slice(payload);
}

#[cfg(not(target_arch = "wasm32"))]
fn push_func_type(out: &mut Vec<u8>, params: &[u8], results: &[u8]) {
    out.push(0x60);
    push_leb_u32(out, params.len() as u32);
    out.extend_from_slice(params);
    push_leb_u32(out, results.len() as u32);
    out.extend_from_slice(results);
}

#[cfg(not(target_arch = "wasm32"))]
fn push_data_segment(out: &mut Vec<u8>, offset: i32, bytes: &[u8]) {
    out.push(0x00);
    out.push(0x41);
    push_leb_i32(out, offset);
    out.push(0x0b);
    push_leb_u32(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

#[cfg(not(target_arch = "wasm32"))]
fn build_guest_wasm_module(spec: &WasmGuestSpec) -> Vec<u8> {
    let mut style_bytes: Vec<u8> = Vec::new();
    let _: Result<(), GuestAbiError> =
        DisplayListWireCodec::encode_text_style(&TextStyle::default(), &mut style_bytes);
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];

    let mut type_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut type_sec, 13);
    push_func_type(&mut type_sec, &[], &[0x7f]);
    push_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    push_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    push_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    push_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    push_func_type(&mut type_sec, &[], &[]);
    push_func_type(&mut type_sec, &[], &[0x7e]);
    push_func_type(
        &mut type_sec,
        &[0x7f, 0x7f, 0x7f, 0x7f, 0x7d, 0x7f, 0x7f],
        &[0x7f],
    );
    push_func_type(&mut type_sec, &[0x7f], &[]);
    push_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7d], &[]);
    push_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7e]);
    push_func_type(&mut type_sec, &[0x7e], &[]);
    push_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f, 0x7f], &[0x7e]);
    push_wasm_section(&mut module, 1, &type_sec);

    let need_imports: bool = spec.exercise_host_imports || spec.exercise_invalid_host_imports;
    let base_fn_idx: u32 = if need_imports {
        let imports: [(&str, u32); 23] = [
            (GUEST_IMPORT_NOW_UNIX_MS, 6),
            (GUEST_IMPORT_NOW_MONOTONIC_NS, 6),
            (GUEST_IMPORT_RANDOM_FILL, 1),
            (GUEST_IMPORT_LOG, 2),
            (GUEST_IMPORT_MEASURE_TEXT, 7),
            (GUEST_IMPORT_SET_CURSOR, 8),
            (GUEST_IMPORT_SET_IME_RECT, 9),
            (GUEST_IMPORT_PUSH_WINDOW_COMMAND, 1),
            (GUEST_IMPORT_REQUEST_FRAME_WAKEUP, 5),
            (GUEST_IMPORT_HTTP_START, 10),
            (GUEST_IMPORT_HTTP_CANCEL, 11),
            (GUEST_IMPORT_STORAGE_OP, 10),
            (GUEST_IMPORT_FS_OP, 10),
            (GUEST_IMPORT_EXEC_START, 10),
            (GUEST_IMPORT_EXEC_CANCEL, 11),
            (GUEST_IMPORT_AUDIO_OP, 10),
            (GUEST_IMPORT_CLIPBOARD_WRITE, 1),
            (GUEST_IMPORT_CLIPBOARD_READ, 6),
            (GUEST_IMPORT_OPEN_EXTERNAL_URL, 1),
            (GUEST_IMPORT_NOTIFY, 1),
            (GUEST_IMPORT_HAPTIC, 8),
            (GUEST_IMPORT_REGISTER_IMAGE, 12),
            (GUEST_IMPORT_RELEASE_IMAGE, 11),
        ];
        let mut imp_sec: Vec<u8> = Vec::new();
        push_leb_u32(&mut imp_sec, imports.len() as u32);
        for (name, ty_idx) in imports {
            push_wasm_str(&mut imp_sec, GUEST_HOST_IMPORT_MODULE);
            push_wasm_str(&mut imp_sec, name);
            imp_sec.push(0x00);
            push_leb_u32(&mut imp_sec, ty_idx);
        }
        push_wasm_section(&mut module, 2, &imp_sec);
        23
    } else {
        0
    };

    let func_types: [u32; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut fn_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut fn_sec, func_types.len() as u32);
    for ty in func_types {
        push_leb_u32(&mut fn_sec, ty);
    }
    push_wasm_section(&mut module, 3, &fn_sec);

    let mem_sec: [u8; 3] = [0x01, 0x00, 0x02];
    push_wasm_section(&mut module, 5, &mem_sec);

    let mut glob_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut glob_sec, 2);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    push_leb_i32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41, 0x00, 0x0b]);
    push_wasm_section(&mut module, 6, &glob_sec);

    let mut exports: Vec<(&str, u8, u32)> = vec![
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, base_fn_idx),
        (GUEST_EXPORT_ALLOC, 0x00, base_fn_idx + 1),
        (GUEST_EXPORT_DEALLOC, 0x00, base_fn_idx + 2),
        (GUEST_EXPORT_INIT, 0x00, base_fn_idx + 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, base_fn_idx + 4),
        (GUEST_EXPORT_TICK, 0x00, base_fn_idx + 5),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, base_fn_idx + 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, base_fn_idx + 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, base_fn_idx + 9),
    ];
    if !spec.omit_render_export {
        exports.push((GUEST_EXPORT_RENDER, 0x00, base_fn_idx + 6));
    }
    let mut exp_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        push_wasm_str(&mut exp_sec, name);
        exp_sec.push(kind);
        push_leb_u32(&mut exp_sec, idx);
    }
    push_wasm_section(&mut module, 7, &exp_sec);

    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);

    let mut b_abi: Vec<u8> = vec![0x00, 0x41];
    push_leb_i32(&mut b_abi, spec.abi_version as i32);
    b_abi.push(0x0b);
    bodies.push(b_abi);

    let mut b_alloc: Vec<u8> = vec![0x01, 0x01, 0x7f];
    b_alloc.extend_from_slice(&[
        0x23, 0x00, 0x22, 0x02, 0x20, 0x00, 0x41, 0x07, 0x6a, 0x41, 0x78, 0x71, 0x6a, 0x24, 0x00,
        0x20, 0x02, 0x0b,
    ]);
    bodies.push(b_alloc);

    bodies.push(vec![0x00, 0x01, 0x0b]);

    let mut b_init: Vec<u8> = vec![0x00];
    if spec.trap_in_init {
        b_init.push(0x00);
    } else {
        if spec.exercise_host_imports {
            b_init.extend_from_slice(&[0x10, 0x00, 0x1a]);
            b_init.extend_from_slice(&[0x10, 0x01, 0x1a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2200);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 16);
            b_init.extend_from_slice(&[0x10, 0x02, 0x1a]);
            b_init.extend_from_slice(&[0x41, 0x02, 0x41]);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x03]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x41]);
            push_leb_i32(&mut b_init, 0x2060);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, style_bytes.len() as i32);
            b_init.push(0x43);
            b_init.extend_from_slice(&400.0_f32.to_le_bytes());
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2220);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2224);
            b_init.extend_from_slice(&[0x10, 0x04, 0x1a]);
            b_init.extend_from_slice(&[0x41, 0x05, 0x10, 0x05]);
            b_init.push(0x43);
            b_init.extend_from_slice(&10.0_f32.to_le_bytes());
            b_init.push(0x43);
            b_init.extend_from_slice(&20.0_f32.to_le_bytes());
            b_init.push(0x43);
            b_init.extend_from_slice(&120.0_f32.to_le_bytes());
            b_init.push(0x43);
            b_init.extend_from_slice(&32.0_f32.to_le_bytes());
            b_init.extend_from_slice(&[0x10, 0x06]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x07, 0x1a]);
            b_init.extend_from_slice(&[0x10, 0x08]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x09, 0x10, 0x0a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x0b, 0x1a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x0c, 0x1a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x0d, 0x10, 0x0e]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x0f, 0x1a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x10, 0x1a]);
            b_init.extend_from_slice(&[0x10, 0x11, 0x1a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2020);
            b_init.extend_from_slice(&[0x41, 0x13, 0x10, 0x12, 0x1a]);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x2000);
            b_init.extend_from_slice(&[0x41, 0x0c, 0x10, 0x13, 0x1a]);
            b_init.extend_from_slice(&[0x41, 0x03, 0x10, 0x14]);
            b_init.extend_from_slice(&[0x41, 0x02, 0x41, 0x02, 0x41]);
            push_leb_i32(&mut b_init, 0x2100);
            b_init.extend_from_slice(&[0x41, 0x10, 0x10, 0x15, 0x10, 0x16]);
        }
        if spec.exercise_invalid_host_imports {
            let oob: i32 = 0x0010_0000;
            b_init.push(0x41);
            push_leb_i32(&mut b_init, oob);
            b_init.extend_from_slice(&[0x41, 0x10, 0x10, 0x02, 0x1a]);
            b_init.extend_from_slice(&[0x41, 0x01, 0x41]);
            push_leb_i32(&mut b_init, oob);
            b_init.extend_from_slice(&[0x41, 0x10, 0x10, 0x03]);
            b_init.extend_from_slice(&[0x41, 0x01, 0x41]);
            push_leb_i32(&mut b_init, 0x2080);
            b_init.extend_from_slice(&[0x41, 0x04, 0x10, 0x03]);
            let mt_cases: [(i32, i32, i32, i32, i32, i32); 6] = [
                (oob, 4, 0x2060, style_bytes.len() as i32, 0x2220, 0x2224),
                (0x2000, 12, oob, 4, 0x2220, 0x2224),
                (0x2000, 12, 0x2060, style_bytes.len() as i32, oob, 0x2224),
                (0x2000, 12, 0x2060, style_bytes.len() as i32, 0x2220, oob),
                (0x2080, 4, 0x2060, style_bytes.len() as i32, 0x2220, 0x2224),
                (0x2000, 12, 0x2090, 4, 0x2220, 0x2224),
            ];
            for (tp, tl, sp, sl, wp, hp) in mt_cases {
                b_init.push(0x41);
                push_leb_i32(&mut b_init, tp);
                b_init.push(0x41);
                push_leb_i32(&mut b_init, tl);
                b_init.push(0x41);
                push_leb_i32(&mut b_init, sp);
                b_init.push(0x41);
                push_leb_i32(&mut b_init, sl);
                b_init.push(0x43);
                b_init.extend_from_slice(&200.0_f32.to_le_bytes());
                b_init.push(0x41);
                push_leb_i32(&mut b_init, wp);
                b_init.push(0x41);
                push_leb_i32(&mut b_init, hp);
                b_init.extend_from_slice(&[0x10, 0x04, 0x1a]);
            }
            b_init.push(0x43);
            b_init.extend_from_slice(&f32::NAN.to_le_bytes());
            b_init.push(0x43);
            b_init.extend_from_slice(&0.0_f32.to_le_bytes());
            b_init.push(0x43);
            b_init.extend_from_slice(&10.0_f32.to_le_bytes());
            b_init.push(0x43);
            b_init.extend_from_slice(&10.0_f32.to_le_bytes());
            b_init.extend_from_slice(&[0x10, 0x06]);
            for op in [0x07_u8, 0x09, 0x0b, 0x0c, 0x0d, 0x0f, 0x10, 0x12, 0x13] {
                b_init.push(0x41);
                push_leb_i32(&mut b_init, oob);
                b_init.extend_from_slice(&[0x41, 0x10, 0x10, op, 0x1a]);
            }
            for op in [0x10_u8, 0x12] {
                b_init.push(0x41);
                push_leb_i32(&mut b_init, 0x2080);
                b_init.extend_from_slice(&[0x41, 0x04, 0x10, op, 0x1a]);
            }
            b_init.extend_from_slice(&[0x41, 0x01, 0x41, 0x01, 0x41]);
            push_leb_i32(&mut b_init, 0x2100);
            b_init.push(0x41);
            push_leb_i32(&mut b_init, 0x0500_0000);
            b_init.extend_from_slice(&[0x10, 0x15, 0x1a]);
            b_init.extend_from_slice(&[0x41, 0x01, 0x41, 0x01, 0x41]);
            push_leb_i32(&mut b_init, oob);
            b_init.extend_from_slice(&[0x41, 0x04, 0x10, 0x15, 0x1a]);
        }
        b_init.push(0x41);
        push_leb_i32(&mut b_init, spec.init_code as i32);
    }
    b_init.push(0x0b);
    bodies.push(b_init);

    let mut b_event: Vec<u8> = vec![0x00];
    if spec.trap_in_event {
        b_event.push(0x00);
    } else {
        b_event.extend_from_slice(&[0x23, 0x01, 0x41, 0x01, 0x6a, 0x24, 0x01, 0x23, 0x01]);
    }
    b_event.push(0x0b);
    bodies.push(b_event);

    let mut b_tick: Vec<u8> = vec![0x00];
    if spec.trap_in_tick {
        b_tick.push(0x00);
    } else if spec.loop_in_tick {
        b_tick.extend_from_slice(&[0x03, 0x40, 0x0c, 0x00, 0x0b, 0x42, 0x00]);
    } else {
        b_tick.push(0x42);
        push_leb_i64(&mut b_tick, spec.tick_outcome_packed as i64);
    }
    b_tick.push(0x0b);
    bodies.push(b_tick);

    let mut b_render: Vec<u8> = vec![0x00];
    if spec.trap_in_render {
        b_render.push(0x00);
    } else if spec.loop_in_render {
        b_render.extend_from_slice(&[0x03, 0x40, 0x0c, 0x00, 0x0b, 0x41, 0x00]);
    } else if spec.render_status != GUEST_RENDER_STATUS_OK {
        b_render.push(0x41);
        push_leb_i32(&mut b_render, spec.render_status as i32);
    } else {
        let ptr_val: i32 = if spec.render_out_oob {
            1_000_000
        } else {
            0x0400
        };
        let len_val: i32 = spec.render_wire.len() as i32;
        b_render.extend_from_slice(&[0x20, 0x03, 0x41]);
        push_leb_i32(&mut b_render, ptr_val);
        b_render.extend_from_slice(&[0x36, 0x02, 0x00]);
        b_render.extend_from_slice(&[0x20, 0x04, 0x41]);
        push_leb_i32(&mut b_render, len_val);
        b_render.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00]);
    }
    b_render.push(0x0b);
    bodies.push(b_render);

    let mut b_snap: Vec<u8> = vec![0x00];
    if spec.trap_in_snapshot {
        b_snap.push(0x00);
    } else {
        b_snap.extend_from_slice(&[0x20, 0x00, 0x41]);
        push_leb_i32(&mut b_snap, 0x1000);
        b_snap.extend_from_slice(&[0x36, 0x02, 0x00]);
        b_snap.extend_from_slice(&[0x20, 0x01, 0x41]);
        push_leb_i32(&mut b_snap, spec.snapshot_wire.len() as i32);
        b_snap.extend_from_slice(&[0x36, 0x02, 0x00, 0x41]);
        push_leb_i32(&mut b_snap, spec.snapshot_code as i32);
    }
    b_snap.push(0x0b);
    bodies.push(b_snap);

    let mut b_restore: Vec<u8> = vec![0x00];
    if spec.trap_in_restore {
        b_restore.push(0x00);
    } else {
        b_restore.extend_from_slice(&[0x20, 0x01, 0x41, 0x00, 0x47, 0x04, 0x40, 0x23, 0x01, 0x41]);
        push_leb_i32(&mut b_restore, 100);
        b_restore.extend_from_slice(&[0x6a, 0x24, 0x01, 0x0b, 0x41]);
        push_leb_i32(&mut b_restore, spec.restore_code as i32);
    }
    b_restore.push(0x0b);
    bodies.push(b_restore);

    bodies.push(vec![0x00, 0x01, 0x0b]);

    let mut code_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut code_sec, bodies.len() as u32);
    for body in &bodies {
        push_leb_u32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(body);
    }
    push_wasm_section(&mut module, 10, &code_sec);

    let mut data_sec: Vec<u8> = Vec::new();
    let seg_count: u32 = if need_imports { 8 } else { 2 };
    push_leb_u32(&mut data_sec, seg_count);
    push_data_segment(&mut data_sec, 0x0400, &spec.render_wire);
    push_data_segment(&mut data_sec, 0x1000, &spec.snapshot_wire);
    if need_imports {
        push_data_segment(&mut data_sec, 0x2000, b"hello-guest!");
        push_data_segment(&mut data_sec, 0x2020, b"https://euv.dev/doc");
        push_data_segment(&mut data_sec, 0x2060, &style_bytes);
        push_data_segment(&mut data_sec, 0x2080, &[0xff, 0xfe, 0xff, 0xfe]);
        push_data_segment(&mut data_sec, 0x2090, &[9, 0, 0, 0]);
        let rgba: [u8; 16] = [
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        push_data_segment(&mut data_sec, 0x2100, &rgba);
    }
    push_wasm_section(&mut module, 11, &data_sec);

    if spec.extra_padding > 0 {
        let mut custom_sec: Vec<u8> = Vec::with_capacity(16 + spec.extra_padding);
        push_wasm_str(&mut custom_sec, "pad");
        custom_sec.resize(custom_sec.len() + spec.extra_padding, 0xaa);
        push_wasm_section(&mut module, 0, &custom_sec);
    }

    module
}

fn sample_host_init(app_version: &str) -> GuestHostInit {
    let mut init: GuestHostInit = GuestHostInit::default();
    init.set_viewport_width(1280.0)
        .set_viewport_height(720.0)
        .set_scale_factor(2.0)
        .set_safe_area([44.0, 0.0, 34.0, 0.0])
        .set_dark_mode(true)
        .set_platform_name("macos".to_string())
        .set_locale("en-US".to_string())
        .set_app_version(app_version.to_string())
        .set_host_version("0.74.0".to_string())
        .set_unix_time_ms(1_735_000_000_000)
        .set_capabilities(vec!["http".to_string(), "fs".to_string()]);
    init
}

#[cfg(not(target_arch = "wasm32"))]
fn make_temp_persistence_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let seq: u64 = COUNTER.fetch_add(1, Ordering::Relaxed);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |dur: Duration| dur.as_nanos());
    let dir: PathBuf = env::temp_dir().join(format!("euv_guest_hot_swap_{tag}_{stamp}_{seq}"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn display_list_wire_codec_roundtrips_all_17_draw_commands_and_handles() {
    let mut list: DisplayList = DisplayList::default();
    list.reset(Size::new(800.0, 600.0), 2.0);
    list.set_direct_gpu_scene_enabled(true);

    let mut style: TextStyle = TextStyle::default();
    style
        .set_family(FontFamily::Monospace)
        .set_font_size(18.0)
        .set_weight(FontWeight::SemiBold)
        .set_line_height(1.5)
        .set_letter_spacing(0.5)
        .set_align(TextAlign::Center)
        .set_overflow(TextOverflow::Ellipsis)
        .set_color(Color::new(240, 244, 248, 255))
        .set_italic(true)
        .set_underline(true)
        .set_strikethrough(true)
        .set_text_select(Some(TextSelectMode::SelectAndCopy))
        .set_selection_color(Some(Color::new(50, 120, 250, 128)));

    let inline_img: ImageBuffer = ImageBuffer::new(2, 2, vec![10u8; 16]);
    let handle_img: ImageBuffer = ImageBuffer::new(1, 2, vec![200u8; 8]);
    let sprite_img: ImageBuffer = ImageBuffer::new(2, 1, vec![77u8; 8]);
    let shared_pixels: Arc<Vec<u8>> = Arc::new(vec![99u8; 16]);

    list.push(DrawCommand::Clear(Color::new(12, 14, 18, 255)));
    list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 20.0, 200.0, 80.0),
        color: Color::new(30, 40, 50, 255),
        radius: CornerRadius::new(4.0, 6.0, 8.0, 10.0),
        border: Border::new(2.0, Color::new(255, 255, 255, 180)),
    });
    list.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(20.0, 30.0, 150.0, 60.0),
        gradient: LinearGradient::new(45.0, Color::new(255, 0, 0, 255), Color::new(0, 0, 255, 255)),
        radius: CornerRadius::new(8.0, 8.0, 8.0, 8.0),
    });
    list.push(DrawCommand::BoxShadow {
        rect: Rect::new(25.0, 35.0, 120.0, 50.0),
        radius: CornerRadius::new(6.0, 6.0, 6.0, 6.0),
        shadow: Shadow::new(2.0, 4.0, 12.0, 1.0, Color::new(0, 0, 0, 96)),
    });
    list.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 400.0, 100.0),
        radius: CornerRadius::new(12.0, 12.0, 0.0, 0.0),
        blur_radius: 16.0,
    });
    list.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 800.0, 600.0)));
    list.push(DrawCommand::PushRoundedClip {
        rect: Rect::new(4.0, 4.0, 792.0, 592.0),
        radius: CornerRadius::new(8.0, 8.0, 8.0, 8.0),
    });
    list.push(DrawCommand::TextRun {
        rect: Rect::new(30.0, 40.0, 300.0, 40.0),
        text: "Hello WASM Hot-Swap!".to_string(),
        style,
    });
    list.push(DrawCommand::TextCaret {
        text_rect: Rect::new(30.0, 90.0, 300.0, 24.0),
        content_rect: Rect::new(28.0, 88.0, 304.0, 28.0),
        text: "abc".to_string(),
        style: TextStyle::default(),
        caret_height: 18.0,
        color: Color::new(255, 255, 255, 255),
        multiline: true,
    });
    list.push(DrawCommand::Image {
        rect: Rect::new(10.0, 120.0, 64.0, 64.0),
        buffer: inline_img.clone(),
        radius: CornerRadius::new(4.0, 4.0, 4.0, 4.0),
        opacity: 0.9,
    });
    list.push(DrawCommand::SharedImage {
        rect: Rect::new(80.0, 120.0, 64.0, 64.0),
        width: 2,
        height: 2,
        pixels: shared_pixels,
        radius: CornerRadius::new(0.0, 0.0, 0.0, 0.0),
        opacity: 0.75,
    });
    list.push(DrawCommand::Line {
        from: Point::new(1.0, 2.0),
        to: Point::new(100.0, 200.0),
        color: Color::new(0, 255, 128, 255),
        width: 3.0,
    });
    list.push(DrawCommand::Circle {
        center: Point::new(50.0, 60.0),
        radius: 25.0,
        color: Color::new(255, 128, 0, 255),
    });
    list.push(DrawCommand::Triangle {
        p0: Point::new(0.0, 0.0),
        p1: Point::new(10.0, 0.0),
        p2: Point::new(5.0, 10.0),
        color: Color::new(200, 100, 255, 255),
    });
    list.push(DrawCommand::SpriteRegion {
        rect: Rect::new(160.0, 120.0, 32.0, 32.0),
        buffer: sprite_img.clone(),
        src_rect: Rect::new(0.0, 0.0, 2.0, 1.0),
        tint: Color::new(255, 255, 255, 255),
    });
    list.push(DrawCommand::ExternalSurface {
        rect: Rect::new(200.0, 120.0, 320.0, 180.0),
        radius: CornerRadius::new(10.0, 10.0, 10.0, 10.0),
    });
    list.push(DrawCommand::PopClip);
    list.push(DrawCommand::PopClip);
    list.set_portal_split_index(12);

    let mut encoded: Vec<u8> = Vec::new();
    let enc_res: Result<(), GuestAbiError> = DisplayListWireCodec::encode(&list, &mut encoded);
    assert!(enc_res.is_ok());

    let mut decoded: DisplayList = DisplayList::default();
    let dec_res: Result<(), GuestAbiError> =
        DisplayListWireCodec::decode_into(&encoded, &mut decoded);
    assert!(dec_res.is_ok());
    assert_eq!(decoded.get_viewport(), list.get_viewport());
    assert_eq!(decoded.get_scale_factor(), list.get_scale_factor());
    assert_eq!(decoded.get_portal_split_index(), 12);
    assert!(decoded.get_direct_gpu_scene_enabled());
    assert_eq!(decoded.get_commands(), list.get_commands());

    let mut style_wire: Vec<u8> = Vec::new();
    assert!(DisplayListWireCodec::encode_text_style(&style, &mut style_wire).is_ok());
    let decoded_style: Result<TextStyle, GuestAbiError> =
        DisplayListWireCodec::decode_text_style(&style_wire);
    assert_eq!(decoded_style, Ok(style));

    let mut handle_list: DisplayList = DisplayList::default();
    handle_list.reset(Size::new(100.0, 100.0), 1.0);
    handle_list.push(DrawCommand::Image {
        rect: Rect::new(0.0, 0.0, 10.0, 20.0),
        buffer: handle_img.clone(),
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    let mut handle_wire: Vec<u8> = Vec::new();
    let handle_enc: Result<(), GuestAbiError> = DisplayListWireCodec::encode_with_handle_lookup(
        &handle_list,
        &mut handle_wire,
        |buf: &ImageBuffer| {
            if buf.get_id() == handle_img.get_id() {
                Some(999)
            } else {
                None
            }
        },
    );
    assert!(handle_enc.is_ok());

    let mut missing_target: DisplayList = DisplayList::default();
    assert_eq!(
        DisplayListWireCodec::decode_into(&handle_wire, &mut missing_target),
        Err(GuestAbiError::UnresolvedImageHandle(999))
    );

    let mut resolved_target: DisplayList = DisplayList::default();
    let resolved_res: Result<(), GuestAbiError> = DisplayListWireCodec::decode_into_with_resolver(
        &handle_wire,
        &mut resolved_target,
        |id: u64| {
            if id == 999 {
                Some(handle_img.clone())
            } else {
                None
            }
        },
    );
    assert!(resolved_res.is_ok());
    assert_eq!(resolved_target.get_commands(), handle_list.get_commands());
}

#[test]
fn display_list_wire_codec_rejects_malformed_and_preserves_target() {
    let mut valid_list: DisplayList = DisplayList::default();
    valid_list.reset(Size::new(64.0, 64.0), 1.0);
    valid_list.push(DrawCommand::Clear(Color::new(1, 2, 3, 255)));

    let mut wire: Vec<u8> = Vec::new();
    assert!(DisplayListWireCodec::encode(&valid_list, &mut wire).is_ok());

    let mut target: DisplayList = valid_list.clone();

    let mut bad_magic: Vec<u8> = wire.clone();
    bad_magic[0] = b'X';
    assert_eq!(
        DisplayListWireCodec::decode_into(&bad_magic, &mut target),
        Err(GuestAbiError::InvalidMagic)
    );
    assert_eq!(target.get_commands(), valid_list.get_commands());

    let mut bad_ver: Vec<u8> = wire.clone();
    bad_ver[4] = 99;
    assert_eq!(
        DisplayListWireCodec::decode_into(&bad_ver, &mut target),
        Err(GuestAbiError::UnsupportedVersion(99))
    );

    let mut trailing: Vec<u8> = wire.clone();
    trailing.push(0x42);
    assert_eq!(
        DisplayListWireCodec::decode_into(&trailing, &mut target),
        Err(GuestAbiError::TrailingBytes(1))
    );

    assert_eq!(
        DisplayListWireCodec::decode_into(&wire[..wire.len() - 2], &mut target),
        Err(GuestAbiError::UnexpectedEof)
    );

    let mut unclosed: DisplayList = DisplayList::default();
    unclosed.reset(Size::new(64.0, 64.0), 1.0);
    unclosed.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)));
    let mut unclosed_wire: Vec<u8> = Vec::new();
    assert!(DisplayListWireCodec::encode(&unclosed, &mut unclosed_wire).is_ok());
    assert_eq!(
        DisplayListWireCodec::decode_into(&unclosed_wire, &mut target),
        Err(GuestAbiError::UnbalancedClipStack(1))
    );

    let mut underflow: DisplayList = DisplayList::default();
    underflow.reset(Size::new(64.0, 64.0), 1.0);
    underflow.push(DrawCommand::PopClip);
    let mut underflow_wire: Vec<u8> = Vec::new();
    assert!(DisplayListWireCodec::encode(&underflow, &mut underflow_wire).is_ok());
    assert_eq!(
        DisplayListWireCodec::decode_into(&underflow_wire, &mut target),
        Err(GuestAbiError::UnbalancedClipStack(-1))
    );

    let mut nan_list: DisplayList = DisplayList::default();
    nan_list.reset(Size::new(64.0, 64.0), 1.0);
    nan_list.push(DrawCommand::Circle {
        center: Point::new(f32::NAN, 1.0),
        radius: 5.0,
        color: Color::new(255, 0, 0, 255),
    });
    let mut nan_wire: Vec<u8> = Vec::new();
    assert_eq!(
        DisplayListWireCodec::encode(&nan_list, &mut nan_wire),
        Err(GuestAbiError::NonFiniteFloat("circle_center"))
    );

    let mut bad_img_list: DisplayList = DisplayList::default();
    bad_img_list.reset(Size::new(64.0, 64.0), 1.0);
    bad_img_list.push(DrawCommand::SharedImage {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        width: 4,
        height: 4,
        pixels: Arc::new(vec![0u8; 3]),
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    let mut bad_img_wire: Vec<u8> = Vec::new();
    assert_eq!(
        DisplayListWireCodec::encode(&bad_img_list, &mut bad_img_wire),
        Err(GuestAbiError::ImageDimensionMismatch {
            width: 4,
            height: 4,
            byte_len: 3,
        })
    );
}

#[test]
fn guest_host_event_codec_roundtrips_all_window_system_and_async_variants() {
    let win: WindowId = WindowId::new(7);
    let mods: Modifiers = Modifiers::new(true, false, true, true);
    let pe: PointerEvent = PointerEvent::new(
        11,
        PointerDevice::Stylus,
        Point::new(123.5, 456.25),
        PointerButton::Secondary,
        0.75,
        mods,
    );
    let ke: KeyEvent = KeyEvent::new(KeyCode::Character('é'), mods, true);
    let mut query: HashMap<String, String> = HashMap::new();
    query.insert("tab".to_string(), "chat".to_string());
    query.insert("id".to_string(), "42".to_string());
    let deep_link: DeepLinkEvent = DeepLinkEvent::new(
        "euv://open/room?id=42&tab=chat".to_string(),
        "euv".to_string(),
        "open".to_string(),
        "/room".to_string(),
        query,
    );
    let mut motion: DeviceMotionSample = DeviceMotionSample::default();
    motion
        .set_gravity_x(0.1)
        .set_gravity_y(9.7)
        .set_gravity_z(-0.2)
        .set_linear_accel_x(0.3)
        .set_linear_accel_y(0.4)
        .set_linear_accel_z(0.5)
        .set_gyro_x(0.01)
        .set_gyro_y(0.02)
        .set_gyro_z(0.03)
        .set_pitch_rad(0.25)
        .set_roll_rad(-0.15)
        .set_yaw_rad(1.2)
        .set_timestamp_ns(999_888)
        .set_sensor_active(true);

    let events: Vec<GuestHostEvent> = vec![
        GuestHostEvent::Window(WindowEvent::Resized(win, 1440, 900, 2.0)),
        GuestHostEvent::Window(WindowEvent::SafeAreaChanged(
            win,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        )),
        GuestHostEvent::Window(WindowEvent::ThemeChanged(win, ThemeMode::Dark)),
        GuestHostEvent::Window(WindowEvent::Focused(win, true)),
        GuestHostEvent::Window(WindowEvent::CloseRequested(win)),
        GuestHostEvent::Window(WindowEvent::PointerDown(win, pe)),
        GuestHostEvent::Window(WindowEvent::PointerMove(win, pe)),
        GuestHostEvent::Window(WindowEvent::PointerUp(win, pe)),
        GuestHostEvent::Window(WindowEvent::PointerLeave(win)),
        GuestHostEvent::Window(WindowEvent::PointerCancel(win, 11)),
        GuestHostEvent::Window(WindowEvent::Scroll(win, Point::new(-12.0, 24.0))),
        GuestHostEvent::Window(WindowEvent::KeyDown(win, ke)),
        GuestHostEvent::Window(WindowEvent::KeyUp(
            win,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        )),
        GuestHostEvent::Window(WindowEvent::TextInput(win, "你好".to_string())),
        GuestHostEvent::Window(WindowEvent::Ime(win, ImeEvent::Enabled)),
        GuestHostEvent::Window(WindowEvent::Ime(
            win,
            ImeEvent::Preedit("nihao".to_string(), Some((1, 4))),
        )),
        GuestHostEvent::Window(WindowEvent::Ime(
            win,
            ImeEvent::Preedit("ni".to_string(), None),
        )),
        GuestHostEvent::Window(WindowEvent::Ime(win, ImeEvent::Commit("你好".to_string()))),
        GuestHostEvent::Window(WindowEvent::Ime(win, ImeEvent::Disabled)),
        GuestHostEvent::Window(WindowEvent::Lifecycle(LifecycleEvent::LowMemory)),
        GuestHostEvent::Window(WindowEvent::RedrawRequested(win)),
        GuestHostEvent::Window(WindowEvent::DeepLink(deep_link)),
        GuestHostEvent::Window(WindowEvent::System(SystemEvent::BackPressed)),
        GuestHostEvent::System(SystemEvent::Appear),
        GuestHostEvent::System(SystemEvent::Disappear),
        GuestHostEvent::System(SystemEvent::Foreground),
        GuestHostEvent::System(SystemEvent::Background),
        GuestHostEvent::System(SystemEvent::Inactive),
        GuestHostEvent::System(SystemEvent::Terminate),
        GuestHostEvent::System(SystemEvent::FocusChanged(false)),
        GuestHostEvent::System(SystemEvent::Resize {
            width: 390.0,
            height: 844.0,
            scale_factor: 3.0,
        }),
        GuestHostEvent::System(SystemEvent::SafeAreaChanged(SafeAreaInsets::new(
            59.0, 0.0, 34.0, 0.0,
        ))),
        GuestHostEvent::System(SystemEvent::OrientationChanged(
            ScreenOrientation::LandscapeLeft,
        )),
        GuestHostEvent::System(SystemEvent::ThemeChanged(ThemeMode::Light)),
        GuestHostEvent::System(SystemEvent::LocaleChanged("zh-CN".to_string())),
        GuestHostEvent::System(SystemEvent::KeyboardVisibilityChanged {
            visible: true,
            height: 312.0,
        }),
        GuestHostEvent::System(SystemEvent::MemoryWarning(MemoryPressure::Critical)),
        GuestHostEvent::System(SystemEvent::LowPowerModeChanged(true)),
        GuestHostEvent::System(SystemEvent::NetworkStatusChanged(NetworkStatus::Cellular)),
        GuestHostEvent::System(SystemEvent::BackPressed),
        GuestHostEvent::System(SystemEvent::DeepLink("euv://home".to_string())),
        GuestHostEvent::System(SystemEvent::ClipboardChanged),
        GuestHostEvent::System(SystemEvent::DeviceMotion(motion)),
        GuestHostEvent::HttpChunk {
            request_id: 101,
            status: 200,
            headers_json: "{\"content-type\":\"text/event-stream\"}".to_string(),
            chunk: b"data: hi\n\n".to_vec(),
            done: false,
        },
        GuestHostEvent::HttpError {
            request_id: 102,
            message: "timeout".to_string(),
        },
        GuestHostEvent::ExecOutput {
            proc_id: 201,
            is_stderr: true,
            data: b"warn".to_vec(),
        },
        GuestHostEvent::ExecExit {
            proc_id: 201,
            exit_code: 0,
        },
        GuestHostEvent::StorageResult {
            op_id: 301,
            ok: true,
            payload: b"value".to_vec(),
        },
        GuestHostEvent::FsResult {
            op_id: 401,
            ok: false,
            payload: b"enoent".to_vec(),
        },
        GuestHostEvent::AudioEvent {
            handle: 501,
            kind: 2,
            position_ms: 45_000,
        },
        GuestHostEvent::ClipboardData {
            request_id: 601,
            text: "copied".to_string(),
        },
        GuestHostEvent::Custom {
            channel: "sync".to_string(),
            payload: vec![1, 2, 3, 4],
        },
    ];

    let mut buf: Vec<u8> = Vec::new();
    for event in &events {
        assert!(GuestHostEventCodec::encode(event, &mut buf).is_ok());
        let decoded: Result<GuestHostEvent, GuestAbiError> = GuestHostEventCodec::decode(&buf);
        assert_eq!(decoded, Ok(event.clone()));
    }

    assert_eq!(
        GuestHostEventCodec::decode(b"BAD!"),
        Err(GuestAbiError::InvalidMagic)
    );
    let mut bad_tag: Vec<u8> = buf.clone();
    bad_tag[6] = 250;
    assert_eq!(
        GuestHostEventCodec::decode(&bad_tag),
        Err(GuestAbiError::InvalidTag {
            kind: "GuestHostEvent",
            tag: 250,
        })
    );
}

#[test]
fn guest_abi_init_tick_swap_envelope_and_noop_bridge_roundtrip() {
    let init: GuestHostInit = sample_host_init("1.2.3");
    let json_bytes: Vec<u8> = init.encode_json().unwrap_or_default();
    assert_eq!(GuestHostInit::decode_json(&json_bytes), Ok(init));
    assert_eq!(
        GuestHostInit::decode_json(&[0xff, 0xfe]),
        Err(GuestAbiError::InvalidUtf8)
    );
    assert!(matches!(
        GuestHostInit::decode_json(b"{bad json"),
        Err(GuestAbiError::InvalidJson(_))
    ));

    let outcome: GuestTickOutcome =
        GuestTickOutcome::new(33, GUEST_TICK_FLAG_NEEDS_RENDER | GUEST_TICK_FLAG_ANIMATING);
    let unpacked: GuestTickOutcome = GuestTickOutcome::unpack_u64(outcome.pack_u64());
    assert_eq!(unpacked, outcome);
    assert!(unpacked.needs_render());
    assert!(unpacked.is_animating());

    let env: GuestSwapEnvelope = GuestSwapEnvelope::new(
        2,
        "2.0.0".to_string(),
        vec![9, 8, 7, 6],
        vec![GuestStreamHandle::new(
            77,
            "http".to_string(),
            "evt-9".to_string(),
        )],
    );
    let env_bytes: Vec<u8> = env.encode_bytes().unwrap_or_default();
    assert_eq!(GuestSwapEnvelope::decode_bytes(&env_bytes), Ok(env));
    assert_eq!(
        GuestSwapEnvelope::decode_bytes(b"NOPE"),
        Err(GuestAbiError::InvalidMagic)
    );

    let mut bridge: NoopGuestHostBridge = NoopGuestHostBridge::new();
    let t0: u64 = bridge.now_monotonic_ns();
    let t1: u64 = bridge.now_monotonic_ns();
    assert!(t1 > t0);
    assert!(bridge.now_unix_ms() > 0);
    let mut rnd: [u8; 16] = [0u8; 16];
    assert_eq!(bridge.random_fill(&mut rnd), 0);
    assert!(rnd.iter().any(|b: &u8| *b != 0));
    let sz: Size = bridge.measure_text("hello world", &TextStyle::default(), 20.0);
    assert!(sz.get_width() > 0.0 && sz.get_height() > 0.0);
    assert_eq!(bridge.register_image(2, 2, vec![1u8; 3]), 0);
    let img_id: u64 = bridge.register_image(2, 2, vec![42u8; 16]);
    assert!(img_id > 0);
    assert_eq!(bridge.registered_image_count(), 1);
    assert!(bridge.resolve_image(img_id).is_some());
    bridge.release_image(img_id);
    assert!(bridge.resolve_image(img_id).is_none());

    assert!(!GuestAbiError::InvalidMagic.to_string().is_empty());
    assert!(!GuestRuntimeError::NoActiveGuest.to_string().is_empty());
    assert!(
        !GuestRuntimeError::OutOfFuel { function: "tick" }
            .to_string()
            .is_empty()
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn wasmi_guest_runtime_exercises_all_23_host_imports_and_zero_copy_render() {
    let spec: WasmGuestSpec = WasmGuestSpec {
        exercise_host_imports: true,
        ..WasmGuestSpec::default()
    };
    let wasm: Vec<u8> = build_guest_wasm_module(&spec);

    let log: Arc<Mutex<BridgeCallLog>> = Arc::new(Mutex::new(BridgeCallLog::default()));
    let bridge: RecordingGuestHostBridge = RecordingGuestHostBridge::new(Arc::clone(&log));
    let staged: StagedGuestModule = StagedGuestModule::compile(
        wasm,
        "1.0.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &GuestRuntimeConfig::default(),
    )
    .expect("compile valid guest module");

    let mut runtime: GuestAppRuntime =
        GuestAppRuntime::instantiate(&staged, GuestRuntimeConfig::default(), Box::new(bridge))
            .expect("instantiate valid guest module");
    assert_eq!(runtime.abi_version(), Ok(GUEST_APP_ABI_VERSION));
    assert!(runtime.init(&sample_host_init("1.0.0")).is_ok());

    {
        let guard: MutexGuard<'_, BridgeCallLog> = log.lock().expect("lock bridge log");
        assert_eq!(guard.unix_ms_calls, 1);
        assert_eq!(guard.monotonic_ns_calls, 1);
        assert_eq!(guard.random_fill_len, 16);
        assert_eq!(guard.logs, vec![(2, "hello-guest!".to_string())]);
        assert_eq!(guard.measured_texts, vec!["hello-guest!".to_string()]);
        assert_eq!(guard.cursors, vec![5]);
        assert_eq!(guard.ime_rects, vec![Rect::new(10.0, 20.0, 120.0, 32.0)]);
        assert_eq!(guard.window_cmds, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.wakeups, 1);
        assert_eq!(guard.http_starts, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.http_cancels, vec![701]);
        assert_eq!(guard.storage_ops, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.fs_ops, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.exec_starts, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.exec_cancels, vec![704]);
        assert_eq!(guard.audio_ops, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.clipboard_writes, vec!["hello-guest!".to_string()]);
        assert_eq!(guard.clipboard_reads, 1);
        assert_eq!(guard.opened_urls, vec!["https://euv.dev/doc".to_string()]);
        assert_eq!(guard.notifications, vec![b"hello-guest!".to_vec()]);
        assert_eq!(guard.haptics, vec![3]);
        assert_eq!(guard.registered_images, vec![(2, 2, 16)]);
        assert_eq!(guard.released_images, vec![100]);
    }

    let mut dl: DisplayList = DisplayList::default();
    assert_eq!(
        runtime.render_into(Size::new(320.0, 240.0), 2.0, &mut dl),
        Ok(true)
    );
    assert_eq!(dl.get_commands().len(), 1);
    assert_eq!(
        dl.get_commands()[0],
        DrawCommand::Clear(Color::new(16, 24, 32, 255))
    );

    let tick_out: GuestTickOutcome = runtime.tick(1000, 16_000_000).expect("tick");
    assert_eq!(tick_out.get_next_wakeup_ms(), 16);
    assert!(tick_out.needs_render());

    runtime.shutdown();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn hot_swap_manager_full_v1_to_v2_swap_state_replay_and_health_confirmation() {
    let temp_dir: PathBuf = make_temp_persistence_dir("v1_to_v2");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let key: Vec<u8> = b"super-secret-release-key".to_vec();

    let v1_spec: WasmGuestSpec = WasmGuestSpec::default();
    let v1_wasm: Vec<u8> = build_guest_wasm_module(&v1_spec);
    let v1_hash: String = sha256_hex(&v1_wasm);
    let v1_sig: String = sign_release_payload(&v1_wasm, &key);

    let mut v2_list: DisplayList = DisplayList::default();
    v2_list.reset(Size::new(640.0, 480.0), 2.0);
    v2_list.push(DrawCommand::Clear(Color::new(40, 180, 90, 255)));
    let mut v2_wire: Vec<u8> = Vec::new();
    assert!(DisplayListWireCodec::encode(&v2_list, &mut v2_wire).is_ok());

    let v2_spec: WasmGuestSpec = WasmGuestSpec {
        render_wire: v2_wire,
        ..WasmGuestSpec::default()
    };
    let v2_wasm: Vec<u8> = build_guest_wasm_module(&v2_spec);
    let v2_hash: String = sha256_hex(&v2_wasm);
    let v2_sig: String = sign_release_payload(&v2_wasm, &key);

    let mut mgr: GuestHotSwapManager = GuestHotSwapManager::new(GuestRuntimeConfig::default())
        .with_persistence(store.clone())
        .with_signature_key(key);

    let init_v1: GuestHostInit = sample_host_init("1.0.0");
    assert!(
        mgr.load_initial(
            v1_wasm,
            "1.0.0".to_string(),
            Some(&v1_hash),
            Some(&v1_sig),
            &init_v1,
            Box::new(NoopGuestHostBridge::new()),
        )
        .is_ok()
    );
    assert_eq!(mgr.lkg_depth(), 0);

    assert!(
        mgr.stage_wasm_bytes_async(
            v2_wasm,
            "2.0.0".to_string(),
            Some(v2_hash.clone()),
            Some(v2_sig),
        )
        .is_ok()
    );
    assert_eq!(
        mgr.stage_wasm_bytes_async(vec![], "2.0.1".to_string(), None, None),
        Err(GuestRuntimeError::AlreadyStaging)
    );

    mgr.push_event(GuestHostEvent::System(SystemEvent::Foreground));
    mgr.push_event(GuestHostEvent::System(SystemEvent::ClipboardChanged));
    assert_eq!(mgr.buffered_event_count(), 2);

    let mut ready: bool = false;
    for _ in 0..200 {
        if mgr.poll_staged().expect("poll staged") {
            ready = true;
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(ready);
    assert!(mgr.has_staged_ready());

    let dry_list: DisplayList = mgr
        .commit_staged_swap(
            &sample_host_init("2.0.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(640.0, 480.0),
            2.0,
        )
        .expect("commit staged swap");
    assert_eq!(
        dry_list.get_commands()[0],
        DrawCommand::Clear(Color::new(40, 180, 90, 255))
    );
    assert_eq!(mgr.buffered_event_count(), 0);
    assert_eq!(mgr.lkg_depth(), 1);
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("2.0.0")
    );
    assert!(!mgr.is_health_confirmed());

    let event_count: u32 = mgr
        .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
        .expect("handle event on v2");
    assert_eq!(event_count, 103);

    let mut out_dl: DisplayList = DisplayList::default();
    for frame in 1..=GUEST_HEALTH_CONFIRM_FRAMES {
        assert_eq!(
            mgr.render_into(Size::new(640.0, 480.0), 2.0, &mut out_dl),
            Ok(true)
        );
        assert_eq!(mgr.healthy_frames(), frame);
    }
    assert!(mgr.is_health_confirmed());
    let persisted: GuestPersistenceMetadata = store
        .load_metadata()
        .expect("load metadata")
        .expect("metadata present");
    assert_eq!(persisted.get_active_version(), "2.0.0");
    assert_eq!(persisted.get_active_sha256(), &v2_hash);
    assert!(persisted.get_health_confirmed());
    assert_eq!(persisted.try_get_lkg_version().as_deref(), Some("1.0.0"));

    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_host_bridge_default_trait_methods_cover_all_24_defaults() {
    let mut bridge: MinimalDefaultBridge = MinimalDefaultBridge;
    assert_eq!(bridge.now_unix_ms(), 0);
    assert_eq!(bridge.now_monotonic_ns(), 0);
    let mut rand_buf: [u8; 8] = [0xaa; 8];
    assert_eq!(bridge.random_fill(&mut rand_buf), 0);
    assert_eq!(rand_buf, [0u8; 8]);
    bridge.log(2, "default log");
    let mut style: TextStyle = TextStyle::default();
    style.set_font_size(14.0).set_line_height(1.5);
    let unconstrained: Size = bridge.measure_text("hello", &style, 0.0);
    assert!(unconstrained.get_width() > 0.0);
    assert!(unconstrained.get_height() > 0.0);
    let wrapped: Size = bridge.measure_text("a very long wrapping text line", &style, 40.0);
    assert_eq!(wrapped.get_width(), 40.0);
    assert!(wrapped.get_height() > unconstrained.get_height());
    bridge.set_cursor(1);
    bridge.set_ime_rect(Rect::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(bridge.push_window_command(&[1, 2]), 0);
    bridge.request_frame_wakeup();
    assert_eq!(bridge.http_start(&[1]), 0);
    bridge.http_cancel(1);
    assert_eq!(bridge.storage_op(&[1]), 0);
    assert_eq!(bridge.fs_op(&[1]), 0);
    assert_eq!(bridge.exec_start(&[1]), 0);
    bridge.exec_cancel(1);
    assert_eq!(bridge.audio_op(&[1]), 0);
    assert_eq!(bridge.clipboard_write("clip"), 0);
    assert_eq!(bridge.clipboard_read(), 0);
    assert_eq!(bridge.open_external_url("https://euv.dev"), 0);
    assert_eq!(bridge.notify(&[1]), 0);
    bridge.haptic(1);
    assert_eq!(bridge.register_image(1, 1, vec![0; 4]), 0);
    bridge.release_image(1);
    assert!(bridge.resolve_image(1).is_none());
}

#[test]
fn guest_abi_error_display_and_codec_corrupt_truncated_wire_coverage() {
    let abi_errors: [GuestAbiError; 12] = [
        GuestAbiError::InvalidMagic,
        GuestAbiError::UnsupportedVersion(99),
        GuestAbiError::UnexpectedEof,
        GuestAbiError::TrailingBytes(3),
        GuestAbiError::InvalidUtf8,
        GuestAbiError::InvalidTag {
            kind: "TestTag",
            tag: 7,
        },
        GuestAbiError::NonFiniteFloat("viewport"),
        GuestAbiError::LimitExceeded {
            kind: "items",
            actual: 10,
            limit: 5,
        },
        GuestAbiError::UnbalancedClipStack(2),
        GuestAbiError::ImageDimensionMismatch {
            width: 2,
            height: 2,
            byte_len: 3,
        },
        GuestAbiError::UnresolvedImageHandle(55),
        GuestAbiError::InvalidJson("bad json".to_string()),
    ];
    for err in &abi_errors {
        let rendered: String = format!("{err}");
        assert!(!rendered.is_empty());
        let dyn_err: &dyn Error = err;
        assert!(dyn_err.source().is_none());
    }

    assert_eq!(
        GuestHostInit::decode_json(&[0xff, 0xfe]),
        Err(GuestAbiError::InvalidUtf8)
    );
    assert!(matches!(
        GuestHostInit::decode_json(b"{not-json"),
        Err(GuestAbiError::InvalidJson(_))
    ));

    let too_many_streams: Vec<GuestStreamHandle> = (0..=GUEST_SWAP_MAX_STREAMS)
        .map(|idx: usize| GuestStreamHandle::new(idx as u64, "s".to_string(), "c".to_string()))
        .collect();
    let over_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "1.0.0".to_string(), Vec::new(), too_many_streams);
    assert!(matches!(
        over_env.encode_bytes(),
        Err(GuestAbiError::LimitExceeded { .. })
    ));

    let valid_env: GuestSwapEnvelope = GuestSwapEnvelope::new(
        1,
        "1.0.0".to_string(),
        vec![1, 2, 3],
        vec![GuestStreamHandle::new(
            1,
            "http".to_string(),
            "cur".to_string(),
        )],
    );
    let env_wire: Vec<u8> = valid_env.encode_bytes().expect("encode valid env");
    assert_eq!(
        GuestSwapEnvelope::decode_bytes(b"NOPE"),
        Err(GuestAbiError::InvalidMagic)
    );
    let mut bad_ver_env: Vec<u8> = env_wire.clone();
    bad_ver_env[4] = 99;
    assert_eq!(
        GuestSwapEnvelope::decode_bytes(&bad_ver_env),
        Err(GuestAbiError::UnsupportedVersion(99))
    );
    let mut trail_env: Vec<u8> = env_wire.clone();
    trail_env.push(0xaa);
    assert_eq!(
        GuestSwapEnvelope::decode_bytes(&trail_env),
        Err(GuestAbiError::TrailingBytes(1))
    );
    assert_eq!(
        GuestSwapEnvelope::decode_bytes(&env_wire[..6]),
        Err(GuestAbiError::UnexpectedEof)
    );
    let mut bad_utf8_env: Vec<u8> = Vec::new();
    bad_utf8_env.extend_from_slice(&GUEST_SWAP_ENVELOPE_MAGIC);
    bad_utf8_env.extend_from_slice(&GUEST_SWAP_ENVELOPE_VERSION.to_le_bytes());
    bad_utf8_env.extend_from_slice(&1_u32.to_le_bytes());
    bad_utf8_env.extend_from_slice(&2_u32.to_le_bytes());
    bad_utf8_env.extend_from_slice(&[0xff, 0xfe]);
    assert_eq!(
        GuestSwapEnvelope::decode_bytes(&bad_utf8_env),
        Err(GuestAbiError::InvalidUtf8)
    );
    let mut bad_streams_env: Vec<u8> = Vec::new();
    bad_streams_env.extend_from_slice(&GUEST_SWAP_ENVELOPE_MAGIC);
    bad_streams_env.extend_from_slice(&GUEST_SWAP_ENVELOPE_VERSION.to_le_bytes());
    bad_streams_env.extend_from_slice(&1_u32.to_le_bytes());
    bad_streams_env.extend_from_slice(&0_u32.to_le_bytes());
    bad_streams_env.extend_from_slice(&0_u32.to_le_bytes());
    bad_streams_env.extend_from_slice(&((GUEST_SWAP_MAX_STREAMS as u32) + 1).to_le_bytes());
    assert!(matches!(
        GuestSwapEnvelope::decode_bytes(&bad_streams_env),
        Err(GuestAbiError::LimitExceeded { .. })
    ));

    let families: [FontFamily; 3] = [FontFamily::Sans, FontFamily::Monospace, FontFamily::Serif];
    let weights: [FontWeight; 5] = [
        FontWeight::Light,
        FontWeight::Normal,
        FontWeight::Medium,
        FontWeight::SemiBold,
        FontWeight::Bold,
    ];
    let aligns: [TextAlign; 3] = [TextAlign::Left, TextAlign::Center, TextAlign::Right];
    let overflows: [TextOverflow; 3] = [
        TextOverflow::Wrap,
        TextOverflow::Clip,
        TextOverflow::Ellipsis,
    ];
    let selects: [Option<TextSelectMode>; 4] = [
        None,
        Some(TextSelectMode::None),
        Some(TextSelectMode::SelectAndCopy),
        Some(TextSelectMode::All),
    ];
    for idx in 0..5 {
        let mut style: TextStyle = TextStyle::default();
        style
            .set_family(families[idx % families.len()])
            .set_weight(weights[idx])
            .set_align(aligns[idx % aligns.len()])
            .set_overflow(overflows[idx % overflows.len()])
            .set_italic(idx % 2 == 0)
            .set_underline(idx % 2 == 1)
            .set_strikethrough(idx == 2)
            .set_text_select(selects[idx % selects.len()])
            .set_selection_color(if idx % 2 == 0 {
                Some(Color::new(10, 20, 30, 200))
            } else {
                None
            });
        let mut sbytes: Vec<u8> = Vec::new();
        DisplayListWireCodec::encode_text_style(&style, &mut sbytes).expect("encode style");
        let decoded: TextStyle =
            DisplayListWireCodec::decode_text_style(&sbytes).expect("decode style");
        assert_eq!(decoded, style);
    }
    let mut base_style: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode_text_style(&TextStyle::default(), &mut base_style)
        .expect("encode default style");
    for (offset, bad_val) in [(0usize, 9u8), (5, 9), (14, 9), (15, 9), (21, 9)] {
        let mut mutated: Vec<u8> = base_style.clone();
        mutated[offset] = bad_val;
        assert!(matches!(
            DisplayListWireCodec::decode_text_style(&mutated),
            Err(GuestAbiError::InvalidTag { .. })
        ));
    }
    let mut nan_style: Vec<u8> = base_style.clone();
    nan_style[1..5].copy_from_slice(&f32::NAN.to_bits().to_le_bytes());
    assert!(matches!(
        DisplayListWireCodec::decode_text_style(&nan_style),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    let mut trail_style: Vec<u8> = base_style;
    trail_style.push(0x01);
    assert_eq!(
        DisplayListWireCodec::decode_text_style(&trail_style),
        Err(GuestAbiError::TrailingBytes(1))
    );

    let mut bad_vp_list: DisplayList = DisplayList::default();
    bad_vp_list.reset(Size::new(f32::NAN, 100.0), 1.0);
    let mut wire_tmp: Vec<u8> = Vec::new();
    assert!(matches!(
        DisplayListWireCodec::encode(&bad_vp_list, &mut wire_tmp),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    let mut bad_scale_list: DisplayList = DisplayList::default();
    bad_scale_list.reset(Size::new(100.0, 100.0), 1.0);
    bad_scale_list.set_scale_factor(0.0);
    assert!(matches!(
        DisplayListWireCodec::encode(&bad_scale_list, &mut wire_tmp),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    bad_scale_list.set_scale_factor(f32::INFINITY);
    assert!(matches!(
        DisplayListWireCodec::encode(&bad_scale_list, &mut wire_tmp),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    let mut bad_img_list: DisplayList = DisplayList::default();
    bad_img_list.reset(Size::new(100.0, 100.0), 1.0);
    bad_img_list.push(DrawCommand::Image {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        buffer: ImageBuffer::new(2, 2, vec![0; 3]),
        radius: CornerRadius::new(0.0, 0.0, 0.0, 0.0),
        opacity: 1.0,
    });
    assert!(matches!(
        DisplayListWireCodec::encode(&bad_img_list, &mut wire_tmp),
        Err(GuestAbiError::ImageDimensionMismatch { .. })
    ));
    let mut bad_shared_img: DisplayList = DisplayList::default();
    bad_shared_img.reset(Size::new(100.0, 100.0), 1.0);
    bad_shared_img.push(DrawCommand::SharedImage {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        width: 2,
        height: 2,
        pixels: Arc::new(vec![0; 3]),
        radius: CornerRadius::new(0.0, 0.0, 0.0, 0.0),
        opacity: 1.0,
    });
    assert!(matches!(
        DisplayListWireCodec::encode(&bad_shared_img, &mut wire_tmp),
        Err(GuestAbiError::ImageDimensionMismatch { .. })
    ));

    let img_buf: ImageBuffer = ImageBuffer::new(1, 1, vec![255, 0, 0, 255]);
    let mut img_list: DisplayList = DisplayList::default();
    img_list.reset(Size::new(64.0, 64.0), 2.0);
    img_list.push(DrawCommand::Image {
        rect: Rect::new(0.0, 0.0, 16.0, 16.0),
        buffer: img_buf.clone(),
        radius: CornerRadius::new(2.0, 2.0, 2.0, 2.0),
        opacity: 1.0,
    });
    let mut handle_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode_with_handle_lookup(
        &img_list,
        &mut handle_wire,
        |_buf: &ImageBuffer| Some(77),
    )
    .expect("encode image handle");
    let mut out_dl: DisplayList = DisplayList::default();
    assert_eq!(
        DisplayListWireCodec::decode_into_with_resolver(&handle_wire, &mut out_dl, |_id: u64| None),
        Err(GuestAbiError::UnresolvedImageHandle(77))
    );
    assert!(
        DisplayListWireCodec::decode_into_with_resolver(&handle_wire, &mut out_dl, |id: u64| {
            if id == 77 {
                Some(img_buf.clone())
            } else {
                None
            }
        })
        .is_ok()
    );
    let mut bad_img_mode: Vec<u8> = handle_wire;
    bad_img_mode[45] = 9;
    assert!(matches!(
        DisplayListWireCodec::decode_into(&bad_img_mode, &mut out_dl),
        Err(GuestAbiError::InvalidTag { .. })
    ));

    let mut bad_dl: Vec<u8> = Vec::new();
    bad_dl.extend_from_slice(&DISPLAY_LIST_WIRE_MAGIC);
    bad_dl.extend_from_slice(&99_u16.to_le_bytes());
    assert_eq!(
        DisplayListWireCodec::decode_into(&bad_dl, &mut out_dl),
        Err(GuestAbiError::UnsupportedVersion(99))
    );
    assert_eq!(
        DisplayListWireCodec::decode_into(b"BAD!", &mut out_dl),
        Err(GuestAbiError::InvalidMagic)
    );

    let mut ok_dl: DisplayList = DisplayList::default();
    ok_dl.reset(Size::new(64.0, 64.0), 1.0);
    ok_dl.push(DrawCommand::Clear(Color::new(0, 0, 0, 255)));
    let mut ok_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&ok_dl, &mut ok_wire).expect("encode ok dl");
    let mut bad_vp_wire: Vec<u8> = ok_wire.clone();
    bad_vp_wire[8..12].copy_from_slice(&(-1.0_f32).to_bits().to_le_bytes());
    assert!(matches!(
        DisplayListWireCodec::decode_into(&bad_vp_wire, &mut out_dl),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    let mut bad_scale_wire: Vec<u8> = ok_wire.clone();
    bad_scale_wire[16..20].copy_from_slice(&0.0_f32.to_bits().to_le_bytes());
    assert!(matches!(
        DisplayListWireCodec::decode_into(&bad_scale_wire, &mut out_dl),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    let mut bad_portal_wire: Vec<u8> = ok_wire.clone();
    bad_portal_wire[20..24].copy_from_slice(&99_u32.to_le_bytes());
    assert!(matches!(
        DisplayListWireCodec::decode_into(&bad_portal_wire, &mut out_dl),
        Err(GuestAbiError::LimitExceeded { .. })
    ));
    let mut bad_cnt_wire: Vec<u8> = ok_wire.clone();
    bad_cnt_wire[24..28].copy_from_slice(&(DISPLAY_LIST_MAX_COMMANDS + 1).to_le_bytes());
    assert!(matches!(
        DisplayListWireCodec::decode_into(&bad_cnt_wire, &mut out_dl),
        Err(GuestAbiError::LimitExceeded { .. })
    ));
    let mut bad_op_wire: Vec<u8> = ok_wire.clone();
    bad_op_wire[28] = 250;
    assert!(matches!(
        DisplayListWireCodec::decode_into(&bad_op_wire, &mut out_dl),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut pop_underflow: DisplayList = DisplayList::default();
    pop_underflow.reset(Size::new(64.0, 64.0), 1.0);
    pop_underflow.push(DrawCommand::PopClip);
    let mut pop_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&pop_underflow, &mut pop_wire).expect("encode pop");
    assert_eq!(
        DisplayListWireCodec::decode_into(&pop_wire, &mut out_dl),
        Err(GuestAbiError::UnbalancedClipStack(-1))
    );
    let mut unclosed_clip: DisplayList = DisplayList::default();
    unclosed_clip.reset(Size::new(64.0, 64.0), 1.0);
    unclosed_clip.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)));
    let mut clip_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&unclosed_clip, &mut clip_wire).expect("encode clip");
    assert_eq!(
        DisplayListWireCodec::decode_into(&clip_wire, &mut out_dl),
        Err(GuestAbiError::UnbalancedClipStack(1))
    );
    let mut deep_clip: DisplayList = DisplayList::default();
    deep_clip.reset(Size::new(64.0, 64.0), 1.0);
    for _ in 0..=DISPLAY_LIST_MAX_CLIP_DEPTH {
        deep_clip.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)));
    }
    let mut deep_clip_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&deep_clip, &mut deep_clip_wire).expect("encode deep clip");
    assert!(matches!(
        DisplayListWireCodec::decode_into(&deep_clip_wire, &mut out_dl),
        Err(GuestAbiError::LimitExceeded { .. })
    ));
    let mut deep_rounded: DisplayList = DisplayList::default();
    deep_rounded.reset(Size::new(64.0, 64.0), 1.0);
    for _ in 0..=DISPLAY_LIST_MAX_CLIP_DEPTH {
        deep_rounded.push(DrawCommand::PushRoundedClip {
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            radius: CornerRadius::new(2.0, 2.0, 2.0, 2.0),
        });
    }
    let mut deep_rounded_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&deep_rounded, &mut deep_rounded_wire)
        .expect("encode deep rounded");
    assert!(matches!(
        DisplayListWireCodec::decode_into(&deep_rounded_wire, &mut out_dl),
        Err(GuestAbiError::LimitExceeded { .. })
    ));

    assert_eq!(
        GuestHostEventCodec::decode(b"NOPE"),
        Err(GuestAbiError::InvalidMagic)
    );
    let win_id: WindowId = WindowId::new(1);
    let mut ev_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Window(WindowEvent::Focused(win_id, true)),
        &mut ev_wire,
    )
    .expect("encode focused");
    let mut bad_ev_ver: Vec<u8> = ev_wire.clone();
    bad_ev_ver[4] = 99;
    assert_eq!(
        GuestHostEventCodec::decode(&bad_ev_ver),
        Err(GuestAbiError::UnsupportedVersion(99))
    );
    let mut bad_ev_tag: Vec<u8> = ev_wire.clone();
    bad_ev_tag[6] = 250;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_ev_tag),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut bad_win_tag: Vec<u8> = ev_wire.clone();
    bad_win_tag[7] = 250;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_win_tag),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut bad_bool_ev: Vec<u8> = ev_wire.clone();
    bad_bool_ev[16] = 2;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_bool_ev),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut trail_ev: Vec<u8> = ev_wire;
    trail_ev.push(0x99);
    assert_eq!(
        GuestHostEventCodec::decode(&trail_ev),
        Err(GuestAbiError::TrailingBytes(1))
    );

    let mut theme_win_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Window(WindowEvent::ThemeChanged(win_id, ThemeMode::Dark)),
        &mut theme_win_wire,
    )
    .expect("encode win theme");
    theme_win_wire[16] = 9;
    assert!(matches!(
        GuestHostEventCodec::decode(&theme_win_wire),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut ime_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Window(WindowEvent::Ime(win_id, ImeEvent::Enabled)),
        &mut ime_wire,
    )
    .expect("encode ime");
    ime_wire[16] = 9;
    assert!(matches!(
        GuestHostEventCodec::decode(&ime_wire),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut life_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Window(WindowEvent::Lifecycle(LifecycleEvent::Resumed)),
        &mut life_wire,
    )
    .expect("encode lifecycle");
    life_wire[8] = 9;
    assert!(matches!(
        GuestHostEventCodec::decode(&life_wire),
        Err(GuestAbiError::InvalidTag { .. })
    ));

    let mut sys_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::System(SystemEvent::MemoryWarning(MemoryPressure::Warning)),
        &mut sys_wire,
    )
    .expect("encode sys");
    let mut bad_sys_tag: Vec<u8> = sys_wire.clone();
    bad_sys_tag[7] = 250;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_sys_tag),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    sys_wire[8] = 9;
    assert!(matches!(
        GuestHostEventCodec::decode(&sys_wire),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    for sys_ev in [
        SystemEvent::OrientationChanged(ScreenOrientation::Portrait),
        SystemEvent::ThemeChanged(ThemeMode::Light),
        SystemEvent::NetworkStatusChanged(NetworkStatus::Online),
    ] {
        let mut sbuf: Vec<u8> = Vec::new();
        GuestHostEventCodec::encode(&GuestHostEvent::System(sys_ev), &mut sbuf)
            .expect("encode sys enum");
        sbuf[8] = 9;
        assert!(matches!(
            GuestHostEventCodec::decode(&sbuf),
            Err(GuestAbiError::InvalidTag { .. })
        ));
    }

    let mut ptr_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Window(WindowEvent::PointerMove(
            win_id,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                Point::new(1.0, 2.0),
                PointerButton::Primary,
                0.5,
                Modifiers::default(),
            ),
        )),
        &mut ptr_wire,
    )
    .expect("encode ptr");
    let mut bad_ptr_dev: Vec<u8> = ptr_wire.clone();
    bad_ptr_dev[24] = 250;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_ptr_dev),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut bad_ptr_btn: Vec<u8> = ptr_wire;
    bad_ptr_btn[33] = 250;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_ptr_btn),
        Err(GuestAbiError::InvalidTag { .. })
    ));

    let mut key_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Window(WindowEvent::KeyDown(
            win_id,
            KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
        )),
        &mut key_wire,
    )
    .expect("encode key");
    let mut bad_key_tag: Vec<u8> = key_wire.clone();
    bad_key_tag[16] = 250;
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_key_tag),
        Err(GuestAbiError::InvalidTag { .. })
    ));
    let mut bad_key_char: Vec<u8> = key_wire;
    bad_key_char[17..21].copy_from_slice(&0xD800_u32.to_le_bytes());
    assert!(matches!(
        GuestHostEventCodec::decode(&bad_key_char),
        Err(GuestAbiError::InvalidTag { .. })
    ));

    let trunc_events: [GuestHostEvent; 9] = [
        GuestHostEvent::HttpChunk {
            request_id: 1,
            status: 200,
            headers_json: "{}".to_string(),
            chunk: vec![1, 2],
            done: true,
        },
        GuestHostEvent::HttpError {
            request_id: 1,
            message: "err".to_string(),
        },
        GuestHostEvent::ExecOutput {
            proc_id: 2,
            is_stderr: false,
            data: vec![3, 4],
        },
        GuestHostEvent::ExecExit {
            proc_id: 2,
            exit_code: 0,
        },
        GuestHostEvent::StorageResult {
            op_id: 3,
            ok: true,
            payload: vec![5],
        },
        GuestHostEvent::FsResult {
            op_id: 4,
            ok: false,
            payload: vec![6],
        },
        GuestHostEvent::AudioEvent {
            handle: 5,
            kind: 1,
            position_ms: 100,
        },
        GuestHostEvent::ClipboardData {
            request_id: 6,
            text: "hi".to_string(),
        },
        GuestHostEvent::Custom {
            channel: "ch".to_string(),
            payload: vec![7],
        },
    ];
    for ev in &trunc_events {
        let mut buf: Vec<u8> = Vec::new();
        GuestHostEventCodec::encode(ev, &mut buf).expect("encode trunc ev");
        assert_eq!(
            GuestHostEventCodec::decode(&buf[..buf.len() - 1]),
            Err(GuestAbiError::UnexpectedEof)
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_runtime_error_display_invalid_host_imports_and_manager_edge_paths() {
    let runtime_errors: [GuestRuntimeError; 19] = [
        GuestRuntimeError::UnsupportedPlatform,
        GuestRuntimeError::BinaryTooLarge {
            actual: 20,
            limit: 10,
        },
        GuestRuntimeError::ChecksumMismatch {
            expected: "aa".to_string(),
            actual: "bb".to_string(),
        },
        GuestRuntimeError::InvalidSignature,
        GuestRuntimeError::QuarantinedHash("cc".to_string()),
        GuestRuntimeError::CompileFailed("bad".to_string()),
        GuestRuntimeError::MissingExport(GUEST_EXPORT_RENDER),
        GuestRuntimeError::InvalidAbiVersion {
            expected: 2,
            actual: 1,
        },
        GuestRuntimeError::InstantiationFailed("inst".to_string()),
        GuestRuntimeError::Trap {
            function: GUEST_EXPORT_TICK,
            message: "unreachable".to_string(),
        },
        GuestRuntimeError::OutOfFuel {
            function: GUEST_EXPORT_RENDER,
        },
        GuestRuntimeError::GuestErrorCode {
            function: GUEST_EXPORT_INIT,
            code: 42,
        },
        GuestRuntimeError::MemoryOutOfBounds { ptr: 10, len: 20 },
        GuestRuntimeError::from(GuestAbiError::InvalidMagic),
        GuestRuntimeError::Io("disk".to_string()),
        GuestRuntimeError::NoActiveGuest,
        GuestRuntimeError::NoLkgAvailable,
        GuestRuntimeError::NoStagedModule,
        GuestRuntimeError::AlreadyStaging,
    ];
    for err in &runtime_errors {
        let formatted: String = format!("{err}");
        assert!(!formatted.is_empty());
        let dyn_err: &dyn Error = err;
        assert!(dyn_err.source().is_none());
    }

    let cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let invalid_imp_spec: WasmGuestSpec = WasmGuestSpec {
        exercise_invalid_host_imports: true,
        ..WasmGuestSpec::default()
    };
    let invalid_imp_wasm: Vec<u8> = build_guest_wasm_module(&invalid_imp_spec);
    let invalid_imp_staged: StagedGuestModule = StagedGuestModule::compile(
        invalid_imp_wasm.clone(),
        "1.0.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &cfg,
    )
    .expect("compile invalid host imports module");
    assert_eq!(
        invalid_imp_staged.get_wasm_bytes().len(),
        invalid_imp_wasm.len()
    );
    let log: Arc<Mutex<BridgeCallLog>> = Arc::new(Mutex::new(BridgeCallLog::default()));
    let mut invalid_rt: GuestAppRuntime = GuestAppRuntime::instantiate(
        &invalid_imp_staged,
        cfg.clone(),
        Box::new(RecordingGuestHostBridge::new(Arc::clone(&log))),
    )
    .expect("instantiate invalid host imports module");
    assert_eq!(
        invalid_rt.get_config().get_max_wasm_bytes(),
        cfg.get_max_wasm_bytes()
    );
    assert_eq!(invalid_rt.abi_version(), Ok(GUEST_APP_ABI_VERSION));
    assert!(invalid_rt.init(&sample_host_init("1.0.0")).is_ok());
    invalid_rt.shutdown();
    let snapshot_log: BridgeCallLog = log.lock().expect("lock log").clone();
    assert!(snapshot_log.logs.is_empty());
    assert!(snapshot_log.measured_texts.is_empty());
    assert!(snapshot_log.ime_rects.is_empty());
    assert!(snapshot_log.clipboard_writes.is_empty());
    assert!(snapshot_log.opened_urls.is_empty());
    assert!(snapshot_log.registered_images.is_empty());

    assert!(matches!(
        StagedGuestModule::compile(
            b"not-a-wasm-module".to_vec(),
            "0.0.1".to_string(),
            None,
            None,
            None,
            &HashSet::new(),
            &cfg,
        ),
        Err(GuestRuntimeError::CompileFailed(_))
    ));

    let err_codes_spec: WasmGuestSpec = WasmGuestSpec {
        init_code: 7,
        render_status: 9,
        snapshot_code: 5,
        restore_code: 6,
        ..WasmGuestSpec::default()
    };
    let err_codes_staged: StagedGuestModule = StagedGuestModule::compile(
        build_guest_wasm_module(&err_codes_spec),
        "1.0.1".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &cfg,
    )
    .expect("compile error code module");
    let mut err_rt: GuestAppRuntime = GuestAppRuntime::instantiate(
        &err_codes_staged,
        cfg.clone(),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("instantiate error code module");
    assert_eq!(
        err_rt.init(&sample_host_init("1.0.1")),
        Err(GuestRuntimeError::GuestErrorCode {
            function: GUEST_EXPORT_INIT,
            code: 7,
        })
    );
    let mut dl: DisplayList = DisplayList::default();
    assert_eq!(
        err_rt.render_into(Size::new(64.0, 64.0), 1.0, &mut dl),
        Err(GuestRuntimeError::GuestErrorCode {
            function: GUEST_EXPORT_RENDER,
            code: 9,
        })
    );
    assert_eq!(
        err_rt.snapshot_state(),
        Err(GuestRuntimeError::GuestErrorCode {
            function: GUEST_EXPORT_SNAPSHOT_STATE,
            code: 5,
        })
    );
    let sample_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "1.0.1".to_string(), vec![1], Vec::new());
    assert_eq!(
        err_rt.restore_state(&sample_env),
        Err(GuestRuntimeError::GuestErrorCode {
            function: GUEST_EXPORT_RESTORE_STATE,
            code: 6,
        })
    );

    let trap_all_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_event: true,
        trap_in_tick: true,
        trap_in_snapshot: true,
        trap_in_restore: true,
        loop_in_render: true,
        ..WasmGuestSpec::default()
    };
    let mut trap_cfg: GuestRuntimeConfig = cfg.clone();
    trap_cfg.set_render_fuel(5_000);
    let trap_staged: StagedGuestModule = StagedGuestModule::compile(
        build_guest_wasm_module(&trap_all_spec),
        "1.0.2".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &trap_cfg,
    )
    .expect("compile trap module");
    let mut trap_rt: GuestAppRuntime =
        GuestAppRuntime::instantiate(&trap_staged, trap_cfg, Box::new(NoopGuestHostBridge::new()))
            .expect("instantiate trap module");
    assert!(matches!(
        trap_rt.handle_event(&GuestHostEvent::System(SystemEvent::Appear)),
        Err(GuestRuntimeError::Trap {
            function: GUEST_EXPORT_HANDLE_EVENT,
            ..
        })
    ));
    assert!(matches!(
        trap_rt.tick(1, 16),
        Err(GuestRuntimeError::Trap {
            function: GUEST_EXPORT_TICK,
            ..
        })
    ));
    assert!(matches!(
        trap_rt.snapshot_state(),
        Err(GuestRuntimeError::Trap {
            function: GUEST_EXPORT_SNAPSHOT_STATE,
            ..
        })
    ));
    assert!(matches!(
        trap_rt.restore_state(&sample_env),
        Err(GuestRuntimeError::Trap {
            function: GUEST_EXPORT_RESTORE_STATE,
            ..
        })
    ));
    assert_eq!(
        trap_rt.render_into(Size::new(64.0, 64.0), 1.0, &mut dl),
        Err(GuestRuntimeError::OutOfFuel {
            function: GUEST_EXPORT_RENDER,
        })
    );

    let mut empty_mgr: GuestHotSwapManager = GuestHotSwapManager::new(cfg.clone());
    assert_eq!(
        empty_mgr.get_config().get_max_wasm_bytes(),
        cfg.get_max_wasm_bytes()
    );
    assert!(!empty_mgr.is_health_confirmed());
    assert_eq!(empty_mgr.healthy_frames(), 0);
    assert!(empty_mgr.active_runtime_mut().is_none());
    assert_eq!(empty_mgr.lkg_depth(), 0);
    assert_eq!(empty_mgr.buffered_event_count(), 0);
    assert!(empty_mgr.last_init().is_none());
    assert_eq!(empty_mgr.last_viewport(), Size::new(0.0, 0.0));
    assert_eq!(empty_mgr.last_scale_factor(), 1.0);
    assert!(!empty_mgr.has_staged_ready());
    assert_eq!(
        empty_mgr
            .boot_from_persistence("1.0.0", &sample_host_init("1.0.0"), || {
                Box::new(NoopGuestHostBridge::new())
            })
            .expect("boot without persistence"),
        GuestBootDecision::UseBuiltin
    );
    empty_mgr.push_event(GuestHostEvent::System(SystemEvent::Appear));
    assert_eq!(empty_mgr.buffered_event_count(), 1);
    assert_eq!(
        empty_mgr.handle_event(&GuestHostEvent::System(SystemEvent::Appear)),
        Err(GuestRuntimeError::NoActiveGuest)
    );
    assert_eq!(
        empty_mgr.tick(10, 16),
        Err(GuestRuntimeError::NoActiveGuest)
    );
    assert_eq!(
        empty_mgr.render_into(Size::new(64.0, 64.0), 1.0, &mut dl),
        Err(GuestRuntimeError::NoActiveGuest)
    );
    assert_eq!(
        empty_mgr.commit_staged_swap(
            &sample_host_init("1.0.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(64.0, 64.0),
            1.0,
        ),
        Err(GuestRuntimeError::NoStagedModule)
    );
    assert_eq!(
        empty_mgr.rollback_to_lkg("manual"),
        Err(GuestRuntimeError::NoLkgAvailable)
    );

    assert!(
        empty_mgr
            .stage_wasm_bytes_async(b"bad-wasm".to_vec(), "0.0.2".to_string(), None, None)
            .is_ok()
    );
    let second_stage: Result<(), GuestRuntimeError> =
        empty_mgr.stage_wasm_bytes_async(b"bad-wasm-2".to_vec(), "0.0.3".to_string(), None, None);
    assert!(second_stage.is_ok() || second_stage == Err(GuestRuntimeError::AlreadyStaging));
    let mut saw_compile_err: bool = false;
    for _ in 0..200 {
        match empty_mgr.poll_staged() {
            Ok(true) => break,
            Ok(false) => thread::sleep(Duration::from_millis(2)),
            Err(GuestRuntimeError::CompileFailed(_)) => {
                saw_compile_err = true;
                break;
            }
            Err(other) => panic!("unexpected poll error: {other:?}"),
        }
    }
    assert!(saw_compile_err);

    assert!(!GuestPersistenceStore::is_version_at_least(
        "invalid", "1.0.0"
    ));
    assert!(!GuestPersistenceStore::is_version_at_least(
        "1.0.0", "invalid"
    ));
    assert!(GuestPersistenceStore::is_version_at_least("1.0", "1.0.0"));
    let temp_dir: PathBuf = make_temp_persistence_dir("edge_store");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    assert_eq!(
        store.prepare_cold_start("1.0.0", None).expect("empty boot"),
        GuestBootDecision::UseBuiltin
    );
    let q_meta: GuestPersistenceMetadata = store
        .quarantine_and_rollback("deadbeef")
        .expect("quarantine without lkg");
    assert!(q_meta.get_active_sha256().is_empty());
    assert!(
        q_meta
            .get_quarantined_sha256s()
            .iter()
            .any(|h: &String| h == "deadbeef")
    );

    let ok_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let ok_hash: String = sha256_hex(&ok_wasm);
    store
        .record_active("1.5.0", &ok_hash, "", &ok_wasm)
        .expect("record ok active");
    let mut ok_boot_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(cfg.clone()).with_persistence(store.clone());
    assert!(matches!(
        ok_boot_mgr
            .boot_from_persistence("1.0.0", &sample_host_init("1.5.0"), || {
                Box::new(NoopGuestHostBridge::new())
            })
            .expect("boot clean active"),
        GuestBootDecision::LoadActive { ref version, .. } if version == "1.5.0"
    ));
    assert!(ok_boot_mgr.active_runtime_mut().is_some());
    store.confirm_healthy(&ok_hash).expect("confirm ok active");

    let loop_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 16,
        ..WasmGuestSpec::default()
    });
    let loop_hash: String = sha256_hex(&loop_wasm);
    store
        .record_active("1.6.0", &loop_hash, "", &loop_wasm)
        .expect("record loop active");
    let _: GuestBootDecision = store
        .prepare_cold_start_with_policy("1.0.0", None, true)
        .expect("attempt 1");
    let _: GuestBootDecision = store
        .prepare_cold_start_with_policy("1.0.0", None, true)
        .expect("attempt 2");
    let mut auto_cfg: GuestRuntimeConfig = cfg.clone();
    let _: &mut GuestRuntimeConfig = auto_cfg.set_auto_rollback(true);
    let mut lkg_boot_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(auto_cfg.clone()).with_persistence(store.clone());
    assert!(matches!(
        lkg_boot_mgr
            .boot_from_persistence("1.0.0", &sample_host_init("1.6.0"), || {
                Box::new(NoopGuestHostBridge::new())
            })
            .expect("boot direct lkg"),
        GuestBootDecision::LoadLkg {
            ref version,
            ref quarantined_sha256,
            ..
        } if version == "1.5.0" && quarantined_sha256.as_deref() == Some(loop_hash.as_str())
    ));

    let no_lkg_dir: PathBuf = make_temp_persistence_dir("no_lkg_crash");
    let no_lkg_store: GuestPersistenceStore = GuestPersistenceStore::new(&no_lkg_dir);
    let trap_init_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        trap_in_init: true,
        ..WasmGuestSpec::default()
    });
    let trap_init_hash: String = sha256_hex(&trap_init_wasm);
    no_lkg_store
        .record_active("1.7.0", &trap_init_hash, "", &trap_init_wasm)
        .expect("record crash without lkg");
    let mut no_lkg_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(auto_cfg).with_persistence(no_lkg_store);
    assert_eq!(
        no_lkg_mgr
            .boot_from_persistence("1.0.0", &sample_host_init("1.7.0"), || {
                Box::new(NoopGuestHostBridge::new())
            })
            .expect("fallback to builtin without lkg"),
        GuestBootDecision::UseBuiltin
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&no_lkg_dir);

    fs::create_dir_all(&temp_dir).expect("mkdir");
    fs::write(store.metadata_path(), b"{broken-json").expect("write corrupt meta");
    assert!(matches!(
        store.load_metadata(),
        Err(GuestRuntimeError::Abi(GuestAbiError::InvalidJson(_)))
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn fault_injection_pre_swap_validation_oof_and_instant_lkg_rollback() {
    let mut cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    cfg.set_max_wasm_bytes(65_536)
        .set_tick_fuel(10_000)
        .set_render_fuel(50_000)
        .set_event_buffer_cap(2)
        .set_auto_rollback(true);

    let key: Vec<u8> = b"signing-key".to_vec();
    let v1_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let v1_sig: String = sign_release_payload(&v1_wasm, &key);

    let mut mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(cfg.clone()).with_signature_key(key.clone());
    assert!(
        mgr.load_initial(
            v1_wasm.clone(),
            "1.0.0".to_string(),
            None,
            Some(&v1_sig),
            &sample_host_init("1.0.0"),
            Box::new(NoopGuestHostBridge::new()),
        )
        .is_ok()
    );

    let huge_spec: WasmGuestSpec = WasmGuestSpec {
        extra_padding: 70_000,
        ..WasmGuestSpec::default()
    };
    let huge_wasm: Vec<u8> = build_guest_wasm_module(&huge_spec);
    assert!(matches!(
        StagedGuestModule::compile(
            huge_wasm,
            "1.1.0".to_string(),
            None,
            None,
            None,
            &HashSet::new(),
            &cfg,
        ),
        Err(GuestRuntimeError::BinaryTooLarge { .. })
    ));

    assert!(matches!(
        StagedGuestModule::compile(
            v1_wasm.clone(),
            "1.1.0".to_string(),
            Some("0000000000000000000000000000000000000000000000000000000000000000"),
            None,
            None,
            &HashSet::new(),
            &cfg,
        ),
        Err(GuestRuntimeError::ChecksumMismatch { .. })
    ));

    assert_eq!(
        StagedGuestModule::compile(
            v1_wasm.clone(),
            "1.1.0".to_string(),
            None,
            Some("euv-hmac-sha256-v1:bad"),
            Some(&key),
            &HashSet::new(),
            &cfg,
        )
        .err(),
        Some(GuestRuntimeError::InvalidSignature)
    );

    let bad_abi_spec: WasmGuestSpec = WasmGuestSpec {
        abi_version: 99,
        ..WasmGuestSpec::default()
    };
    let bad_abi_wasm: Vec<u8> = build_guest_wasm_module(&bad_abi_spec);
    let bad_abi_staged: StagedGuestModule = StagedGuestModule::compile(
        bad_abi_wasm,
        "1.2.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &cfg,
    )
    .expect("compile bad abi");
    assert_eq!(
        GuestAppRuntime::instantiate(
            &bad_abi_staged,
            cfg.clone(),
            Box::new(NoopGuestHostBridge::new())
        )
        .err(),
        Some(GuestRuntimeError::InvalidAbiVersion {
            expected: GUEST_APP_ABI_VERSION,
            actual: 99,
        })
    );

    let missing_exp_spec: WasmGuestSpec = WasmGuestSpec {
        omit_render_export: true,
        ..WasmGuestSpec::default()
    };
    let missing_exp_wasm: Vec<u8> = build_guest_wasm_module(&missing_exp_spec);
    let missing_exp_staged: StagedGuestModule = StagedGuestModule::compile(
        missing_exp_wasm,
        "1.3.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &cfg,
    )
    .expect("compile missing export");
    assert_eq!(
        GuestAppRuntime::instantiate(
            &missing_exp_staged,
            cfg.clone(),
            Box::new(NoopGuestHostBridge::new())
        )
        .err(),
        Some(GuestRuntimeError::MissingExport(GUEST_EXPORT_RENDER))
    );

    let trap_render_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_render: true,
        ..WasmGuestSpec::default()
    };
    let trap_render_wasm: Vec<u8> = build_guest_wasm_module(&trap_render_spec);
    let trap_render_sig: String = sign_release_payload(&trap_render_wasm, &key);
    assert!(
        mgr.stage_wasm_bytes_async(
            trap_render_wasm,
            "1.4.0".to_string(),
            None,
            Some(trap_render_sig),
        )
        .is_ok()
    );
    while !mgr.poll_staged().expect("poll") {
        thread::sleep(Duration::from_millis(2));
    }
    assert!(matches!(
        mgr.commit_staged_swap(
            &sample_host_init("1.4.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(320.0, 240.0),
            1.0,
        ),
        Err(GuestRuntimeError::Trap {
            function: GUEST_EXPORT_RENDER,
            ..
        })
    ));
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("1.0.0")
    );

    let oof_spec: WasmGuestSpec = WasmGuestSpec {
        loop_in_tick: true,
        ..WasmGuestSpec::default()
    };
    let oof_wasm: Vec<u8> = build_guest_wasm_module(&oof_spec);
    let oof_hash: String = sha256_hex(&oof_wasm);
    let oof_sig: String = sign_release_payload(&oof_wasm, &key);
    assert!(
        mgr.stage_wasm_bytes_async(
            oof_wasm.clone(),
            "2.0.0".to_string(),
            Some(oof_hash.clone()),
            Some(oof_sig.clone()),
        )
        .is_ok()
    );
    while !mgr.poll_staged().expect("poll oof") {
        thread::sleep(Duration::from_millis(2));
    }
    assert!(
        mgr.commit_staged_swap(
            &sample_host_init("2.0.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(320.0, 240.0),
            1.0,
        )
        .is_ok()
    );
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("2.0.0")
    );

    assert_eq!(
        mgr.tick(100, 16),
        Err(GuestRuntimeError::OutOfFuel {
            function: GUEST_EXPORT_TICK,
        })
    );
    assert!(mgr.is_quarantined(&oof_hash));
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("1.0.0")
    );
    assert!(matches!(
        mgr.get_state(),
        GuestHotSwapState::RolledBack { .. }
    ));
    assert!(mgr.tick(200, 16).is_ok());

    assert_eq!(
        StagedGuestModule::compile(
            oof_wasm,
            "2.0.0".to_string(),
            Some(&oof_hash),
            Some(&oof_sig),
            Some(&key),
            &HashSet::from([oof_hash.clone()]),
            &cfg,
        )
        .err(),
        Some(GuestRuntimeError::QuarantinedHash(oof_hash))
    );

    let unchanged_spec: WasmGuestSpec = WasmGuestSpec {
        render_status: GUEST_RENDER_STATUS_UNCHANGED,
        ..WasmGuestSpec::default()
    };
    let unchanged_wasm: Vec<u8> = build_guest_wasm_module(&unchanged_spec);
    let unchanged_staged: StagedGuestModule = StagedGuestModule::compile(
        unchanged_wasm,
        "2.1.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &cfg,
    )
    .expect("compile unchanged");
    let mut unchanged_rt: GuestAppRuntime = GuestAppRuntime::instantiate(
        &unchanged_staged,
        cfg.clone(),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("instantiate unchanged");
    let mut dl: DisplayList = DisplayList::default();
    assert_eq!(
        unchanged_rt.render_into(Size::new(100.0, 100.0), 1.0, &mut dl),
        Ok(false)
    );

    let oob_spec: WasmGuestSpec = WasmGuestSpec {
        render_out_oob: true,
        ..WasmGuestSpec::default()
    };
    let oob_wasm: Vec<u8> = build_guest_wasm_module(&oob_spec);
    let oob_staged: StagedGuestModule = StagedGuestModule::compile(
        oob_wasm,
        "2.2.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &cfg,
    )
    .expect("compile oob");
    let mut oob_rt: GuestAppRuntime =
        GuestAppRuntime::instantiate(&oob_staged, cfg, Box::new(NoopGuestHostBridge::new()))
            .expect("instantiate oob");
    assert!(matches!(
        oob_rt.render_into(Size::new(100.0, 100.0), 1.0, &mut dl),
        Err(GuestRuntimeError::MemoryOutOfBounds { .. })
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn persistence_cold_start_boot_attempts_quarantine_lkg_and_semver_auto_retire() {
    let temp_dir: PathBuf = make_temp_persistence_dir("cold_start");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);

    assert!(GuestPersistenceStore::is_version_at_least("2.0.0", "1.9.9"));
    assert!(GuestPersistenceStore::is_version_at_least(
        "1.5.0",
        "1.5.0-rc1"
    ));
    assert!(!GuestPersistenceStore::is_version_at_least(
        "1.4.9", "1.5.0"
    ));

    let lkg_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let lkg_hash: String = sha256_hex(&lkg_wasm);
    assert!(
        store
            .record_active("1.1.0", &lkg_hash, "", &lkg_wasm)
            .is_ok()
    );
    assert!(store.confirm_healthy(&lkg_hash).is_ok());

    let crash_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_init: true,
        ..WasmGuestSpec::default()
    };
    let crash_wasm: Vec<u8> = build_guest_wasm_module(&crash_spec);
    let crash_hash: String = sha256_hex(&crash_wasm);
    assert!(
        store
            .record_active("1.2.0", &crash_hash, "", &crash_wasm)
            .is_ok()
    );

    let mut auto_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = auto_cfg.set_auto_rollback(true);
    let mut boot_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(auto_cfg).with_persistence(store.clone());
    let decision: GuestBootDecision = boot_mgr
        .boot_from_persistence("1.0.0", &sample_host_init("1.2.0"), || {
            Box::new(NoopGuestHostBridge::new())
        })
        .expect("boot with auto fallback");
    assert!(matches!(
        decision,
        GuestBootDecision::LoadLkg {
            ref version,
            ref quarantined_sha256,
            ..
        } if version == "1.1.0" && quarantined_sha256.as_deref() == Some(crash_hash.as_str())
    ));
    assert!(boot_mgr.is_quarantined(&crash_hash));
    assert_eq!(
        boot_mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("1.1.0")
    );

    let loop_spec: WasmGuestSpec = WasmGuestSpec {
        extra_padding: 8,
        ..WasmGuestSpec::default()
    };
    let loop_wasm: Vec<u8> = build_guest_wasm_module(&loop_spec);
    let loop_hash: String = sha256_hex(&loop_wasm);
    assert!(
        store
            .record_active("1.3.0", &loop_hash, "", &loop_wasm)
            .is_ok()
    );
    assert!(matches!(
        store
            .prepare_cold_start_with_policy("1.0.0", None, true)
            .expect("attempt 1"),
        GuestBootDecision::LoadActive { ref version, .. } if version == "1.3.0"
    ));
    assert!(matches!(
        store
            .prepare_cold_start_with_policy("1.0.0", None, true)
            .expect("attempt 2"),
        GuestBootDecision::LoadActive { ref version, .. } if version == "1.3.0"
    ));
    let third: GuestBootDecision = store
        .prepare_cold_start_with_policy("1.0.0", None, true)
        .expect("attempt 3");
    assert!(matches!(
        third,
        GuestBootDecision::LoadLkg {
            ref version,
            ref quarantined_sha256,
            ..
        } if version == "1.1.0" && quarantined_sha256.as_deref() == Some(loop_hash.as_str())
    ));

    let retired: GuestBootDecision = store
        .prepare_cold_start_with_policy("2.0.0", None, true)
        .expect("retire older active");
    assert_eq!(retired, GuestBootDecision::UseBuiltin);
    assert!(!store.active_wasm_path().exists());

    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn unified_cross_platform_time_storage_concurrency_and_updater_http_handler() {
    let _http_guard: RwLockWriteGuard<'static, ()> = EXTERNAL_HTTP_TEST_LOCK.blocking_write();
    ReleaseUpdateController::register_http_handler(None);
    let t0: MonotonicInstant = MonotonicInstant::now();
    let t_def: MonotonicInstant = MonotonicInstant::default();
    assert!(t_def >= t0);
    assert!(t_def.duration_since(t0) <= Duration::from_secs(5));
    assert!(t_def.checked_duration_since(t0).is_some());
    assert!(t0.elapsed_ms() >= 0.0);
    assert!(t0.elapsed_secs_f64() >= 0.0);
    let plus_one: MonotonicInstant = t0
        .checked_add(Duration::from_millis(500))
        .expect("checked_add");
    assert!(plus_one > t0);
    assert_eq!(plus_one.checked_sub(Duration::from_millis(500)), Some(t0));
    assert!(t0.checked_duration_since(plus_one).is_none());
    assert_eq!(t0.saturating_duration_since(plus_one), Duration::ZERO);
    let wall_ms: u64 = MonotonicInstant::unix_time_ms();
    assert!(wall_ms > 1_600_000_000_000);
    assert_eq!(
        MonotonicInstant::unix_time_secs(),
        wall_ms / TIME_MS_PER_SECOND
    );

    let mem_kv: KeyValueStore = KeyValueStore::in_memory("  My/App:NS  ");
    assert_eq!(mem_kv.namespace(), "My_App_NS");
    assert!(mem_kv.storage_path().is_none());
    assert!(mem_kv.is_empty());
    assert!(mem_kv.set("b", "two"));
    assert!(mem_kv.set("a", "one"));
    assert!(mem_kv.contains_key("a"));
    assert_eq!(mem_kv.get("a").as_deref(), Some("one"));
    assert_eq!(mem_kv.keys(), vec!["a".to_string(), "b".to_string()]);
    assert_eq!(mem_kv.len(), 2);
    assert!(mem_kv.set_json("nums", &vec![10_u32, 20, 30]));
    assert_eq!(mem_kv.get_json::<Vec<u32>>("nums"), Some(vec![10, 20, 30]));
    assert_eq!(mem_kv.snapshot().len(), 3);
    assert_eq!(mem_kv.remove("b").as_deref(), Some("two"));
    assert_eq!(mem_kv.remove("missing"), None);
    mem_kv.clear();
    assert!(mem_kv.is_empty());

    let empty_ns_kv: KeyValueStore = KeyValueStore::in_memory("...");
    assert_eq!(empty_ns_kv.namespace(), KV_STORE_DEFAULT_NAMESPACE);

    #[cfg(not(target_arch = "wasm32"))]
    {
        let kv_dir: PathBuf = make_temp_persistence_dir("kv_store");
        let disk_kv: KeyValueStore = KeyValueStore::with_dir("prefs", &kv_dir);
        assert!(disk_kv.storage_path().is_some());
        assert!(disk_kv.set("theme", "dark"));
        assert!(disk_kv.set_json("zoom", &125_u32));
        let reloaded: KeyValueStore = KeyValueStore::with_dir("prefs", &kv_dir);
        assert_eq!(reloaded.get("theme").as_deref(), Some("dark"));
        assert_eq!(reloaded.get_json::<u32>("zoom"), Some(125));
        assert_eq!(reloaded.remove("theme").as_deref(), Some("dark"));
        reloaded.clear();
        let after_clear: KeyValueStore = KeyValueStore::with_dir("prefs", &kv_dir);
        assert!(after_clear.is_empty());
        let _: Result<(), io::Error> = fs::remove_dir_all(&kv_dir);

        let default_kv: KeyValueStore = KeyValueStore::default();
        assert_eq!(default_kv.namespace(), KV_STORE_DEFAULT_NAMESPACE);
        let plat_kv: KeyValueStore = KeyValueStore::platform_default("euv_unit_check");
        assert_eq!(plat_kv.namespace(), "euv_unit_check");

        let blocker_file: PathBuf = make_temp_persistence_dir("kv_file_blocker");
        fs::write(&blocker_file, b"not-a-dir").expect("write blocker file");
        let blocked_kv: KeyValueStore = KeyValueStore::with_dir("blocked", &blocker_file);
        assert!(!blocked_kv.set("k", "v"));
        let _: Result<(), io::Error> = fs::remove_file(&blocker_file);

        let bad_dir: PathBuf = make_temp_persistence_dir("kv_bad_json");
        fs::create_dir_all(&bad_dir).expect("mkdir bad json dir");
        fs::write(bad_dir.join("corrupt.json"), b"{not valid json").expect("write bad json");
        let corrupt_kv: KeyValueStore = KeyValueStore::with_dir("corrupt", &bad_dir);
        assert!(corrupt_kv.is_empty());
        let _: Result<(), io::Error> = fs::remove_dir_all(&bad_dir);
    }

    let queue: AssetStreamingQueue = AssetStreamingQueue::default();
    assert!(queue.is_empty());
    assert_eq!(queue.enqueue("   "), 0);
    let low_id: u64 = queue.enqueue_with_priority("mesh/low.glb", 1);
    let high_id: u64 = queue.enqueue_with_priority("tex/hero.png", 10);
    let mid_id: u64 = queue.enqueue("audio/click.wav");
    assert_eq!(queue.pending_count(), 3);
    assert!(queue.cancel(mid_id));
    assert!(!queue.cancel(999_999));
    let first: AssetStreamTicket = queue.pop_next().expect("high priority first");
    assert_eq!(first.get_ticket_id(), high_id);
    assert_eq!(first.get_asset_id(), "tex/hero.png");
    assert_eq!(first.get_priority(), 10);
    let second: AssetStreamTicket = queue.pop_next().expect("low priority second");
    assert_eq!(second.get_ticket_id(), low_id);
    assert!(queue.pop_next().is_none());
    let _ = queue.enqueue("a");
    queue.clear();
    assert!(queue.is_empty());

    let global_q: &AssetStreamingQueue = AssetStreamingQueue::global();
    let g_id: u64 = global_q.enqueue("global/asset.bin");
    assert!(g_id > 0);
    assert!(global_q.cancel(g_id));

    let pool: &EngineWorkerPool = EngineWorkerPool::global();
    assert!(pool.worker_count() <= ENGINE_WORKER_MAX_THREADS);

    let handler: ReleaseHttpHandler = Arc::new(
        |_url: &str,
         _dest: Option<&Path>,
         _progress: &dyn Fn(u64, u64),
         _cancel: &AtomicBool|
         -> Result<Vec<u8>, String> { Ok(Vec::new()) },
    );
    ReleaseUpdateController::register_http_handler(Some(handler));
    assert!(ReleaseUpdateController::has_http_handler());
    ReleaseUpdateController::register_http_handler(None);
    assert!(!ReleaseUpdateController::has_http_handler());
}

#[test]
fn three_tier_component_page_full_app_wasm_scope_mount_event_rollback_and_updater_routing() {
    let comp_scope: WasmDynamicScope = WasmDynamicScope::component("promo_banner");
    assert_eq!(comp_scope.tier_name(), "component");
    assert_eq!(comp_scope.key(), "partial:promo_banner");
    let page_scope: WasmDynamicScope = WasmDynamicScope::page("checkout");
    assert_eq!(page_scope.tier_name(), "page");
    assert_eq!(page_scope.key(), "page:/checkout");
    assert_eq!(WasmDynamicScope::page("").key(), "page:/");
    let app_scope: WasmDynamicScope = WasmDynamicScope::full_app();
    assert_eq!(app_scope.tier_name(), "app");
    assert_eq!(app_scope.key(), "global");

    let req_c: WasmDownloadRequest =
        WasmDownloadRequest::component("euv-cdn://c.wasm".to_string(), "c1".to_string(), 1);
    assert_eq!(req_c.get_scope().tier_name(), "component");
    let req_f: WasmDownloadRequest =
        WasmDownloadRequest::full_app("euv-cdn://app.wasm".to_string(), 1);
    assert_eq!(req_f.get_scope().tier_name(), "app");

    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let registry: RegistryWasmFetcher = RegistryWasmFetcher::default();
    let page_v1: Vec<u8> = build_partial_widget_wasm("Page Checkout v1", 1, 0x2563EB);
    let page_v2: Vec<u8> = build_partial_widget_wasm("Page Checkout v2", 2, 0x16A34A);
    let bad_page: Vec<u8> = build_faulty_wasm(WasmFaultKind::ExecutionTrap);
    registry.register(
        "euv-cdn://pages/checkout-v1.wasm".to_string(),
        page_v1.clone(),
        "pv1".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://pages/checkout-v2.wasm".to_string(),
        page_v2.clone(),
        "pv2".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://pages/checkout-trap.wasm".to_string(),
        bad_page,
        "ptrap".to_string(),
        WasmFaultKind::None,
    );
    let mgr: WasmDynamicManager =
        WasmDynamicManager::new(hub.clone(), Rc::new(registry), WasmSandboxConfig::default());
    assert_eq!(mgr.active_page_version("/checkout"), 0);
    assert_eq!(
        mgr.rollback_page("/checkout", "empty"),
        Err(WasmDynamicError::NoRollbackSnapshot)
    );

    let req_p1: WasmDownloadRequest = WasmDownloadRequest::page(
        "euv-cdn://pages/checkout-v1.wasm".to_string(),
        "/checkout".to_string(),
        1,
    );
    assert_eq!(mgr.load_and_mount(req_p1, "").expect("mount page v1"), 1);
    assert_eq!(mgr.active_page_version("checkout"), 1);
    assert_eq!(
        mgr.dispatch_wasm_event(&page_scope, 1).expect("page event"),
        1
    );

    let req_p2: WasmDownloadRequest = WasmDownloadRequest::page(
        "euv-cdn://pages/checkout-v2.wasm".to_string(),
        "/checkout".to_string(),
        2,
    );
    assert_eq!(mgr.load_and_mount(req_p2, "").expect("mount page v2"), 2);
    assert_eq!(mgr.active_page_version("/checkout"), 2);

    let req_trap: WasmDownloadRequest = WasmDownloadRequest::page(
        "euv-cdn://pages/checkout-trap.wasm".to_string(),
        "/checkout".to_string(),
        3,
    );
    assert!(mgr.load_and_mount(req_trap, "").is_err());
    assert!(matches!(
        mgr.load_state(&page_scope),
        WasmLoadState::RolledBack {
            active_version: 2,
            ..
        }
    ));
    assert_eq!(mgr.active_page_version("/checkout"), 2);

    assert_eq!(
        mgr.rollback_page("/checkout", "manual")
            .expect("rollback v1"),
        1
    );
    assert_eq!(mgr.active_page_version("/checkout"), 1);
    assert_eq!(
        mgr.rollback_page("/checkout", "to-builtin")
            .expect("rollback to built-in"),
        0
    );
    assert!(mgr.rollback_page("/checkout", "no-prior").is_err());
    assert!(mgr.rollback_page("/missing-page", "no-slot").is_err());
    mgr.unmount_page("/missing-page");
    assert_eq!(mgr.active_page_version("/missing-page"), 0);
    mgr.unmount_page("/checkout");
    assert_eq!(mgr.active_page_version("/checkout"), 0);
    assert_eq!(mgr.load_state(&page_scope), WasmLoadState::Idle);

    assert!(
        apply_wasm_bytes(
            Some(&mgr),
            "page:/settings",
            "hot-page-test",
            &page_v1,
            "1.0.0",
            1_000_000,
            "1 KB",
        )
        .is_ok()
    );
    assert_eq!(mgr.active_page_version("/settings"), 1_000_000);
    assert!(
        apply_wasm_bytes(
            Some(&mgr),
            "/about",
            "hot-page-slash",
            &page_v1,
            "1.0.1",
            1_000_001,
            "1 KB",
        )
        .is_ok()
    );
    assert_eq!(mgr.active_page_version("/about"), 1_000_001);
    assert!(
        apply_wasm_bytes(
            Some(&mgr),
            "widget_slot",
            "hot-comp-test",
            &page_v1,
            "1.0.2",
            1_000_002,
            "1 KB",
        )
        .is_ok()
    );
    assert_eq!(hub.component_version("widget_slot"), 1_000_002);
}

#[test]
fn unified_asset_loader_vfs_non_null_and_cross_platform_api_parity() {
    let loader: AssetLoader = AssetLoader::new();
    assert!(!loader.exists(""));
    assert!(loader.load_bytes("").is_err());
    assert!(!loader.exists("missing.txt"));
    assert!(loader.load_bytes("missing.txt").is_err());

    loader.register_embedded("./assets/hello.txt", b"hello-euv".to_vec());
    loader.register_embedded("   ", b"ignored".to_vec());
    assert!(loader.exists("assets/hello.txt"));
    assert_eq!(
        loader
            .load_text("/assets/hello.txt")
            .expect("embedded text"),
        "hello-euv"
    );

    loader.register_embedded("assets/bad.txt", vec![0xff, 0xfe]);
    assert!(loader.load_text("assets/bad.txt").is_err());

    let mut pak_builder: EuvPakWriter = EuvPakWriter::default();
    let _: u64 = pak_builder.add_entry(
        "pak/data.txt",
        b"from-pak",
        EuvPakEntryKind::RawBytes,
        false,
    );
    let pak_bytes: Vec<u8> = pak_builder.finish_bytes().expect("finish pak");
    let pak_mapping: EuvPakMapping = EuvPakMapping::from_bytes(Arc::new(pak_bytes.clone()));
    assert!(pak_mapping.base_non_null().is_some());
    let empty_mapping: EuvPakMapping = EuvPakMapping::from_bytes(Arc::new(Vec::new()));
    assert!(empty_mapping.base_non_null().is_none());

    let archive: EuvPakArchive = EuvPakArchive::from_bytes(Arc::new(pak_bytes)).expect("open pak");
    loader.mount_pak(archive);
    assert!(loader.exists("pak/data.txt"));
    assert_eq!(
        loader.load_text("pak/data.txt").expect("pak text"),
        "from-pak"
    );

    loader.set_base_url("https://cdn.euv.dev/v1/");
    assert_eq!(loader.base_url().as_deref(), Some("https://cdn.euv.dev/v1"));
    loader.set_base_url("   ");
    assert!(loader.base_url().is_none());

    let mut bmp_bytes: Vec<u8> = vec![0u8; 58];
    bmp_bytes[0..2].copy_from_slice(b"BM");
    bmp_bytes[2..6].copy_from_slice(&58_u32.to_le_bytes());
    bmp_bytes[10..14].copy_from_slice(&54_u32.to_le_bytes());
    bmp_bytes[14..18].copy_from_slice(&40_u32.to_le_bytes());
    bmp_bytes[18..22].copy_from_slice(&1_i32.to_le_bytes());
    bmp_bytes[22..26].copy_from_slice(&1_i32.to_le_bytes());
    bmp_bytes[26..28].copy_from_slice(&1_u16.to_le_bytes());
    bmp_bytes[28..30].copy_from_slice(&24_u16.to_le_bytes());
    bmp_bytes[54..57].copy_from_slice(&[0, 0, 255]);
    loader.register_embedded("img/dot.bmp", bmp_bytes);
    let img: ImageAsset = loader.load_image("img/dot.bmp").expect("decode bmp");
    assert_eq!(img.get_buffer().get_width(), 1);
    assert_eq!(img.get_buffer().get_height(), 1);

    let mut wav_bytes: Vec<u8> = Vec::with_capacity(52);
    wav_bytes.extend_from_slice(b"RIFF");
    wav_bytes.extend_from_slice(&44_u32.to_le_bytes());
    wav_bytes.extend_from_slice(b"WAVE");
    wav_bytes.extend_from_slice(b"fmt ");
    wav_bytes.extend_from_slice(&16_u32.to_le_bytes());
    wav_bytes.extend_from_slice(&1_u16.to_le_bytes());
    wav_bytes.extend_from_slice(&1_u16.to_le_bytes());
    wav_bytes.extend_from_slice(&8_000_u32.to_le_bytes());
    wav_bytes.extend_from_slice(&16_000_u32.to_le_bytes());
    wav_bytes.extend_from_slice(&2_u16.to_le_bytes());
    wav_bytes.extend_from_slice(&16_u16.to_le_bytes());
    wav_bytes.extend_from_slice(b"data");
    wav_bytes.extend_from_slice(&8_u32.to_le_bytes());
    for sample in [0_i16, 1000, -1000, 0] {
        wav_bytes.extend_from_slice(&sample.to_le_bytes());
    }
    loader.register_embedded("sfx/beep.wav", wav_bytes);
    let track: AudioTrack = loader.load_audio("sfx/beep.wav").expect("decode wav");
    assert_eq!(track.get_metadata().get_sample_rate_hz(), 8_000);

    #[cfg(not(target_arch = "wasm32"))]
    {
        let root_dir: PathBuf = make_temp_persistence_dir("asset_loader_root");
        fs::create_dir_all(&root_dir).expect("mkdir asset root");
        let local_file: PathBuf = root_dir.join("local.txt");
        fs::write(&local_file, b"from-disk").expect("write local asset");
        loader.set_asset_root(&root_dir);
        assert_eq!(loader.asset_root().as_deref(), Some(root_dir.as_path()));
        assert!(loader.exists("local.txt"));
        assert_eq!(
            loader.load_text("local.txt").expect("load from asset root"),
            "from-disk"
        );
        let direct_path: String = local_file.to_string_lossy().into_owned();
        assert_eq!(
            loader.load_text(&direct_path).expect("load direct path"),
            "from-disk"
        );
        let _: Result<(), io::Error> = fs::remove_dir_all(&root_dir);
    }

    loader.clear();
    assert!(!loader.exists("assets/hello.txt"));
    assert!(!loader.exists("pak/data.txt"));

    let global_loader: &AssetLoader = AssetLoader::global();
    global_loader.register_embedded("global/ping.txt", b"pong".to_vec());
    assert_eq!(
        global_loader
            .load_text("global/ping.txt")
            .expect("global ping"),
        "pong"
    );

    let persistent_kv: KeyValueStore = KeyValueStore::persistent("euv_parity_check");
    assert_eq!(persistent_kv.namespace(), "euv_parity_check");
    let _platform: PlatformKind = PlatformKind::current();
}

#[test]
fn platform_oblivious_unified_audio_platform_kind_and_storage_parity() {
    let all_platforms: [PlatformKind; 14] = [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::Android,
        PlatformKind::HarmonyOs,
        PlatformKind::Wearable,
        PlatformKind::Web,
        PlatformKind::MiniApp,
        PlatformKind::QuickApp,
        PlatformKind::Terminal,
        PlatformKind::TerminalCli,
        PlatformKind::Headless,
    ];
    for kind in all_platforms.into_iter() {
        assert!(!kind.as_str().is_empty());
        assert!(!kind.storage_root_label().is_empty());
        let wide_budget: u64 = kind.default_gpu_pixel_budget(1440.0);
        let compact_budget: u64 = kind.default_gpu_pixel_budget(390.0);
        assert!(wide_budget > 0);
        assert!(compact_budget > 0 && compact_budget <= wide_budget);
    }
    assert!(PlatformKind::MacOs.is_desktop() && !PlatformKind::MacOs.is_mobile());
    assert!(PlatformKind::Ios.is_mobile() && !PlatformKind::Ios.is_desktop());
    assert!(PlatformKind::Android.is_mobile() && !PlatformKind::Android.is_web());
    assert!(PlatformKind::Web.is_web() && !PlatformKind::Web.is_desktop());

    let host: PlatformKind = PlatformKind::current();
    assert!(host.default_gpu_pixel_budget(1280.0) > 0);

    let prev_route: AudioRouteKind = PlatformAudioBridge::audio_route_current();
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::Bluetooth),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_set(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::BuiltInSpeaker
    );
    let _: AudioRouteKind = PlatformAudioBridge::audio_route_set_force(prev_route);

    let capture_cfg: AudioInputConfig = AudioInputConfig::default();
    PlatformAudioBridge::clear_hooks();
    assert!(!PlatformAudioBridge::audio_capture_start(capture_cfg));
    PlatformAudioBridge::audio_capture_enable_fallback_loopback(true);
    assert!(PlatformAudioBridge::audio_capture_start(capture_cfg));
    assert!(PlatformAudioBridge::audio_capture_is_active());
    assert_eq!(
        PlatformAudioBridge::audio_capture_config(),
        Some(capture_cfg.sanitized())
    );
    PlatformAudioBridge::audio_capture_push_fallback_frame(AudioCaptureFrame::new(
        16_000,
        1,
        vec![120_i16, -240_i16, 360_i16, -480_i16],
        1_234,
    ));
    let frame: AudioCaptureFrame = PlatformAudioBridge::audio_capture_read_pcm(2)
        .expect("read ok")
        .expect("captured pcm frame");
    assert_eq!(frame.get_samples_i16(), &vec![120_i16, -240_i16]);
    PlatformAudioBridge::audio_capture_stop();
    assert!(!PlatformAudioBridge::audio_capture_is_active());
    assert_eq!(
        PlatformAudioBridge::audio_capture_read_pcm(0),
        Err(AudioCaptureError::NotStarted)
    );
    PlatformAudioBridge::clear_hooks();

    let started: MonotonicInstant = MonotonicInstant::now();
    let _: f64 = started.elapsed_ms();
    let _: u64 = MonotonicInstant::unix_time_ms();
    let kv: KeyValueStore = KeyValueStore::in_memory("parity_kv");
    assert!(kv.set("k", "v"));
    assert_eq!(kv.get("k").as_deref(), Some("v"));
    let queue: &AssetStreamingQueue = AssetStreamingQueue::global();
    let ticket_id: u64 = queue.enqueue("parity/probe.bin");
    assert!(queue.cancel(ticket_id) || queue.pop_next().is_some());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn real_mounted_app_guest_round_trip_and_full_app_capacity_limits() {
    let cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    assert_eq!(cfg.get_max_wasm_bytes(), 64 * 1024 * 1024);
    assert_eq!(cfg.get_memory_limit_bytes(), 512 * 1024 * 1024);
    assert_eq!(cfg.get_init_fuel(), 4_000_000_000);
    assert_eq!(cfg.get_event_fuel(), 1_000_000_000);
    assert_eq!(cfg.get_tick_fuel(), 1_000_000_000);
    assert_eq!(cfg.get_render_fuel(), 2_000_000_000);
    assert_eq!(cfg.get_snapshot_fuel(), 1_000_000_000);
    assert_eq!(cfg.get_event_buffer_cap(), 1_024);
    assert_eq!(DISPLAY_LIST_MAX_COMMANDS, 524_288);
    assert_eq!(DISPLAY_LIST_MAX_WIRE_BYTES, 64 * 1024 * 1024);
    assert_eq!(GUEST_EVENT_MAX_PAYLOAD_BYTES, 32 * 1024 * 1024);
    assert_eq!(GUEST_SWAP_MAX_STATE_BYTES, 64 * 1024 * 1024);
    assert_eq!(GUEST_SDK_TEXT_CACHE_CAPACITY, 8_192);

    let oversized_wire: Vec<u8> = vec![0u8; DISPLAY_LIST_MAX_WIRE_BYTES + 1];
    let mut unused_dl: DisplayList = DisplayList::default();
    assert_eq!(
        DisplayListWireCodec::decode_into(&oversized_wire, &mut unused_dl),
        Err(GuestAbiError::LimitExceeded {
            kind: ABI_FIELD_DISPLAY_LIST_WIRE,
            actual: DISPLAY_LIST_MAX_WIRE_BYTES + 1,
            limit: DISPLAY_LIST_MAX_WIRE_BYTES,
        })
    );

    let mut measure_cache: GuestTextMeasureCache = GuestTextMeasureCache::default();
    for idx in 0..2_048usize {
        let label: String = format!("full-app-item-{idx}");
        let key: GuestTextMeasureKey = GuestTextMeasureCache::key_for(&label, &[1, 2, 3], 320.0);
        assert!(measure_cache.get(key).is_none());
        measure_cache.insert(key, Size::new(120.0, 20.0));
        assert_eq!(measure_cache.get(key), Some(Size::new(120.0, 20.0)));
    }
    assert_eq!(measure_cache.len(), 2_048);

    GuestSdkHost::native_reset();
    let mut init_desc: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init_desc
        .set_viewport_width(480.0)
        .set_viewport_height(320.0)
        .set_scale_factor(2.0)
        .set_platform_name("headless".to_string())
        .set_locale("en-US".to_string())
        .set_app_version("0.75.0".to_string())
        .set_host_version("0.75.0".to_string());
    let init_json: Vec<u8> = init_desc.encode_json().expect("encode init");
    let init_ptr: i32 = GuestSdkHost::alloc(init_json.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr, &init_json));
    assert_eq!(
        GuestSdkHost::init_app::<RealMountedAppGuest>(init_ptr, init_json.len() as i32),
        GUEST_SDK_STATUS_OK
    );

    let slot_ptr: i32 = GuestSdkHost::alloc(8, 4);
    assert_eq!(
        GuestSdkHost::render::<RealMountedAppGuest>(480.0, 320.0, 2.0, slot_ptr, slot_ptr + 4),
        GUEST_RENDER_STATUS_OK as i32
    );
    let dl_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr).expect("dl ptr");
    let dl_len: u32 = GuestSdkHost::native_read_u32(slot_ptr + 4).expect("dl len");
    let dl_raw: Vec<u8> =
        GuestSdkHost::native_read_bytes(dl_ptr as i32, dl_len as usize).expect("dl raw");
    let mut decoded_dl: DisplayList = DisplayList::default();
    DisplayListWireCodec::decode_into(&dl_raw, &mut decoded_dl).expect("decode real app dl");
    let mut found_route_init: bool = false;
    let mut found_count_init: bool = false;
    let mut btn_rect_opt: Option<Rect> = None;
    for cmd in decoded_dl.get_commands().iter() {
        match cmd {
            DrawCommand::TextRun { text, .. } => {
                if text == "Route: /overview" {
                    found_route_init = true;
                } else if text == "Count: 0" {
                    found_count_init = true;
                }
            }
            DrawCommand::FillRoundedRect { rect, color, .. }
                if *color == Color::new(24, 24, 27, 255) =>
            {
                btn_rect_opt = Some(*rect);
            }
            _ => {}
        }
    }
    assert!(found_route_init);
    assert!(found_count_init);
    let btn_rect: Rect =
        btn_rect_opt.expect("real mounted button rect must appear in display list");

    let click_x: f32 = btn_rect.get_x() + btn_rect.get_width() * 0.5;
    let click_y: f32 = btn_rect.get_y() + btn_rect.get_height() * 0.5;
    let click_events: [GuestHostEvent; 3] = [
        GuestHostEvent::Window(WindowEvent::PointerMove(
            WindowId::new(1),
            PointerEvent::mouse(click_x, click_y),
        )),
        GuestHostEvent::Window(WindowEvent::PointerDown(
            WindowId::new(1),
            PointerEvent::mouse(click_x, click_y),
        )),
        GuestHostEvent::Window(WindowEvent::PointerUp(
            WindowId::new(1),
            PointerEvent::mouse(click_x, click_y),
        )),
    ];
    for ev in click_events.into_iter() {
        let mut ev_wire: Vec<u8> = Vec::new();
        GuestHostEventCodec::encode(&ev, &mut ev_wire).expect("encode event");
        let ev_ptr: i32 = GuestSdkHost::alloc(ev_wire.len() as i32, 4);
        assert!(GuestSdkHost::native_write_bytes(ev_ptr, &ev_wire));
        assert_eq!(
            GuestSdkHost::handle_event::<RealMountedAppGuest>(ev_ptr, ev_wire.len() as i32),
            GUEST_SDK_STATUS_OK
        );
    }
    let tick_out: GuestTickOutcome = GuestTickOutcome::unpack_u64(GuestSdkHost::tick_ns::<
        RealMountedAppGuest,
    >(16_000_000, 16_000_000));
    assert!(tick_out.needs_render());
    assert_eq!(
        GuestSdkHost::render::<RealMountedAppGuest>(480.0, 320.0, 2.0, slot_ptr, slot_ptr + 4),
        GUEST_RENDER_STATUS_OK as i32
    );
    let dl2_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr).expect("dl2 ptr");
    let dl2_len: u32 = GuestSdkHost::native_read_u32(slot_ptr + 4).expect("dl2 len");
    let dl2_raw: Vec<u8> =
        GuestSdkHost::native_read_bytes(dl2_ptr as i32, dl2_len as usize).expect("dl2 raw");
    let mut decoded_dl2: DisplayList = DisplayList::default();
    DisplayListWireCodec::decode_into(&dl2_raw, &mut decoded_dl2).expect("decode updated dl");
    let mut saw_dashboard: bool = false;
    let mut saw_count_one: bool = false;
    for cmd in decoded_dl2.get_commands().iter() {
        if let DrawCommand::TextRun { text, .. } = cmd {
            if text == "Route: /dashboard" {
                saw_dashboard = true;
            } else if text == "Count: 1" {
                saw_count_one = true;
            }
        }
    }
    assert!(saw_dashboard);
    assert!(saw_count_one);

    assert_eq!(
        GuestSdkHost::snapshot_state::<RealMountedAppGuest>(slot_ptr, slot_ptr + 4),
        GUEST_SDK_STATUS_OK
    );
    let snap_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr).expect("snap ptr");
    let snap_len: u32 = GuestSdkHost::native_read_u32(slot_ptr + 4).expect("snap len");
    let snap_raw: Vec<u8> =
        GuestSdkHost::native_read_bytes(snap_ptr as i32, snap_len as usize).expect("snap raw");
    GuestSdkHost::shutdown::<RealMountedAppGuest>();

    GuestSdkHost::native_reset();
    let init_ptr2: i32 = GuestSdkHost::alloc(init_json.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr2, &init_json));
    assert_eq!(
        GuestSdkHost::init_app::<RealMountedAppGuest>(init_ptr2, init_json.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    let rest_ptr: i32 = GuestSdkHost::alloc(snap_raw.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(rest_ptr, &snap_raw));
    assert_eq!(
        GuestSdkHost::restore_state::<RealMountedAppGuest>(rest_ptr, snap_raw.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    let slot_ptr2: i32 = GuestSdkHost::alloc(8, 4);
    assert_eq!(
        GuestSdkHost::render::<RealMountedAppGuest>(480.0, 320.0, 2.0, slot_ptr2, slot_ptr2 + 4),
        GUEST_RENDER_STATUS_OK as i32
    );
    let dl3_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr2).expect("dl3 ptr");
    let dl3_len: u32 = GuestSdkHost::native_read_u32(slot_ptr2 + 4).expect("dl3 len");
    let dl3_raw: Vec<u8> =
        GuestSdkHost::native_read_bytes(dl3_ptr as i32, dl3_len as usize).expect("dl3 raw");
    let mut decoded_dl3: DisplayList = DisplayList::default();
    DisplayListWireCodec::decode_into(&dl3_raw, &mut decoded_dl3).expect("decode restored dl");
    let restored_has_count_one: bool = decoded_dl3.get_commands().iter().any(
        |cmd: &DrawCommand| matches!(cmd, DrawCommand::TextRun { text, .. } if text == "Count: 1"),
    );
    assert!(restored_has_count_one);
    GuestSdkHost::shutdown::<RealMountedAppGuest>();
    GuestSdkHost::native_reset();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn full_app_guest_multi_viewport_resize_and_text_cache_e2e() {
    GuestSdkHost::native_reset();
    let mut init_desc: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init_desc
        .set_viewport_width(360.0)
        .set_viewport_height(800.0)
        .set_scale_factor(3.0)
        .set_platform_name("android".to_string())
        .set_locale("en-US".to_string())
        .set_app_version("0.75.0".to_string())
        .set_host_version("0.75.0".to_string());
    let init_json: Vec<u8> = init_desc.encode_json().expect("encode mobile init");
    let init_ptr: i32 = GuestSdkHost::alloc(init_json.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr, &init_json));
    assert_eq!(
        GuestSdkHost::init_app::<RealMountedAppGuest>(init_ptr, init_json.len() as i32),
        GUEST_SDK_STATUS_OK
    );

    let slot_ptr: i32 = GuestSdkHost::alloc(8, 4);
    let viewports: [(f32, f32, f32); 3] = [
        (360.0, 800.0, 3.0),
        (1440.0, 900.0, 2.0),
        (390.0, 844.0, 3.0),
    ];
    for (vp_w, vp_h, scale) in viewports.into_iter() {
        let resize_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::Resized(
            WindowId::new(1),
            vp_w as u32,
            vp_h as u32,
            scale,
        ));
        let mut wire: Vec<u8> = Vec::new();
        GuestHostEventCodec::encode(&resize_ev, &mut wire).expect("encode resize");
        let ev_ptr: i32 = GuestSdkHost::alloc(wire.len() as i32, 4);
        assert!(GuestSdkHost::native_write_bytes(ev_ptr, &wire));
        assert_eq!(
            GuestSdkHost::handle_event::<RealMountedAppGuest>(ev_ptr, wire.len() as i32),
            GUEST_SDK_STATUS_OK
        );
        let safe_ev: GuestHostEvent = GuestHostEvent::System(SystemEvent::SafeAreaChanged(
            SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
        ));
        let mut safe_wire: Vec<u8> = Vec::new();
        GuestHostEventCodec::encode(&safe_ev, &mut safe_wire).expect("encode safe area");
        let safe_ptr: i32 = GuestSdkHost::alloc(safe_wire.len() as i32, 4);
        assert!(GuestSdkHost::native_write_bytes(safe_ptr, &safe_wire));
        assert_eq!(
            GuestSdkHost::handle_event::<RealMountedAppGuest>(safe_ptr, safe_wire.len() as i32),
            GUEST_SDK_STATUS_OK
        );
        assert_eq!(
            GuestSdkHost::render::<RealMountedAppGuest>(vp_w, vp_h, scale, slot_ptr, slot_ptr + 4),
            GUEST_RENDER_STATUS_OK as i32
        );
        let dl_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr).expect("dl ptr");
        let dl_len: u32 = GuestSdkHost::native_read_u32(slot_ptr + 4).expect("dl len");
        let dl_raw: Vec<u8> =
            GuestSdkHost::native_read_bytes(dl_ptr as i32, dl_len as usize).expect("dl raw");
        let mut dl: DisplayList = DisplayList::default();
        DisplayListWireCodec::decode_into(&dl_raw, &mut dl).expect("decode resized dl");
        assert!(!dl.get_commands().is_empty());
        let blur_cnt: usize = dl
            .get_commands()
            .iter()
            .filter(|cmd: &&DrawCommand| {
                matches!(cmd, DrawCommand::BoxShadow { shadow, .. } if shadow.get_blur_radius() > 0.0)
            })
            .count();
        assert_eq!(blur_cnt, 0);
    }

    GuestSdkHost::shutdown::<RealMountedAppGuest>();
    GuestSdkHost::native_reset();
}

#[test]
fn guest_bridge_storage_protocol_window_commands_clipboard_and_unconditional_apis() {
    let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let mut bridge: AppGuestHostBridge =
        AppGuestHostBridge::with_host_services(storage.clone(), false, 2.0);
    assert!(bridge.now_unix_ms() > 0);
    let t1: u64 = bridge.now_monotonic_ns();
    let t2: u64 = bridge.now_monotonic_ns();
    assert!(t2 >= t1);

    let set_wire: Vec<u8> = crate::storage::encode_guest_storage_op(
        crate::storage::KV_GUEST_STORAGE_OP_SET,
        "prefs:theme",
        "dark",
    );
    let set_id: u64 = bridge.storage_op(&set_wire);
    assert!(set_id > 0);
    assert_eq!(storage.get("prefs:theme").as_deref(), Some("dark"));

    let get_wire: Vec<u8> = crate::storage::encode_guest_storage_op(
        crate::storage::KV_GUEST_STORAGE_OP_GET,
        "prefs:theme",
        "",
    );
    let get_id: u64 = bridge.storage_op(&get_wire);
    assert!(get_id > set_id);

    let del_wire: Vec<u8> = crate::storage::encode_guest_storage_op(
        crate::storage::KV_GUEST_STORAGE_OP_REMOVE,
        "prefs:theme",
        "",
    );
    let del_id: u64 = bridge.storage_op(&del_wire);
    assert!(del_id > get_id);
    assert!(storage.get("prefs:theme").is_none());

    let _: Result<(), PlatformError> = storage.set("prefs:k2", "v2");
    let clr_wire: Vec<u8> = crate::storage::encode_guest_storage_op(
        crate::storage::KV_GUEST_STORAGE_OP_CLEAR,
        "prefs:",
        "",
    );
    let clr_id: u64 = bridge.storage_op(&clr_wire);
    assert!(clr_id > del_id);
    assert!(storage.get("prefs:k2").is_none());

    bridge.log(0, "guest-trace");
    bridge.log(1, "guest-debug");
    bridge.log(2, "guest-parity-log");
    bridge.log(3, "guest-warn");
    bridge.log(99, "guest-error");
    let all_cursors: [CursorIcon; 14] = [
        CursorIcon::Default,
        CursorIcon::Pointer,
        CursorIcon::Text,
        CursorIcon::Crosshair,
        CursorIcon::Move,
        CursorIcon::NotAllowed,
        CursorIcon::EwResize,
        CursorIcon::NsResize,
        CursorIcon::ColResize,
        CursorIcon::RowResize,
        CursorIcon::EResize,
        CursorIcon::WResize,
        CursorIcon::Grab,
        CursorIcon::Grabbing,
    ];
    for icon in all_cursors.into_iter() {
        let code: u32 = AppGuestHostBridge::cursor_icon_to_code(icon);
        assert_eq!(AppGuestHostBridge::cursor_code_to_icon(code), icon);
    }
    assert_eq!(
        AppGuestHostBridge::cursor_code_to_icon(999),
        CursorIcon::Default
    );
    bridge.set_cursor(AppGuestHostBridge::cursor_icon_to_code(CursorIcon::Pointer));
    bridge.set_ime_rect(Rect::new(12.0, 24.0, 140.0, 32.0));
    let title_cmd: Vec<u8> = AppGuestHostBridge::encode_window_command(&WindowCommand::SetTitle(
        WindowId::new(1),
        "Guest Window".to_string(),
    ))
    .expect("encode title");
    assert_eq!(bridge.push_window_command(&title_cmd), 0);
    let size_cmd: Vec<u8> = AppGuestHostBridge::encode_window_command(&WindowCommand::SetSize(
        WindowId::new(1),
        800,
        600,
    ))
    .expect("encode size");
    assert_eq!(bridge.push_window_command(&size_cmd), 0);
    let fs_cmd: Vec<u8> = AppGuestHostBridge::encode_window_command(&WindowCommand::SetFullscreen(
        WindowId::new(1),
        FullscreenMode::Borderless,
    ))
    .expect("encode fullscreen");
    assert_eq!(bridge.push_window_command(&fs_cmd), 0);
    let fs_win_cmd: Vec<u8> = AppGuestHostBridge::encode_window_command(
        &WindowCommand::SetFullscreen(WindowId::new(1), FullscreenMode::Windowed),
    )
    .expect("encode fullscreen windowed");
    assert_eq!(bridge.push_window_command(&fs_win_cmd), 0);
    let fs_excl_cmd: Vec<u8> = AppGuestHostBridge::encode_window_command(
        &WindowCommand::SetFullscreen(WindowId::new(1), FullscreenMode::Exclusive),
    )
    .expect("encode fullscreen exclusive");
    assert_eq!(bridge.push_window_command(&fs_excl_cmd), 0);
    let max_cmd: Vec<u8> =
        AppGuestHostBridge::encode_window_command(&WindowCommand::ToggleMaximize(WindowId::new(1)))
            .expect("encode toggle maximize");
    assert_eq!(bridge.push_window_command(&max_cmd), 0);
    let close_cmd: Vec<u8> =
        AppGuestHostBridge::encode_window_command(&WindowCommand::Close(WindowId::new(1)))
            .expect("encode close");
    assert_eq!(bridge.push_window_command(&close_cmd), 0);
    let redraw_cmd: Vec<u8> =
        AppGuestHostBridge::encode_window_command(&WindowCommand::RequestRedraw(WindowId::new(1)))
            .expect("encode redraw");
    assert_eq!(bridge.push_window_command(&redraw_cmd), 0);
    assert!(
        AppGuestHostBridge::encode_window_command(&WindowCommand::SetVisible(
            WindowId::new(1),
            true
        ))
        .is_none()
    );
    assert_eq!(bridge.push_window_command(&[]), 1);
    assert_eq!(bridge.push_window_command(&[1, 0]), 1);
    assert_eq!(bridge.push_window_command(&[1, 5, 0, 0, 0, b'a']), 1);
    assert_eq!(bridge.push_window_command(&[2, 1, 2]), 1);
    assert_eq!(bridge.push_window_command(&[3]), 1);
    assert_eq!(bridge.push_window_command(&[99]), 1);

    let cmds: Vec<WindowCommand> = bridge.drain_pending_window_commands();
    assert_eq!(cmds.len(), 10);
    assert!(matches!(
        cmds[0],
        WindowCommand::SetCursor(_, CursorIcon::Pointer)
    ));
    assert!(matches!(cmds[1], WindowCommand::SetIme(_, true, _)));
    assert!(matches!(&cmds[2], WindowCommand::SetTitle(_, title) if title == "Guest Window"));
    assert!(matches!(cmds[3], WindowCommand::SetSize(_, 800, 600)));
    assert!(matches!(
        cmds[4],
        WindowCommand::SetFullscreen(_, FullscreenMode::Borderless)
    ));
    assert!(matches!(
        cmds[5],
        WindowCommand::SetFullscreen(_, FullscreenMode::Windowed)
    ));
    assert!(matches!(
        cmds[6],
        WindowCommand::SetFullscreen(_, FullscreenMode::Exclusive)
    ));
    assert!(matches!(cmds[7], WindowCommand::ToggleMaximize(_)));
    assert!(matches!(cmds[8], WindowCommand::Close(_)));
    assert!(matches!(cmds[9], WindowCommand::RequestRedraw(_)));

    let host_wid: WindowId = WindowId::new(42);
    let rebind_cases: Vec<WindowCommand> = vec![
        WindowCommand::SetTitle(WindowId::new(1), "T".to_string()),
        WindowCommand::SetSize(WindowId::new(1), 640, 480),
        WindowCommand::SetPosition(WindowId::new(1), 10, 20),
        WindowCommand::SetResizable(WindowId::new(1), true),
        WindowCommand::SetDecorations(WindowId::new(1), false),
        WindowCommand::SetAlwaysOnTop(WindowId::new(1), true),
        WindowCommand::SetFullscreen(WindowId::new(1), FullscreenMode::Borderless),
        WindowCommand::ToggleMaximize(WindowId::new(1)),
        WindowCommand::SetVisible(WindowId::new(1), true),
        WindowCommand::SetCursor(WindowId::new(1), CursorIcon::Grab),
        WindowCommand::SetIme(WindowId::new(1), true, Rect::new(1.0, 2.0, 30.0, 12.0)),
        WindowCommand::SetStatusBarStyle(WindowId::new(1), StatusBarStyle::default()),
        WindowCommand::SetPointerLock(WindowId::new(1), true),
        WindowCommand::RequestRedraw(WindowId::new(1)),
        WindowCommand::SetRenderMode(WindowId::new(1), RenderMode::default()),
        WindowCommand::Close(WindowId::new(1)),
    ];
    for cmd in rebind_cases.into_iter() {
        let rebound: WindowCommand = App::rebind_window_command_id(cmd, host_wid);
        match rebound {
            WindowCommand::SetTitle(id, _)
            | WindowCommand::SetSize(id, _, _)
            | WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetFullscreen(id, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
            | WindowCommand::SetPointerLock(id, _)
            | WindowCommand::SetIme(id, _, _)
            | WindowCommand::SetStatusBarStyle(id, _)
            | WindowCommand::RequestRedraw(id)
            | WindowCommand::SetRenderMode(id, _)
            | WindowCommand::Close(id) => assert_eq!(id, host_wid),
        }
    }

    SystemCapabilities::cache_clipboard_text("clipboard-parity");
    let clip_id: u64 = bridge.clipboard_read();
    assert!(clip_id > 0);
    let aud_id: u64 = bridge.audio_op(&[1, 2, 3]);
    assert!(aud_id > 0);
    assert_eq!(bridge.audio_op(&[]), 0);
    assert_eq!(bridge.notify(b"Alert\0Body"), 0);
    assert_eq!(bridge.notify(b"PlainAlert"), 0);
    assert_eq!(bridge.notify(&[0xff, 0xfe]), 1);
    assert_eq!(bridge.notify(&[]), 1);
    for haptic_code in 0..=7u32 {
        bridge.haptic(haptic_code);
    }
    bridge.set_scale_factor(3.0);
    assert_eq!(bridge.register_image(0, 1, vec![0; 4]), 0);
    let img_id: u64 = bridge.register_image(1, 1, vec![255, 0, 0, 255]);
    assert!(img_id > 0);
    assert_eq!(bridge.storage_op(&[4]), bridge.storage_op(&[4]) - 1);
    assert_eq!(bridge.storage_op(&[4, 2, 0]), 0);
    assert_eq!(bridge.storage_op(&[4, 10, 0, 0, 0, b'a']), 0);
    assert_eq!(bridge.storage_op(&[1, 1]), 0);
    assert_eq!(bridge.storage_op(&[2, 1, 0, 0, 0, b'k', 1, 0]), 0);
    assert_eq!(
        crate::storage::encode_guest_storage_op(99, "k", "v"),
        Vec::<u8>::new()
    );
    assert_eq!(
        crate::storage::encode_guest_storage_op(crate::storage::KV_GUEST_STORAGE_OP_CLEAR, "", ""),
        vec![crate::storage::KV_GUEST_STORAGE_OP_CLEAR]
    );

    let all_platforms: [PlatformKind; 14] = [
        PlatformKind::Web,
        PlatformKind::Android,
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::HarmonyOs,
        PlatformKind::Wearable,
        PlatformKind::MiniApp,
        PlatformKind::QuickApp,
        PlatformKind::Terminal,
        PlatformKind::TerminalCli,
        PlatformKind::Headless,
    ];
    for kind in all_platforms.into_iter() {
        PlatformKind::set_guest_host_platform(kind);
        assert_eq!(PlatformKind::current(), kind);
        let _: bool = kind.is_mobile();
        let _: bool = kind.is_desktop();
        let _: bool = kind.is_web();
    }
    PlatformKind::clear_guest_host_platform();

    let kv_dir: PathBuf = make_temp_persistence_dir("kv_native_parity");
    let kv: KeyValueStore = KeyValueStore::with_dir("parity/ns..test", kv_dir.clone());
    assert!(kv.set("alpha", "123"));
    assert_eq!(kv.get("alpha").as_deref(), Some("123"));
    assert_eq!(kv.remove("alpha").as_deref(), Some("123"));
    assert!(kv.get("alpha").is_none());
    assert!(kv.set("beta", "456"));
    kv.clear();
    assert!(kv.get("beta").is_none());
    let kv_mem: KeyValueStore = KeyValueStore::in_memory("mem-parity");
    assert!(kv_mem.set("m1", "v1"));
    assert_eq!(kv_mem.get("m1").as_deref(), Some("v1"));
    assert_eq!(kv_mem.remove("m1").as_deref(), Some("v1"));
    kv_mem.clear();
    let kv_default_ns: KeyValueStore = KeyValueStore::with_dir("...", kv_dir.clone());
    assert!(kv_default_ns.set("k", "v"));
    let bad_path: PathBuf = kv_dir.join("corrupt.json");
    let _: Result<(), io::Error> = fs::write(&bad_path, "{not-valid-json");
    assert!(crate::storage::load_kv_entries_from_file(&bad_path).is_empty());
    let _: PathBuf = crate::storage::resolve_platform_kv_dir();
    let _: Result<(), io::Error> = fs::remove_dir_all(&kv_dir);
    let _: String = App::resolve_guest_host_locale("");
    let _: String = App::resolve_guest_host_locale("en_US");

    let events: Vec<GuestHostEvent> = bridge.drain_pending_host_events();
    assert!(events.iter().any(|ev: &GuestHostEvent| matches!(
        ev,
        GuestHostEvent::StorageResult { op_id, ok: true, payload }
            if *op_id == get_id && payload.as_slice() == b"dark"
    )));
    assert!(events.iter().any(|ev: &GuestHostEvent| matches!(
        ev,
        GuestHostEvent::ClipboardData { request_id, .. } if *request_id == clip_id
    )));
    assert!(events.iter().any(|ev: &GuestHostEvent| matches!(
        ev,
        GuestHostEvent::AudioEvent { handle, kind: 1, .. } if *handle == aud_id
    )));

    let _: &ResourceIsolationPool = ResourceIsolationPool::global();
    assert_eq!(SystemFontInfo::web_font_readback_count(), 0);
    assert_eq!(SystemFontInfo::web_font_gpu_strip_batch_count(), 0);
    let _: ThemeMode = GpuFrameSubmission::detect_linux_system_theme();
    let _: u32 = BAND_WORKER_SPIN_LIMIT_ACTIVE;
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_sdk_host_render_reentrant_host_measure_text_and_alloc_never_panics() {
    GuestSdkHost::native_reset();
    let init: GuestHostInit = sample_host_init("0.75.3");
    let init_json: Vec<u8> = init.encode_json().expect("init json");
    let init_ptr: i32 = GuestSdkHost::alloc(init_json.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr, &init_json));
    assert_eq!(
        GuestSdkHost::init_app::<ReentrantMeasureGuest>(init_ptr, init_json.len() as i32),
        GUEST_SDK_STATUS_OK
    );

    let ev: GuestHostEvent =
        GuestHostEvent::System(SystemEvent::LocaleChanged("zh-CN".to_string()));
    let mut ev_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(&ev, &mut ev_wire).expect("encode event");
    let ev_ptr: i32 = GuestSdkHost::alloc(ev_wire.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(ev_ptr, &ev_wire));
    assert_eq!(
        GuestSdkHost::handle_event::<ReentrantMeasureGuest>(ev_ptr, ev_wire.len() as i32),
        GUEST_SDK_STATUS_OK
    );

    let _: u64 = GuestSdkHost::tick::<ReentrantMeasureGuest>(1.0 / 60.0, 16.0, 0);

    let slot_ptr: i32 = GuestSdkHost::alloc(8, 4);
    assert_eq!(
        GuestSdkHost::render::<ReentrantMeasureGuest>(390.0, 844.0, 2.0, slot_ptr, slot_ptr + 4),
        GUEST_RENDER_STATUS_OK as i32
    );

    let snap_slot: i32 = GuestSdkHost::alloc(8, 4);
    assert_eq!(
        GuestSdkHost::snapshot_state::<ReentrantMeasureGuest>(snap_slot, snap_slot + 4),
        GUEST_SDK_STATUS_OK
    );
    let snap_ptr: u32 = GuestSdkHost::native_read_u32(snap_slot).expect("snap ptr");
    let snap_len: u32 = GuestSdkHost::native_read_u32(snap_slot + 4).expect("snap len");
    assert!(snap_len > 0);
    assert_eq!(
        GuestSdkHost::restore_state::<ReentrantMeasureGuest>(snap_ptr as i32, snap_len as i32),
        GUEST_SDK_STATUS_OK
    );

    let (entries, _, misses): (usize, u64, u64) = GuestSdkHost::text_measure_cache_stats();
    assert!(entries >= 5);
    assert!(misses >= 5);
    GuestSdkHost::shutdown::<ReentrantMeasureGuest>();
    GuestSdkHost::native_reset();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn no_auto_rollback_preserves_active_version_and_supports_manual_history_switch() {
    let default_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    assert!(!default_cfg.get_auto_rollback());
    let manual_cfg: GuestRuntimeConfig = default_cfg;
    assert!(!manual_cfg.get_auto_rollback());
    let temp_dir: PathBuf = make_temp_persistence_dir("no_auto_rb_history");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 2,
        ..WasmGuestSpec::default()
    });
    let sha_v1: String = sha256_hex(&wasm_v1);
    let wasm_v2: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 8,
        ..WasmGuestSpec::default()
    });
    let sha_v2: String = sha256_hex(&wasm_v2);
    let wasm_v3: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 16,
        ..WasmGuestSpec::default()
    });
    let sha_v3: String = sha256_hex(&wasm_v3);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source(
            "0.75.1",
            &sha_v1,
            "",
            GUEST_SOURCE_GITHUB,
            "euv-dev/euv",
            &wasm_v1,
        )
        .expect("record v1");
    let _: GuestPersistenceMetadata = store
        .record_active_with_source(
            "0.75.2",
            &sha_v2,
            "",
            GUEST_SOURCE_PROXY,
            "http://127.0.0.1:8787",
            &wasm_v2,
        )
        .expect("record v2");
    let _: GuestPersistenceMetadata = store
        .record_active_with_source(
            "0.75.3",
            &sha_v3,
            "",
            GUEST_SOURCE_GITHUB,
            "euv-dev/euv",
            &wasm_v3,
        )
        .expect("record v3");
    let history: Vec<GuestVersionHistoryEntry> = store.list_versions().expect("list versions");
    assert_eq!(history.len(), 3);
    assert_eq!(history[0].get_version(), "0.75.3");
    assert!(history[0].get_active());
    assert_eq!(history[1].get_version(), "0.75.2");
    assert_eq!(history[1].get_source(), GUEST_SOURCE_PROXY);
    assert!(!history[1].get_active());
    assert_eq!(history[2].get_version(), "0.75.1");
    assert!(!history[2].get_active());
    for _ in 0..5 {
        let decision: GuestBootDecision = store
            .prepare_cold_start_with_policy("0.75.0", None, false)
            .expect("cold start never auto rolls back");
        assert!(matches!(
            decision,
            GuestBootDecision::LoadActive { ref version, ref sha256, .. }
                if version == "0.75.3" && sha256 == &sha_v3
        ));
    }
    let retired_when_builtin_newer: GuestBootDecision = store
        .prepare_cold_start("9.9.9", None)
        .expect("cold start retires older active when builtin is newer");
    assert_eq!(retired_when_builtin_newer, GuestBootDecision::UseBuiltin);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source(
            "0.75.3",
            &sha_v3,
            "",
            GUEST_SOURCE_GITHUB,
            "euv-dev/euv",
            &wasm_v3,
        )
        .expect("restore v3 after retirement check");
    let trap_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        trap_in_render: true,
        ..WasmGuestSpec::default()
    });
    let mut mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(manual_cfg).with_persistence(store.clone());
    mgr.load_initial(
        wasm_v1.clone(),
        "0.75.1".to_string(),
        Some(&sha_v1),
        None,
        &sample_host_init("0.75.1"),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("load v1");
    let trap_spec_ok: WasmGuestSpec = WasmGuestSpec {
        extra_padding: 20,
        trap_in_event: true,
        ..WasmGuestSpec::default()
    };
    let trap_ev_wasm: Vec<u8> = build_guest_wasm_module(&trap_spec_ok);
    mgr.stage_wasm_bytes_async(trap_ev_wasm, "0.75.4".to_string(), None, None)
        .expect("stage trap_ev");
    for _ in 0..200 {
        if mgr.poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr
        .commit_staged_swap(
            &sample_host_init("0.75.4"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(128.0, 128.0),
            1.0,
        )
        .expect("commit trap_ev");
    assert!(
        mgr.handle_event(&GuestHostEvent::System(SystemEvent::Appear))
            .is_err()
    );
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("0.75.1")
    );
    assert!(mgr.last_error().is_some());
    let _: Vec<u8> = trap_wasm;
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(mgr));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.75.0".to_string());
    ctrl.set_download_dir(temp_dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let switched: ReleaseUpdateSnapshot = ctrl
        .switch_to_version(&sha_v1)
        .expect("manual switch to historical v1");
    assert_eq!(switched.effective_version(), "0.75.1");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &sample_host_init("0.75.1"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(128.0, 128.0),
            1.0,
        )
        .expect("commit switched v1");
    let after_cold: GuestBootDecision = store
        .prepare_cold_start_with_policy("0.75.0", None, false)
        .expect("cold start after manual switch");
    assert!(matches!(
        after_cold,
        GuestBootDecision::LoadActive { ref version, ref sha256, .. }
            if version == "0.75.1" && sha256 == &sha_v1
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn default_auto_rollback_recovers_from_runtime_trap_and_cold_start_crash_loop() {
    let mut auto_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    assert!(!auto_cfg.get_auto_rollback());
    let _: &mut GuestRuntimeConfig = auto_cfg.set_auto_rollback(true);
    let temp_dir: PathBuf = make_temp_persistence_dir("default_auto_rb");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let wasm_lkg: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 4,
        ..WasmGuestSpec::default()
    });
    let sha_lkg: String = sha256_hex(&wasm_lkg);
    let wasm_trap: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 12,
        trap_in_event: true,
        ..WasmGuestSpec::default()
    });
    let sha_trap: String = sha256_hex(&wasm_trap);
    let mut mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(auto_cfg).with_persistence(store.clone());
    mgr.load_initial(
        wasm_lkg.clone(),
        "1.1.0".to_string(),
        Some(&sha_lkg),
        None,
        &sample_host_init("1.1.0"),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("load lkg");
    let _: GuestPersistenceMetadata = store
        .record_active("1.1.0", &sha_lkg, "", &wasm_lkg)
        .expect("persist lkg");
    store.confirm_healthy(&sha_lkg).expect("confirm lkg");
    mgr.stage_wasm_bytes_async(wasm_trap.clone(), "1.2.0".to_string(), Some(sha_trap), None)
        .expect("stage trap");
    for _ in 0..200 {
        if mgr.poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr
        .commit_staged_swap(
            &sample_host_init("1.2.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(128.0, 128.0),
            1.0,
        )
        .expect("commit trap");
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("1.2.0")
    );
    assert!(
        mgr.handle_event(&GuestHostEvent::System(SystemEvent::Appear))
            .is_err()
    );
    assert_eq!(
        mgr.active_runtime().map(GuestAppRuntime::get_version),
        Some("1.1.0")
    );
    let wasm_loop: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 24,
        ..WasmGuestSpec::default()
    });
    let sha_loop: String = sha256_hex(&wasm_loop);
    let _: GuestPersistenceMetadata = store
        .record_active("1.3.0", &sha_loop, "", &wasm_loop)
        .expect("persist crash loop candidate");
    for _ in 0..GUEST_MAX_BOOT_ATTEMPTS {
        let attempt: GuestBootDecision = store
            .prepare_cold_start_with_policy("1.0.0", None, true)
            .expect("boot attempt within budget");
        assert!(matches!(
            attempt,
            GuestBootDecision::LoadActive { ref version, ref sha256, .. }
                if version == "1.3.0" && sha256 == &sha_loop
        ));
    }
    let recovered: GuestBootDecision = store
        .prepare_cold_start_with_policy("1.0.0", None, true)
        .expect("crash loop rollback");
    assert!(matches!(
        recovered,
        GuestBootDecision::LoadLkg {
            ref version,
            ref sha256,
            ref quarantined_sha256,
            ..
        } if version == "1.1.0"
            && sha256 == &sha_lkg
            && quarantined_sha256.as_deref() == Some(sha_loop.as_str())
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn unified_proxy_and_github_sources_drive_same_full_app_guest_hot_swap_and_history() {
    let temp_dir: PathBuf = make_temp_persistence_dir("unified_proxy_guest");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default()).with_persistence(store),
    ));
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    hub.bind_guest_hot_swap(Rc::clone(&mgr_rc));

    let proxy_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 24,
        ..WasmGuestSpec::default()
    });
    let proxy_sha: String = sha256_hex(&proxy_wasm);
    let signing_key: &[u8] = b"unified-proxy-test-key";
    let mut art: BlobArtifact = BlobArtifact::new(
        "app".to_string(),
        "0.76.0".to_string(),
        proxy_sha.clone(),
        proxy_wasm.len() as u64,
        ArtifactKind::WasmComponent,
    );
    let _: &mut BlobArtifact = art
        .set_min_host_abi(GUEST_APP_ABI_VERSION)
        .set_max_host_abi(GUEST_APP_ABI_VERSION)
        .set_entrypoint(GUEST_EXPORT_ABI_VERSION.to_string());
    let mut artifacts: BTreeMap<String, BlobArtifact> = BTreeMap::new();
    let _: Option<BlobArtifact> = artifacts.insert("app@0.76.0".to_string(), art);
    let mut route_manifest: RouteManifest =
        RouteManifest::new("/".to_string(), "app@0.76.0".to_string());
    let mut transitive: BTreeSet<String> = BTreeSet::new();
    let _: bool = transitive.insert(proxy_sha.clone());
    let _: &mut RouteManifest = route_manifest.set_transitive_hashes(transitive);
    let mut routes: BTreeMap<String, RouteManifest> = BTreeMap::new();
    let _: Option<RouteManifest> = routes.insert("/".to_string(), route_manifest);
    let track: String = ReleaseManifest::default_track_for(
        GUEST_APP_ABI_VERSION,
        DeliveryChannelMode::WasmComponent,
    );
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "euv-showcase".to_string(),
        "prod".to_string(),
        track,
        1,
        DeliveryChannelMode::WasmComponent,
    );
    let _: &mut ReleaseManifest = manifest
        .set_min_host_abi(GUEST_APP_ABI_VERSION)
        .set_max_host_abi(GUEST_APP_ABI_VERSION)
        .set_artifacts(artifacts)
        .set_routes(routes);
    manifest.sign(signing_key).expect("sign manifest");
    let manifest_json: String = serde_json::to_string(&manifest).expect("manifest json");
    let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blobs.insert(proxy_sha.clone(), proxy_wasm);

    let mut client_cfg: UpdateClientConfig = UpdateClientConfig::with_defaults(
        "http://127.0.0.1:8787".to_string(),
        "euv-showcase".to_string(),
        "prod".to_string(),
        signing_key.to_vec(),
    );
    let _: &mut UpdateClientConfig = client_cfg.set_host_abi(GUEST_APP_ABI_VERSION);
    let candidate: PreparedReleaseCandidate =
        UpdateClientConfig::prepare_verified_release_from_blobs(
            &client_cfg,
            &manifest_json,
            &blobs,
        )
        .expect("prepare full-app guest candidate");
    let applied: usize = hub
        .apply_prepared_release(&candidate)
        .expect("apply proxy full-app candidate");
    assert_eq!(applied, 1);

    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &sample_host_init("0.76.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(200.0, 140.0),
            1.0,
        )
        .expect("commit proxy full-app guest");

    let hist: Vec<GuestVersionHistoryEntry> = mgr_rc.borrow().version_history();
    assert_eq!(hist.len(), 1);
    assert_eq!(hist[0].get_version(), "0.76.0");
    assert_eq!(hist[0].get_sha256(), &proxy_sha);
    assert_eq!(hist[0].get_source(), GUEST_SOURCE_PROXY);
    assert!(hist[0].get_active());

    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_updater_command_and_sync_state_bridge_round_trip() {
    let mut bridge: AppGuestHostBridge = AppGuestHostBridge::new();
    let cmd: GuestUpdaterCommand = GuestUpdaterCommand::SwitchVersion {
        sha256: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
    };
    let wire: Vec<u8> = cmd.encode_window_command().expect("encode updater cmd");
    assert_eq!(bridge.push_window_command(&wire), 0);
    let drained: Vec<GuestUpdaterCommand> = bridge.drain_pending_updater_commands();
    assert_eq!(drained, vec![cmd]);

    let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_current_version("0.75.3".to_string())
        .set_latest_version("0.76.0".to_string())
        .set_full_app_wasm_active(true);
    let sync_state: GuestUpdaterSyncState =
        GuestUpdaterSyncState::new(snap.clone(), HotUpdateLiveStatus::default());
    let encoded: Vec<u8> = sync_state.encode_json().expect("encode sync state");
    let decoded: GuestUpdaterSyncState =
        GuestUpdaterSyncState::decode_json(&encoded).expect("decode sync state");
    assert_eq!(decoded.get_release_snapshot(), &snap);
}

#[test]
fn guest_host_init_propagates_real_host_release_target_and_platform() {
    let mut init: GuestHostInit = sample_host_init("0.76.0");
    let _: &mut GuestHostInit = init
        .set_platform_name("android".to_string())
        .set_host_arch("aarch64".to_string())
        .set_host_is_simulator(false);
    let encoded: Vec<u8> = init.encode_json().expect("encode init");
    let decoded: GuestHostInit = GuestHostInit::decode_json(&encoded).expect("decode init");
    assert_eq!(decoded.get_platform_name(), "android");
    assert_eq!(decoded.get_host_arch(), "aarch64");
    assert!(!decoded.get_host_is_simulator());

    PlatformKind::set_guest_host_platform(PlatformKind::Android);
    ReleaseTarget::set_guest_host_target(ReleaseTarget::new(
        PlatformKind::Android,
        "aarch64".to_string(),
        false,
    ));
    let target: ReleaseTarget = ReleaseTarget::current();
    assert_eq!(target.get_platform(), PlatformKind::Android);
    assert_eq!(target.get_arch(), "aarch64");
    assert_eq!(target.label(), "Android aarch64");
    ReleaseTarget::clear_guest_host_target();
    PlatformKind::clear_guest_host_platform();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_persistence_version_history_controller_sync_and_v1_compat_coverage() {
    assert_eq!(
        ReleaseInfo::normalize_version("v0.76.0").map(|(v, _): (String, u64)| v),
        Some("0.76.0".to_string())
    );
    assert!(ReleaseInfo::normalize_version("not-a-version").is_none());
    let temp_dir: PathBuf = make_temp_persistence_dir("history_sync_v1");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 8,
        ..WasmGuestSpec::default()
    });
    let sha_v1: String = sha256_hex(&wasm_v1);
    let _: Result<(), io::Error> =
        fs::create_dir_all(store.metadata_path().parent().expect("meta parent"));
    let _: Result<(), io::Error> = fs::write(store.active_wasm_path(), &wasm_v1);
    let legacy_meta: GuestPersistenceMetadata = GuestPersistenceMetadata {
        active_version: "0.75.0".to_string(),
        active_sha256: sha_v1.clone(),
        active_signature: String::new(),
        active_source: String::new(),
        active_source_url: String::new(),
        installed_host_version: String::new(),
        boot_attempts: 0,
        health_confirmed: true,
        lkg_version: Some("0.75.0".to_string()),
        lkg_sha256: Some(sha_v1.clone()),
        lkg_signature: None,
        quarantined_sha256s: Vec::new(),
        history: Vec::new(),
    };
    let legacy_json: String = serde_json::to_string(&legacy_meta).expect("legacy meta json");
    let _: Result<(), io::Error> = fs::write(store.metadata_path(), legacy_json);
    let legacy_list: Vec<GuestVersionHistoryEntry> =
        store.list_versions().expect("list legacy versions");
    assert_eq!(legacy_list.len(), 1);
    assert_eq!(legacy_list[0].get_source(), GUEST_SOURCE_LOCAL);
    assert!(store.load_version_bytes("").expect("empty sha").is_none());
    assert!(
        store
            .load_version_bytes("deadbeef")
            .expect("missing sha")
            .is_none()
    );
    let loaded_legacy: Option<(GuestVersionHistoryEntry, Vec<u8>)> = store
        .load_version_bytes(&sha_v1)
        .expect("load active fallback sha");
    assert_eq!(
        loaded_legacy.map(|(_, b): (GuestVersionHistoryEntry, Vec<u8>)| b),
        Some(wasm_v1.clone())
    );
    store
        .clear_active_selection()
        .expect("clear active selection");
    assert!(!store.active_wasm_path().exists());
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default()).with_persistence(store),
    ));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.75.0".to_string());
    assert!(ctrl.switch_to_version(&sha_v1).is_err());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, "");
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async_with_source(
            wasm_v1.clone(),
            "0.76.0".to_string(),
            None,
            None,
            GUEST_SOURCE_GITHUB.to_string(),
            "https://example.invalid/app.wasm".to_string(),
        )
        .expect("stage github wasm");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &sample_host_init("0.76.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(200.0, 140.0),
            1.0,
        )
        .expect("commit staged swap");
    let snap_active: ReleaseUpdateSnapshot = ctrl.poll(None, "").expect("poll after active commit");
    assert!(snap_active.get_full_app_wasm_active());
    assert_eq!(snap_active.get_active_sha256(), &sha_v1);
    assert!(!ctrl.version_history().is_empty());
    let switched: ReleaseUpdateSnapshot = ctrl
        .switch_to_version(&sha_v1)
        .expect("switch to installed sha256");
    assert!(switched.get_full_app_wasm_active());
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &sample_host_init("0.76.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(200.0, 140.0),
            1.0,
        )
        .expect("commit switched swap");
    let _: Result<(), GuestRuntimeError> =
        mgr_rc.borrow_mut().rollback_to_lkg("manual test rollback");
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, "");
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless runner app");
    let sync_payload: GuestUpdaterSyncState =
        GuestUpdaterSyncState::new(ctrl.snapshot(), HotUpdateLiveStatus::default());
    assert!(!app.push_guest_updater_sync(&sync_payload));
    app.set_guest_updater_command_handler(Some(Rc::new(|_cmd: GuestUpdaterCommand| {})));
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    assert!(app.push_guest_updater_sync(&sync_payload));
    let _: bool = app.has_pending_work();
    let signing_key: &[u8] = b"v1-compat-key";
    let mut art_v1: BlobArtifact = BlobArtifact::new(
        "app".to_string(),
        "0.75.5".to_string(),
        sha_v1.clone(),
        wasm_v1.len() as u64,
        ArtifactKind::WasmComponent,
    );
    let _: &mut BlobArtifact = art_v1
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_entrypoint(GUEST_EXPORT_ABI_VERSION.to_string());
    let mut artifacts: BTreeMap<String, BlobArtifact> = BTreeMap::new();
    let _: Option<BlobArtifact> = artifacts.insert("app@0.75.5".to_string(), art_v1);
    let mut route_manifest: RouteManifest =
        RouteManifest::new("/".to_string(), "app@0.75.5".to_string());
    let mut transitive: BTreeSet<String> = BTreeSet::new();
    let _: bool = transitive.insert(sha_v1.clone());
    let _: &mut RouteManifest = route_manifest.set_transitive_hashes(transitive);
    let mut routes: BTreeMap<String, RouteManifest> = BTreeMap::new();
    let _: Option<RouteManifest> = routes.insert("/".to_string(), route_manifest);
    let track: String =
        ReleaseManifest::default_track_for(DYNAMIC_HOST_ABI_V1, DeliveryChannelMode::WasmComponent);
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "euv-showcase".to_string(),
        "prod".to_string(),
        track,
        2,
        DeliveryChannelMode::WasmComponent,
    );
    let _: &mut ReleaseManifest = manifest
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_artifacts(artifacts)
        .set_routes(routes);
    manifest.sign(signing_key).expect("sign v1 manifest");
    let manifest_json: String = serde_json::to_string(&manifest).expect("v1 manifest json");
    let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blobs.insert(sha_v1, wasm_v1);
    let mut client_cfg: UpdateClientConfig = UpdateClientConfig::with_defaults(
        "http://127.0.0.1:8787".to_string(),
        "euv-showcase".to_string(),
        "prod".to_string(),
        signing_key.to_vec(),
    );
    let _: &mut UpdateClientConfig = client_cfg.set_host_abi(GUEST_APP_ABI_VERSION);
    let v1_res: Result<PreparedReleaseCandidate, DynamicReleaseError> =
        UpdateClientConfig::prepare_verified_release_from_blobs(
            &client_cfg,
            &manifest_json,
            &blobs,
        );
    assert!(matches!(
        v1_res,
        Err(DynamicReleaseError::AbiIncompatible {
            host_abi: 2,
            min_abi: 1,
            max_abi: 1,
        })
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn restore_persisted_app_wasm_is_idempotent_while_staging_and_rebinds_persistence_dir() {
    let dir_old: PathBuf = make_temp_persistence_dir("idempotent_old");
    let dir_new: PathBuf = make_temp_persistence_dir("idempotent_new");
    let store_new: GuestPersistenceStore = GuestPersistenceStore::new(&dir_new);
    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 6,
        ..WasmGuestSpec::default()
    });
    let sha_v1: String = sha256_hex(&wasm_v1);
    let _: GuestPersistenceMetadata = store_new
        .record_active_with_source(
            "0.78.3",
            &sha_v1,
            "",
            GUEST_SOURCE_GITHUB,
            "euv-dev/euv",
            &wasm_v1,
        )
        .expect("record persisted active in target dir");
    let mut auto_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = auto_cfg.set_auto_rollback(true);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(auto_cfg).with_persistence(GuestPersistenceStore::new(&dir_old)),
    ));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(dir_new.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let first: Option<ReleaseUpdateSnapshot> = ctrl.restore_persisted_app_wasm();
    assert!(first.is_some());
    let second: Option<ReleaseUpdateSnapshot> = ctrl.restore_persisted_app_wasm();
    assert!(second.is_none());
    let meta_after: GuestPersistenceMetadata = store_new
        .load_metadata()
        .expect("load metadata")
        .expect("metadata exists");
    assert_eq!(meta_after.get_boot_attempts(), 1);
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &sample_host_init("0.78.3"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit restored v1");
    let third: Option<ReleaseUpdateSnapshot> = ctrl.restore_persisted_app_wasm();
    assert!(third.is_none());
    for _ in 0..GUEST_HEALTH_CONFIRM_FRAMES {
        mgr_rc.borrow_mut().record_presented_frame();
    }
    let confirmed: GuestPersistenceMetadata = store_new
        .load_metadata()
        .expect("load confirmed metadata")
        .expect("confirmed metadata exists");
    assert!(confirmed.get_health_confirmed());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir_old);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir_new);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stage_and_commit_failures_surface_error_in_updater_snapshot_and_manual_switch_clears_quarantine()
{
    let temp_dir: PathBuf = make_temp_persistence_dir("stage_err_and_unquarantine");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let wasm_good: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 10,
        ..WasmGuestSpec::default()
    });
    let sha_good: String = sha256_hex(&wasm_good);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source(
            "0.78.1",
            &sha_good,
            "",
            GUEST_SOURCE_GITHUB,
            "euv-dev/euv",
            &wasm_good,
        )
        .expect("record good");
    let quarantined_meta: GuestPersistenceMetadata = store
        .quarantine_and_rollback(&sha_good)
        .expect("quarantine good");
    assert!(
        quarantined_meta
            .get_quarantined_sha256s()
            .iter()
            .any(|h: &String| h == &sha_good)
    );
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default()).with_persistence(store.clone()),
    ));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(temp_dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let switched: ReleaseUpdateSnapshot = ctrl
        .switch_to_version(&sha_good)
        .expect("manual switch clears quarantine");
    assert_eq!(switched.effective_version(), "0.78.1");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &sample_host_init("0.78.1"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit switched good");
    let after_switch_meta: GuestPersistenceMetadata = store
        .load_metadata()
        .expect("load after switch")
        .expect("meta exists");
    assert!(
        !after_switch_meta
            .get_quarantined_sha256s()
            .iter()
            .any(|h: &String| h == &sha_good)
    );
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 160).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless app");
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(b"not-valid-wasm".to_vec(), "0.78.9".to_string(), None, None)
        .expect("queue invalid wasm compile");
    for _ in 0..200 {
        let _: FrameStats = app.step_frame().expect("step frame");
        if !mgr_rc.borrow().is_staging() {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let failed_snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll surfaces compile error");
    assert_eq!(failed_snap.get_phase(), ReleaseUpdatePhase::Failed);
    assert!(!failed_snap.get_error().is_empty());
    assert!(ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT).is_none());
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[test]
fn guest_pointer_event_decodes_legacy_wire_without_raw_delta_tail() {
    let mut full_pe: PointerEvent = PointerEvent::mouse(42.5, 84.25);
    let _: &mut PointerEvent = full_pe.set_raw_delta(Some(Point::new(3.5, -2.0)));
    let full_ev: GuestHostEvent =
        GuestHostEvent::Window(WindowEvent::PointerMove(WindowId::new(7), full_pe));
    let mut full_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(&full_ev, &mut full_wire).expect("encode full pointer");
    let decoded_full: GuestHostEvent =
        GuestHostEventCodec::decode(&full_wire).expect("decode full pointer");
    assert_eq!(decoded_full, full_ev);
    let plain_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::PointerDown(
        WindowId::new(7),
        PointerEvent::touch(9, 120.0, 240.0),
    ));
    let mut legacy_wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(&plain_ev, &mut legacy_wire).expect("encode plain pointer");
    assert_eq!(legacy_wire.last().copied(), Some(0));
    let _: Option<u8> = legacy_wire.pop();
    let decoded_legacy: GuestHostEvent =
        GuestHostEventCodec::decode(&legacy_wire).expect("decode legacy pointer without has_raw");
    assert_eq!(decoded_legacy, plain_ev);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn red_bug6_native_upgrade_retires_and_traps_recover_with_default_auto_rollback() {
    let default_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    assert!(!default_cfg.get_auto_rollback());
    let temp_dir: PathBuf = make_temp_persistence_dir("red_bug6_retire_trap");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 4,
        ..WasmGuestSpec::default()
    });
    let sha_v1: String = sha256_hex(&wasm_v1);
    let _: GuestPersistenceMetadata = store
        .record_active("0.75.0", &sha_v1, "", &wasm_v1)
        .expect("record v1");
    let retired: GuestBootDecision = store
        .prepare_cold_start_with_policy("0.76.0", None, false)
        .expect("native upgrade must retire older guest regardless of auto_rollback");
    assert_eq!(retired, GuestBootDecision::UseBuiltin);
    assert!(!store.active_wasm_path().exists());
    let _: GuestPersistenceMetadata = store
        .record_active("0.75.0", &sha_v1, "", &wasm_v1)
        .expect("re-record v1");
    store.confirm_healthy(&sha_v1).expect("confirm v1");
    let trap_init_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        trap_in_init: true,
        ..WasmGuestSpec::default()
    });
    let trap_init_sha: String = sha256_hex(&trap_init_wasm);
    let _: GuestPersistenceMetadata = store
        .record_active("0.75.1", &trap_init_sha, "", &trap_init_wasm)
        .expect("record trap init v2");
    let mut boot_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(GuestRuntimeConfig::default()).with_persistence(store.clone());
    let boot_dec: GuestBootDecision = boot_mgr
        .boot_from_persistence("0.74.0", &sample_host_init("0.75.1"), || {
            Box::new(NoopGuestHostBridge::new())
        })
        .expect("boot_from_persistence must recover from init trap even with default auto_rollback=false");
    assert!(matches!(
        boot_dec,
        GuestBootDecision::LoadLkg { ref version, .. } if version == "0.75.0"
    ));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 160).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless trap app");
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(160.0))
                .background(Color::rgb(20, 30, 40)),
        )
    });
    let trap_render_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        trap_in_render: true,
        ..WasmGuestSpec::default()
    });
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    mgr_rc
        .borrow_mut()
        .load_initial(
            trap_render_wasm,
            "0.75.2".to_string(),
            None,
            None,
            &app.build_guest_host_init("0.75.2"),
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load trapping guest");
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    let stats: FrameStats = app.step_frame().expect("step frame recovers to native");
    assert!(!app.is_guest_hot_swap_active());
    assert!(mgr_rc.borrow().last_error().is_some());
    assert!(stats.get_pixels_shaded() > 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn red_bug10_and_bug16_lkg_hmac_enforcement_commit_atomicity_and_lkg_env_replay() {
    let temp_dir: PathBuf = make_temp_persistence_dir("red_bug10_lkg_hmac");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&temp_dir);
    let key: Vec<u8> = b"euv-test-hmac-key".to_vec();
    let lkg_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 2,
        ..WasmGuestSpec::default()
    });
    let lkg_sha: String = sha256_hex(&lkg_wasm);
    let _: GuestPersistenceMetadata = store
        .record_active("1.1.0", &lkg_sha, "forged-bad-sig", &lkg_wasm)
        .expect("record unsigned lkg");
    store.confirm_healthy(&lkg_sha).expect("confirm lkg");
    let bad_active_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        trap_in_init: true,
        ..WasmGuestSpec::default()
    });
    let bad_active_sha: String = sha256_hex(&bad_active_wasm);
    let bad_active_sig: String = sign_release_payload(&bad_active_wasm, &key);
    let _: GuestPersistenceMetadata = store
        .record_active("1.2.0", &bad_active_sha, &bad_active_sig, &bad_active_wasm)
        .expect("record active");
    let mut cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = cfg.set_auto_rollback(true);
    let mut mgr: GuestHotSwapManager = GuestHotSwapManager::new(cfg)
        .with_persistence(store.clone())
        .with_signature_key(key.clone());
    let dec: GuestBootDecision = mgr
        .boot_from_persistence("1.0.0", &sample_host_init("1.2.0"), || {
            Box::new(NoopGuestHostBridge::new())
        })
        .expect("boot_from_persistence must reject forged LKG and fall back to builtin");
    assert_eq!(dec, GuestBootDecision::UseBuiltin);
    assert!(mgr.active_runtime().is_none());
    let cold_dec: GuestBootDecision = store
        .prepare_cold_start_with_policy("1.0.0", Some(&key), true)
        .expect("cold start rejects forged LKG");
    assert_eq!(cold_dec, GuestBootDecision::UseBuiltin);
    let bad_persist_file: PathBuf = temp_dir.join("not-a-directory");
    fs::write(&bad_persist_file, b"blocker").expect("write blocker file");
    let blocked_store: GuestPersistenceStore = GuestPersistenceStore::new(&bad_persist_file);
    let v1_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 6,
        ..WasmGuestSpec::default()
    });
    let v2_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 12,
        ..WasmGuestSpec::default()
    });
    let mut atom_mgr: GuestHotSwapManager = GuestHotSwapManager::new(GuestRuntimeConfig::default());
    atom_mgr
        .load_initial(
            v1_wasm,
            "1.0.0".to_string(),
            None,
            None,
            &sample_host_init("1.0.0"),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load v1");
    let mut blocked_mgr: GuestHotSwapManager = atom_mgr.with_persistence(blocked_store);
    blocked_mgr
        .stage_wasm_bytes_async(v2_wasm, "1.1.0".to_string(), None, None)
        .expect("stage v2");
    for _ in 0..200 {
        if blocked_mgr.poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let commit_res: Result<DisplayList, GuestRuntimeError> = blocked_mgr.commit_staged_swap(
        &sample_host_init("1.1.0"),
        Box::new(NoopGuestHostBridge::new()),
        Size::new(200.0, 120.0),
        1.0,
    );
    assert!(commit_res.is_err());
    assert_eq!(
        blocked_mgr
            .active_runtime()
            .map(GuestAppRuntime::get_version),
        Some("1.0.0")
    );
    let lkg_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 2,
        ..WasmGuestSpec::default()
    });
    let lkg_v2: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 4,
        ..WasmGuestSpec::default()
    });
    let mut env_mgr: GuestHotSwapManager = GuestHotSwapManager::new(GuestRuntimeConfig::default());
    env_mgr
        .load_initial(
            lkg_v1,
            "1.0.0".to_string(),
            None,
            None,
            &sample_host_init("1.0.0"),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load env v1");
    let v1_events_before: u32 = env_mgr
        .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
        .expect("v1 appear");
    env_mgr
        .stage_wasm_bytes_async(lkg_v2, "1.1.0".to_string(), None, None)
        .expect("stage env v2");
    for _ in 0..200 {
        if env_mgr.poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let _: DisplayList = env_mgr
        .commit_staged_swap(
            &sample_host_init("1.1.0"),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(400.0, 300.0),
            2.0,
        )
        .expect("commit env v2");
    let _: u32 = env_mgr
        .handle_event(&GuestHostEvent::Window(WindowEvent::SafeAreaChanged(
            WindowId::new(1),
            SafeAreaInsets::new(44.0, 0.0, 34.0, 0.0),
        )))
        .expect("safe area on v2");
    let _: u32 = env_mgr
        .handle_event(&GuestHostEvent::System(SystemEvent::ThemeChanged(
            ThemeMode::Dark,
        )))
        .expect("theme on v2");
    env_mgr
        .rollback_to_lkg("env-replay-test")
        .expect("rollback to v1");
    let v1_events_after: u32 = env_mgr
        .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
        .expect("v1 appear after rollback");
    assert!(v1_events_after >= v1_events_before + 4);
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn core_ime_contract_native_and_guest_context_rect_delete_replace_and_swap_generation() {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless ime app");
    assert_eq!(app.guest_swap_generation(), 0);
    assert!(app.active_ime_context().is_none());
    assert!(app.active_ime_cursor_rect().is_none());
    let _: bool = app.get_context().set_keyboard_visible(true);
    let _: bool = app.get_context().set_keyboard_height(280.0);
    let host_init: GuestHostInit = app.build_guest_host_init("1.0.0");
    assert!(host_init.get_keyboard_visible());
    assert!((host_init.get_keyboard_height() - 280.0).abs() < 0.01);
    let decoded_default: GuestHostInit =
        GuestHostInit::decode_json(b"{\"viewport_width\":320,\"viewport_height\":200,\"scale_factor\":1,\"safe_area\":[0,0,0,0],\"dark_mode\":false,\"platform_name\":\"ios\",\"locale\":\"en-US\",\"app_version\":\"1.0.0\",\"host_version\":\"0.78.5\",\"unix_time_ms\":1,\"capabilities\":[]}")
            .expect("decode legacy GuestHostInit json without keyboard fields");
    assert!(!decoded_default.get_keyboard_visible());
    assert_eq!(decoded_default.get_keyboard_height(), 0.0);
    let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pass_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_slot: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
    let pass_slot: Rc<Cell<NodeId>> = Rc::clone(&pass_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0)),
        );
        let inp: NodeId = ctx.input(
            InputNodeState::text("helo😀"),
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(36.0)),
        );
        let mut pass_state: InputNodeState = InputNodeState::text("secret");
        let _: &mut InputNodeState = pass_state.set_password(true);
        let pass: NodeId = ctx.input(
            pass_state,
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(36.0)),
        );
        input_slot.set(inp);
        pass_slot.set(pass);
        ctx.append(root, inp);
        ctx.append(root, pass);
        root
    });
    let _: FrameStats = app.step_frame().expect("layout native inputs");
    let inp_id: NodeId = input_cell.get();
    let pass_id: NodeId = pass_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(inp_id));
        },
        (),
    );
    assert_eq!(app.active_ime_context(), Some(("helo😀".to_string(), 6, 0)));
    assert!(app.active_ime_cursor_rect().is_some());
    app.active_ime_delete_surrounding_utf16(2, 0);
    assert_eq!(app.active_ime_context(), Some(("helo".to_string(), 4, 0)));
    app.active_ime_replace_utf16(0, 4, "hello");
    assert_eq!(app.active_ime_context(), Some(("hello".to_string(), 5, 0)));
    app.active_ime_replace_utf16(2, 3, "");
    assert_eq!(app.active_ime_context(), Some(("he".to_string(), 2, 0)));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(pass_id));
        },
        (),
    );
    assert_eq!(app.active_ime_context(), Some((String::new(), 0, 0)));
    app.active_ime_delete_surrounding_utf16(1, 0);
    let pass_after: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pass_id)
                .and_then(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Input(s) => Some(s.get_value().clone()),
                    _ => None,
                })
                .unwrap_or_default()
        },
        String::new(),
    );
    assert_eq!(pass_after, "secre");
    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 2,
        ..WasmGuestSpec::default()
    });
    let wasm_v2: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec {
        extra_padding: 8,
        ..WasmGuestSpec::default()
    });
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    assert_eq!(app.guest_swap_generation(), 0);
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1,
            "1.0.0".to_string(),
            None,
            None,
            &host_init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("activate guest v1");
    assert_eq!(app.guest_swap_generation(), 1);
    let mut ime_payload: Vec<u8> = Vec::new();
    let encoded_text: &[u8] = "helo😀".as_bytes();
    ime_payload.push(APP_GUEST_WIN_CMD_IME_CONTEXT);
    ime_payload.extend_from_slice(&(6u32).to_le_bytes());
    ime_payload.extend_from_slice(&(0u32).to_le_bytes());
    ime_payload.extend_from_slice(&(encoded_text.len() as u32).to_le_bytes());
    ime_payload.extend_from_slice(encoded_text);
    {
        let mut mgr_guard: RefMut<'_, GuestHotSwapManager> = mgr_rc.borrow_mut();
        let rt: &mut GuestAppRuntime = mgr_guard.active_runtime_mut().expect("active rt");
        let _: Option<()> = rt.with_bridge_mut(|bridge: &mut dyn GuestHostBridge| {
            assert_eq!(bridge.push_window_command(&ime_payload), 0);
            bridge.set_ime_rect(Rect::new(24.0, 48.0, 2.0, 20.0));
        });
    }
    assert_eq!(app.active_ime_context(), Some(("helo😀".to_string(), 6, 0)));
    assert_eq!(
        app.active_ime_cursor_rect(),
        Some(Rect::new(24.0, 48.0, 2.0, 20.0))
    );
    app.active_ime_delete_surrounding_utf16(2, 0);
    app.active_ime_replace_utf16(0, 4, "hello");
    {
        let mut mgr_guard: RefMut<'_, GuestHotSwapManager> = mgr_rc.borrow_mut();
        let rt: &mut GuestAppRuntime = mgr_guard.active_runtime_mut().expect("active rt");
        let _: Option<()> = rt.with_bridge_mut(|bridge: &mut dyn GuestHostBridge| {
            bridge.set_ime_rect(Rect::default());
        });
    }
    assert!(app.active_ime_context().is_none());
    assert!(app.active_ime_cursor_rect().is_none());
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_v2, "1.1.0".to_string(), None, None)
        .expect("stage guest v2");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let _: FrameStats = app.step_frame().expect("swap v1 -> v2");
    assert_eq!(app.guest_swap_generation(), 2);
    mgr_rc
        .borrow_mut()
        .rollback_to_lkg("manual-gen-check")
        .expect("rollback v2 -> v1");
    assert_eq!(app.guest_swap_generation(), 3);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    ctrl.clear_app_wasm();
    assert_eq!(app.guest_swap_generation(), 4);
}

#[test]
fn proxy_dev_sequence_version_persists_across_same_host_cold_restart_and_retires_on_host_upgrade() {
    let dir: PathBuf = make_temp_persistence_dir("proxy_dev_cold_restart");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&dir);
    let wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let sha: String = sha256_hex(&wasm);
    let meta: GuestPersistenceMetadata = store
        .record_active_with_source_and_host(
            "0.0.1",
            &sha,
            "",
            (GUEST_SOURCE_PROXY, "http://127.0.0.1:8787", "0.78.5"),
            &wasm,
        )
        .expect("record proxy active");
    assert_eq!(meta.get_installed_host_version(), "0.78.5");
    let same_host: GuestBootDecision = store
        .prepare_cold_start_with_policy("0.78.5", None, false)
        .expect("same host cold start");
    assert!(
        matches!(same_host, GuestBootDecision::LoadActive { ref version, .. } if version == "0.0.1"),
        "proxy dev sequence 0.0.1 must survive cold restart on same host 0.78.5, got {same_host:?}"
    );
    let upgraded_host: GuestBootDecision = store
        .prepare_cold_start_with_policy("0.78.6", None, false)
        .expect("upgraded host cold start");
    assert_eq!(upgraded_host, GuestBootDecision::UseBuiltin);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source_and_host(
            "0.78.5",
            &sha,
            "",
            (GUEST_SOURCE_GITHUB, "euv-dev/euv", "0.78.4"),
            &wasm,
        )
        .expect("record github active");
    let github_retired: GuestBootDecision = store
        .prepare_cold_start_with_policy("0.78.5", None, false)
        .expect("github retired on equal builtin");
    assert_eq!(github_retired, GuestBootDecision::UseBuiltin);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn active_app_json_clears_history_active_flags_on_retirement_and_rollback() {
    let dir: PathBuf = make_temp_persistence_dir("history_active_sync");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&dir);
    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let sha_v1: String = sha256_hex(&wasm_v1);
    let spec_v2: WasmGuestSpec = WasmGuestSpec {
        extra_padding: 16,
        ..Default::default()
    };
    let wasm_v2: Vec<u8> = build_guest_wasm_module(&spec_v2);
    let sha_v2: String = sha256_hex(&wasm_v2);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source_and_host(
            "0.78.5",
            &sha_v1,
            "",
            (GUEST_SOURCE_GITHUB, "euv-dev/euv", "0.78.4"),
            &wasm_v1,
        )
        .expect("record v1");
    let retired: GuestBootDecision = store
        .prepare_cold_start_with_policy("0.78.5", None, false)
        .expect("retire v1 for builtin");
    assert_eq!(retired, GuestBootDecision::UseBuiltin);
    let after_retire: GuestPersistenceMetadata = store
        .load_metadata()
        .expect("load retired metadata")
        .expect("metadata exists after retirement");
    assert!(after_retire.get_active_version().is_empty());
    assert!(
        after_retire
            .get_history()
            .iter()
            .all(|entry: &GuestVersionHistoryEntry| !entry.get_active()),
        "history must not retain stale active=true when active_version is cleared on retirement"
    );
    let _: GuestPersistenceMetadata = store
        .record_active_with_source_and_host(
            "0.78.6",
            &sha_v1,
            "",
            (GUEST_SOURCE_GITHUB, "euv-dev/euv", "0.78.5"),
            &wasm_v1,
        )
        .expect("record lkg candidate");
    let _: Result<(), GuestRuntimeError> = store.confirm_healthy(&sha_v1);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source_and_host(
            "0.78.7",
            &sha_v2,
            "",
            (GUEST_SOURCE_GITHUB, "euv-dev/euv", "0.78.5"),
            &wasm_v2,
        )
        .expect("record v2");
    let after_lkg: GuestPersistenceMetadata = store
        .quarantine_and_rollback(&sha_v2)
        .expect("rollback v2 to lkg v1");
    assert_eq!(after_lkg.get_active_version(), "0.78.6");
    assert!(
        after_lkg
            .get_history()
            .iter()
            .any(
                |entry: &GuestVersionHistoryEntry| entry.get_sha256() == &sha_v1
                    && entry.get_active()
            ),
        "promoted LKG history entry must be marked active=true"
    );
    assert!(
        after_lkg
            .get_history()
            .iter()
            .all(|entry: &GuestVersionHistoryEntry| entry.get_active()
                == (entry.get_sha256() == &sha_v1)),
        "quarantined history entry must be marked active=false after LKG rollback"
    );
    let after_clear: GuestPersistenceMetadata = store
        .quarantine_and_rollback(&sha_v1)
        .expect("quarantine remaining lkg");
    assert!(after_clear.get_active_version().is_empty());
    assert!(
        after_clear
            .get_history()
            .iter()
            .all(|entry: &GuestVersionHistoryEntry| !entry.get_active()),
        "history must clear active=false when rollback clears active_version"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn native_and_guest_ime_context_delete_and_replace_utf16_full_branch_matrix() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    assert!(app.active_ime_context().is_none());
    assert!(app.active_ime_cursor_rect().is_none());
    app.active_ime_delete_surrounding_utf16(0, 0);
    app.active_ime_delete_surrounding_utf16(1, 0);
    app.active_ime_replace_utf16(0, 1, "x");

    let mut plain_id: NodeId = NodeId::default();
    let mut disabled_id: NodeId = NodeId::default();
    let mut password_id: NodeId = NodeId::default();
    let mut view_id: NodeId = NodeId::default();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.create_view(Style::default());
            view_id = tree.create_view(Style::default());
            let mut plain_st: InputNodeState = InputNodeState::default();
            let _: &mut InputNodeState = plain_st
                .set_value("ab😀cd".to_string())
                .set_caret(6)
                .set_selection_anchor(Some(2));
            let mut disabled_st: InputNodeState = InputNodeState::default();
            let _: &mut InputNodeState = disabled_st
                .set_value("locked".to_string())
                .set_disabled(true);
            let mut password_st: InputNodeState = InputNodeState::default();
            let _: &mut InputNodeState = password_st
                .set_value("secret".to_string())
                .set_password(true)
                .set_caret(6);
            plain_id = tree.create_input(plain_st, Style::default());
            disabled_id = tree.create_input(disabled_st, Style::default());
            password_id = tree.create_input(password_st, Style::default());
            tree.append_child(root, view_id);
            tree.append_child(root, plain_id);
            tree.append_child(root, disabled_id);
            tree.append_child(root, password_id);
            tree.set_root(root);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("layout frame");

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(view_id));
        },
        (),
    );
    assert!(app.active_ime_context().is_none());
    assert!(app.active_ime_cursor_rect().is_none());
    app.active_ime_replace_utf16(0, 1, "z");

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(disabled_id));
        },
        (),
    );
    assert!(app.active_ime_context().is_none());
    assert!(app.active_ime_cursor_rect().is_none());
    app.active_ime_delete_surrounding_utf16(1, 0);
    app.active_ime_replace_utf16(0, 1, "z");

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(password_id));
        },
        (),
    );
    assert_eq!(app.active_ime_context(), Some((String::new(), 0, 0)));
    app.active_ime_delete_surrounding_utf16(1, 0);
    app.active_ime_replace_utf16(0, 1, "z");

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(plain_id));
        },
        (),
    );
    assert_eq!(app.active_ime_context(), Some(("ab😀cd".to_string(), 2, 2)));
    assert!(app.active_ime_cursor_rect().is_some());
    app.active_ime_delete_surrounding_utf16(1, 0);
    app.active_ime_replace_utf16(1, 1, "");
    app.active_ime_replace_utf16(1, 0, "");
    app.active_ime_replace_utf16(0, 1, "XY");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(plain_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st
                    .set_value("ab😀cd".to_string())
                    .set_caret(6)
                    .set_selection_anchor(None);
            }
        },
        (),
    );
    app.active_ime_delete_surrounding_utf16(2, 1);

    let mut min_bridge: MinimalDefaultBridge = MinimalDefaultBridge;
    assert!(!min_bridge.has_pending_host_events());
    assert!(min_bridge.active_ime_context().is_none());
    assert!(min_bridge.active_ime_cursor_rect().is_none());
    assert!(min_bridge.drain_pending_ime_context().is_none());

    let wasm_v1: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1,
            "1.0.0".to_string(),
            None,
            None,
            &app.build_guest_host_init("1.0.0"),
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load guest");

    let push_ctx: fn(&Rc<RefCell<GuestHotSwapManager>>, &str, u32, u32) =
        |mgr: &Rc<RefCell<GuestHotSwapManager>>, text: &str, start: u32, len: u32| {
            let mut payload: Vec<u8> = Vec::new();
            payload.push(APP_GUEST_WIN_CMD_IME_CONTEXT);
            payload.extend_from_slice(&start.to_le_bytes());
            payload.extend_from_slice(&len.to_le_bytes());
            payload.extend_from_slice(&(text.len() as u32).to_le_bytes());
            payload.extend_from_slice(text.as_bytes());
            let mut guard: RefMut<'_, GuestHotSwapManager> = mgr.borrow_mut();
            let rt: &mut GuestAppRuntime = guard.active_runtime_mut().expect("active rt");
            let _: Option<()> = rt.with_bridge_mut(|bridge: &mut dyn GuestHostBridge| {
                assert_eq!(bridge.push_window_command(&payload), 0);
            });
        };

    push_ctx(&mgr_rc, "", 0, 0);
    app.active_ime_delete_surrounding_utf16(2, 1);

    push_ctx(&mgr_rc, "hello😀world", 5, 2);
    app.active_ime_replace_utf16(5, 2, "");
    app.active_ime_replace_utf16(5, 2, "!");
    app.active_ime_replace_utf16(1, 2, "X");
    app.active_ime_replace_utf16(8, 2, "Y");

    push_ctx(&mgr_rc, "hello😀world", 5, 0);
    app.active_ime_replace_utf16(1, 2, "L");
    app.active_ime_replace_utf16(8, 2, "R");
    app.active_ime_delete_surrounding_utf16(2, 2);

    let mut hide_payload: Vec<u8> = Vec::new();
    hide_payload.push(APP_GUEST_WIN_CMD_NATIVE_ACTION);
    let kind_b: &[u8] = NATIVE_ACTION_IME.as_bytes();
    let arg1_b: &[u8] = IME_ACTION_HIDE.as_bytes();
    hide_payload.extend_from_slice(&(kind_b.len() as u32).to_le_bytes());
    hide_payload.extend_from_slice(kind_b);
    hide_payload.extend_from_slice(&(arg1_b.len() as u32).to_le_bytes());
    hide_payload.extend_from_slice(arg1_b);
    hide_payload.extend_from_slice(&(0u32).to_le_bytes());
    {
        let mut guard: RefMut<'_, GuestHotSwapManager> = mgr_rc.borrow_mut();
        let rt: &mut GuestAppRuntime = guard.active_runtime_mut().expect("active rt");
        let _: Option<()> = rt.with_bridge_mut(|bridge: &mut dyn GuestHostBridge| {
            assert_eq!(bridge.push_window_command(&hide_payload), 0);
        });
    }
    assert!(app.active_ime_context().is_none());
    assert!(app.active_ime_cursor_rect().is_none());
}

#[test]
fn guest_trap_recovery_lkg_rollback_native_fallback_and_cold_lkg_failure() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create app");
    let mut rt_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = rt_cfg.set_auto_rollback(true);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rt_cfg.clone())));
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    let good_wasm: Vec<u8> = build_guest_wasm_module(&WasmGuestSpec::default());
    let event_trap_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_event: true,
        extra_padding: 11,
        ..Default::default()
    };
    let event_trap_wasm: Vec<u8> = build_guest_wasm_module(&event_trap_spec);
    let tick_trap_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_tick: true,
        extra_padding: 13,
        ..Default::default()
    };
    let tick_trap_wasm: Vec<u8> = build_guest_wasm_module(&tick_trap_spec);
    let render_trap_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_render: true,
        extra_padding: 17,
        ..Default::default()
    };
    let render_trap_wasm: Vec<u8> = build_guest_wasm_module(&render_trap_spec);

    let init: GuestHostInit = app.build_guest_host_init("1.0.0");
    mgr_rc
        .borrow_mut()
        .load_initial(
            good_wasm.clone(),
            "1.0.0".to_string(),
            None,
            None,
            &init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load good lkg");
    let wid: WindowId = app.get_window_state().get_id();
    let _: Result<u32, GuestRuntimeError> =
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::Window(WindowEvent::Resized(
                wid, 640, 480, 2.0,
            )));
    let _: Result<u32, GuestRuntimeError> =
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::Window(WindowEvent::Resized(
                wid,
                640,
                480,
                f32::NAN,
            )));
    let _: Result<u32, GuestRuntimeError> =
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::Window(WindowEvent::SafeAreaChanged(
                wid,
                SafeAreaInsets::new(12.0, 4.0, 20.0, 4.0),
            )));
    let _: Result<u32, GuestRuntimeError> =
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::System(SystemEvent::ThemeChanged(
                ThemeMode::Dark,
            )));

    let stage_and_commit: fn(&mut App, &Rc<RefCell<GuestHotSwapManager>>, Vec<u8>, &str) =
        |app_ref: &mut App, mgr: &Rc<RefCell<GuestHotSwapManager>>, bytes: Vec<u8>, ver: &str| {
            mgr.borrow_mut()
                .stage_wasm_bytes_async(bytes, ver.to_string(), None, None)
                .expect("stage candidate");
            for _ in 0..200 {
                if mgr.borrow_mut().poll_staged().unwrap_or(false) {
                    break;
                }
                thread::sleep(Duration::from_millis(2));
            }
            let _: FrameStats = app_ref.step_frame().expect("commit swap");
        };

    stage_and_commit(&mut app, &mgr_rc, event_trap_wasm.clone(), "1.1.0");
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    assert!(app.is_guest_hot_swap_active());
    assert!(matches!(
        mgr_rc.borrow().get_state(),
        GuestHotSwapState::RolledBack { version, .. } if version == "1.0.0"
    ));

    stage_and_commit(&mut app, &mgr_rc, tick_trap_wasm.clone(), "1.2.0");
    let _: FrameStats = app.step_frame().expect("tick trap rolls back to lkg");
    assert!(app.is_guest_hot_swap_active());
    assert!(matches!(
        mgr_rc.borrow().get_state(),
        GuestHotSwapState::Active { version, .. } if version == "1.0.0"
    ));
    assert!(mgr_rc.borrow().last_error().is_some());

    let render_trap_with_lkg_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_render: true,
        extra_padding: 19,
        ..Default::default()
    };
    let render_trap_with_lkg: Vec<u8> = build_guest_wasm_module(&render_trap_with_lkg_spec);
    let mut dummy_lkg: GuestHotSwapManager = GuestHotSwapManager::new(rt_cfg.clone());
    dummy_lkg
        .load_initial(
            good_wasm.clone(),
            "1.0.0".to_string(),
            None,
            None,
            &init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("init dummy");
    let mut app_render_lkg_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_render_lkg_cfg.set_mode(AppMode::Headless);
    let mut app_render_lkg: App = App::new(app_render_lkg_cfg).expect("app render lkg");
    let mgr_render_lkg: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rt_cfg.clone())));
    app_render_lkg.enable_guest_hot_swap(Rc::clone(&mgr_render_lkg));
    mgr_render_lkg
        .borrow_mut()
        .load_initial(
            good_wasm.clone(),
            "1.0.0".to_string(),
            None,
            None,
            &init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load good for render trap lkg");
    let staged_bad: StagedGuestModule = StagedGuestModule::compile(
        render_trap_with_lkg,
        "1.3.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &rt_cfg,
    )
    .expect("compile render trap");
    let mut bad_rt: GuestAppRuntime = GuestAppRuntime::instantiate(
        &staged_bad,
        rt_cfg.clone(),
        Box::new(AppGuestHostBridge::new()),
    )
    .expect("instantiate render trap");
    bad_rt.init(&init).expect("init render trap");
    {
        let mut guard: RefMut<'_, GuestHotSwapManager> = mgr_render_lkg.borrow_mut();
        if let Some(prev) = guard.active.replace(bad_rt) {
            guard.lkg_stack.push_front(prev);
        }
    }
    let _: FrameStats = app_render_lkg
        .step_frame()
        .expect("render trap with warm lkg recovers to 1.0.0");
    assert!(app_render_lkg.is_guest_hot_swap_active());
    assert!(matches!(
        mgr_render_lkg.borrow().get_state(),
        GuestHotSwapState::RolledBack { version, .. } if version == "1.0.0"
    ));

    let mut no_lkg_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = no_lkg_cfg.set_mode(AppMode::Headless);
    let mut app_no_lkg: App = App::new(no_lkg_cfg).expect("app no lkg");
    let mgr_no_lkg: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rt_cfg.clone())));
    app_no_lkg.enable_guest_hot_swap(Rc::clone(&mgr_no_lkg));
    mgr_no_lkg
        .borrow_mut()
        .load_initial(
            render_trap_wasm,
            "2.0.0".to_string(),
            None,
            None,
            &app_no_lkg.build_guest_host_init("2.0.0"),
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load render trap without lkg");
    let _: FrameStats = app_no_lkg
        .step_frame()
        .expect("render trap without lkg detaches cleanly to native");
    assert!(!app_no_lkg.is_guest_hot_swap_active());

    let dir: PathBuf = make_temp_persistence_dir("cold_lkg_boot_fail");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(&dir);
    let mut init_trap_spec: WasmGuestSpec = WasmGuestSpec {
        trap_in_init: true,
        extra_padding: 23,
        ..Default::default()
    };
    let init_trap_v1: Vec<u8> = build_guest_wasm_module(&init_trap_spec);
    init_trap_spec.extra_padding = 29;
    let init_trap_v2: Vec<u8> = build_guest_wasm_module(&init_trap_spec);
    let sha1: String = sha256_hex(&init_trap_v1);
    let sha2: String = sha256_hex(&init_trap_v2);
    let _: GuestPersistenceMetadata = store
        .record_active("1.0.0", &sha1, "", &init_trap_v1)
        .expect("record trapping lkg");
    let _: GuestPersistenceMetadata = store
        .record_active("1.1.0", &sha2, "", &init_trap_v2)
        .expect("record trapping active");
    let mut cold_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(rt_cfg.clone()).with_persistence(store);
    let boot: GuestBootDecision = cold_mgr
        .boot_from_persistence("0.5.0", &init, || Box::new(AppGuestHostBridge::new()))
        .expect("cold restore double-fault falls back to builtin");
    assert_eq!(boot, GuestBootDecision::UseBuiltin);
    assert!(cold_mgr.active_runtime().is_none());

    let empty_store_dir: PathBuf = make_temp_persistence_dir("empty_meta_set_active");
    let empty_store: GuestPersistenceStore = GuestPersistenceStore::new(&empty_store_dir);
    empty_store
        .set_active_version_without_quarantine("1.0.0", "deadbeef", "", "local", "")
        .expect("empty metadata set_active returns Ok(())");

    let lkg_fail_dir: PathBuf = make_temp_persistence_dir("direct_load_lkg_boot_fail");
    let lkg_fail_store: GuestPersistenceStore = GuestPersistenceStore::new(&lkg_fail_dir);
    let _: GuestPersistenceMetadata = lkg_fail_store
        .record_active("1.0.0", &sha1, "", &init_trap_v1)
        .expect("record lkg trap");
    let _: GuestPersistenceMetadata = lkg_fail_store
        .record_active("1.1.0", &sha2, "", &init_trap_v2)
        .expect("record active");
    for _ in 0..GUEST_MAX_BOOT_ATTEMPTS {
        let _: GuestBootDecision = lkg_fail_store
            .prepare_cold_start_with_policy("0.5.0", None, true)
            .expect("increment boot attempts");
    }
    let mut lkg_fail_mgr: GuestHotSwapManager =
        GuestHotSwapManager::new(rt_cfg.clone()).with_persistence(lkg_fail_store);
    let lkg_fail_boot: GuestBootDecision = lkg_fail_mgr
        .boot_from_persistence("0.5.0", &init, || Box::new(AppGuestHostBridge::new()))
        .expect("direct LoadLkg trap falls back to builtin");
    assert_eq!(lkg_fail_boot, GuestBootDecision::UseBuiltin);

    let mut async_ev_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = async_ev_cfg.set_mode(AppMode::Headless);
    let mut async_app: App = App::new(async_ev_cfg).expect("async event trap app");
    let async_mgr: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rt_cfg.clone())));
    async_app.enable_guest_hot_swap(Rc::clone(&async_mgr));
    async_mgr
        .borrow_mut()
        .load_initial(
            good_wasm.clone(),
            "1.0.0".to_string(),
            None,
            None,
            &init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load good lkg for async trap");
    stage_and_commit(&mut async_app, &async_mgr, event_trap_wasm.clone(), "1.1.0");
    {
        let mut g: RefMut<'_, GuestHotSwapManager> = async_mgr.borrow_mut();
        let rt: &mut GuestAppRuntime = g.active_runtime_mut().expect("active");
        let _: Option<()> = rt.with_bridge_mut(|b: &mut dyn GuestHostBridge| {
            let _: u64 = b.http_start(b"bad-scheme");
        });
    }
    let _: FrameStats = async_app
        .step_frame()
        .expect("async host event trap rolls back to warm lkg");
    assert!(async_app.is_guest_hot_swap_active());

    let mut async_nolkg_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = async_nolkg_cfg.set_mode(AppMode::Headless);
    let mut async_nolkg: App = App::new(async_nolkg_cfg).expect("async no lkg app");
    let async_nolkg_mgr: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rt_cfg)));
    async_nolkg.enable_guest_hot_swap(Rc::clone(&async_nolkg_mgr));
    async_nolkg_mgr
        .borrow_mut()
        .load_initial(
            event_trap_wasm,
            "1.1.0".to_string(),
            None,
            None,
            &init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load event trap without lkg");
    {
        let mut g: RefMut<'_, GuestHotSwapManager> = async_nolkg_mgr.borrow_mut();
        let rt: &mut GuestAppRuntime = g.active_runtime_mut().expect("active");
        let _: Option<()> = rt.with_bridge_mut(|b: &mut dyn GuestHostBridge| {
            let _: u64 = b.http_start(b"bad-scheme");
        });
    }
    let _: FrameStats = async_nolkg
        .step_frame()
        .expect("async host event trap without lkg detaches to native");
    assert!(!async_nolkg.is_guest_hot_swap_active());

    let _: Result<(), io::Error> = fs::remove_dir_all(&empty_store_dir);
    let _: Result<(), io::Error> = fs::remove_dir_all(&lkg_fail_dir);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
fn build_panic_log_trapping_wasm(log_bytes: &[u8], trap_slot: u8) -> Vec<u8> {
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut type_sec, 6);
    push_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    push_func_type(&mut type_sec, &[], &[0x7f]);
    push_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    push_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    push_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    push_func_type(&mut type_sec, &[], &[]);
    push_wasm_section(&mut module, 1, &type_sec);

    let mut imp_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut imp_sec, 1);
    push_wasm_str(&mut imp_sec, GUEST_HOST_IMPORT_MODULE);
    push_wasm_str(&mut imp_sec, GUEST_IMPORT_LOG);
    imp_sec.push(0x00);
    push_leb_u32(&mut imp_sec, 0);
    push_wasm_section(&mut module, 2, &imp_sec);

    let func_types: [u32; 10] = [1, 2, 0, 2, 2, 3, 4, 2, 2, 5];
    let mut fn_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut fn_sec, func_types.len() as u32);
    for ty in func_types {
        push_leb_u32(&mut fn_sec, ty);
    }
    push_wasm_section(&mut module, 3, &fn_sec);
    push_wasm_section(&mut module, 5, &[0x01, 0x00, 0x02]);

    let mut glob_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut glob_sec, 1);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    push_leb_i32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    push_wasm_section(&mut module, 6, &glob_sec);

    let exports: [(&str, u8, u32); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, 1),
        (GUEST_EXPORT_ALLOC, 0x00, 2),
        (GUEST_EXPORT_DEALLOC, 0x00, 3),
        (GUEST_EXPORT_INIT, 0x00, 4),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, 5),
        (GUEST_EXPORT_TICK, 0x00, 6),
        (GUEST_EXPORT_RENDER, 0x00, 7),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 8),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, 9),
        (GUEST_EXPORT_SHUTDOWN, 0x00, 10),
    ];
    let mut exp_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        push_wasm_str(&mut exp_sec, name);
        exp_sec.push(kind);
        push_leb_u32(&mut exp_sec, idx);
    }
    push_wasm_section(&mut module, 7, &exp_sec);

    fn emit_log_trap(body: &mut Vec<u8>, log_len: usize) {
        body.push(0x41);
        push_leb_i32(body, GUEST_LOG_LEVEL_ERROR as i32);
        body.push(0x41);
        push_leb_i32(body, 0x2000);
        body.push(0x41);
        push_leb_i32(body, log_len as i32);
        body.extend_from_slice(&[0x10, 0x00, 0x00]);
    }

    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);
    let mut b_abi: Vec<u8> = vec![0x00];
    if trap_slot == 1 {
        emit_log_trap(&mut b_abi, log_bytes.len());
    } else {
        b_abi.push(0x41);
        push_leb_i32(&mut b_abi, GUEST_APP_ABI_VERSION as i32);
    }
    b_abi.push(0x0b);
    bodies.push(b_abi);

    let b_alloc: Vec<u8> = if trap_slot == 2 {
        let mut b: Vec<u8> = vec![0x00];
        emit_log_trap(&mut b, log_bytes.len());
        b.push(0x0b);
        b
    } else {
        let mut b: Vec<u8> = vec![0x01, 0x01, 0x7f];
        b.extend_from_slice(&[
            0x23, 0x00, 0x22, 0x02, 0x20, 0x00, 0x41, 0x07, 0x6a, 0x41, 0x78, 0x71, 0x6a, 0x24,
            0x00, 0x20, 0x02, 0x0b,
        ]);
        b
    };
    bodies.push(b_alloc);
    bodies.push(vec![0x00, 0x01, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x42, 0x00, 0x0b]);

    let mut b_render: Vec<u8> = vec![0x00];
    if trap_slot == 0 {
        emit_log_trap(&mut b_render, log_bytes.len());
    } else {
        b_render.extend_from_slice(&[0x41, 0x00]);
    }
    b_render.push(0x0b);
    bodies.push(b_render);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x01, 0x0b]);

    let mut code_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut code_sec, bodies.len() as u32);
    for body in &bodies {
        push_leb_u32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(body);
    }
    push_wasm_section(&mut module, 10, &code_sec);

    let mut data_sec: Vec<u8> = Vec::new();
    push_leb_u32(&mut data_sec, 1);
    push_data_segment(&mut data_sec, 0x2000, log_bytes);
    push_wasm_section(&mut module, 11, &data_sec);
    module
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_runtime_panic_forensics_extraction_and_guest_fullscreen_exit_restore() {
    let mut rec_file_only: PanicForensicsRecord = PanicForensicsRecord::default();
    rec_file_only.set_message("file only panic".to_string());
    rec_file_only.set_location_file("scene.rs".to_string());
    let mut rec_msg_only: PanicForensicsRecord = PanicForensicsRecord::default();
    rec_msg_only.set_message("msg only panic".to_string());
    let rec_empty: PanicForensicsRecord = PanicForensicsRecord::default();
    let payloads: [(&str, &str); 8] = [
        (
            &format!(
                "{PANIC_FORENSICS_STDERR_PREFIX} {}",
                to_string(&rec_file_only).expect("rec_file_only")
            ),
            "file only panic (scene.rs)",
        ),
        (
            &format!(
                "{PANIC_FORENSICS_STDERR_PREFIX} {}",
                to_string(&rec_msg_only).expect("rec_msg_only")
            ),
            "msg only panic",
        ),
        (
            &format!(
                "{PANIC_FORENSICS_STDERR_PREFIX} {}",
                to_string(&rec_empty).expect("rec_empty")
            ),
            PANIC_FORENSICS_STDERR_PREFIX,
        ),
        (
            &format!(
                "{PANIC_FORENSICS_STDERR_PREFIX} {{\"message\":\"partial boom\",\"location_file\":\"race.rs\",\"location_line\":42,\"location_col\":7}}"
            ),
            "partial boom (race.rs:42:7)",
        ),
        (
            &format!("{PANIC_FORENSICS_STDERR_PREFIX} {{\"message\":\"partial msg\"}}"),
            "partial msg",
        ),
        (
            &format!("{PANIC_FORENSICS_STDERR_PREFIX} {{\"message\":\"\"}}"),
            PANIC_FORENSICS_STDERR_PREFIX,
        ),
        (
            &format!("{PANIC_FORENSICS_STDERR_PREFIX} {{malformed-json"),
            "malformed-json",
        ),
        ("plain guest failure detail", "plain guest failure detail"),
    ];
    let rt_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let init: GuestHostInit = sample_host_init("1.0.0");
    let mut dl: DisplayList = DisplayList::default();
    for (payload, expected_sub) in payloads {
        let wasm: Vec<u8> = build_panic_log_trapping_wasm(payload.as_bytes(), 0);
        let staged: StagedGuestModule = StagedGuestModule::compile(
            wasm,
            "1.0.0".to_string(),
            None,
            None,
            None,
            &HashSet::new(),
            &rt_cfg,
        )
        .expect("compile panic payload guest");
        let mut rt: GuestAppRuntime = GuestAppRuntime::instantiate(
            &staged,
            rt_cfg.clone(),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load panic payload guest");
        let _: () = rt.init(&init).expect("init panic payload guest");
        let err: GuestRuntimeError = rt
            .render_into(Size::new(320.0, 240.0), 1.0, &mut dl)
            .expect_err("expected render trap");
        assert!(
            err.to_string().contains(expected_sub),
            "expected `{expected_sub}` in `{err}`"
        );
    }
    let abi_trap_wasm: Vec<u8> = build_panic_log_trapping_wasm(b"abi-trap-log", 1);
    let abi_staged: StagedGuestModule = StagedGuestModule::compile(
        abi_trap_wasm,
        "1.0.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &rt_cfg,
    )
    .expect("compile abi trap");
    let abi_err: GuestRuntimeError = match GuestAppRuntime::instantiate(
        &abi_staged,
        rt_cfg.clone(),
        Box::new(NoopGuestHostBridge::new()),
    ) {
        Ok(_) => panic!("expected abi trap"),
        Err(err) => err,
    };
    assert!(abi_err.to_string().contains("abi-trap-log"));

    let alloc_trap_wasm: Vec<u8> = build_panic_log_trapping_wasm(b"alloc-trap-log", 2);
    let alloc_staged: StagedGuestModule = StagedGuestModule::compile(
        alloc_trap_wasm,
        "1.0.0".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &rt_cfg,
    )
    .expect("compile alloc trap");
    let alloc_err: GuestRuntimeError = match GuestAppRuntime::instantiate(
        &alloc_staged,
        rt_cfg.clone(),
        Box::new(NoopGuestHostBridge::new()),
    ) {
        Ok(_) => panic!("expected alloc trap"),
        Err(err) => err,
    };
    assert!(alloc_err.to_string().contains("alloc-trap-log"));

    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("guest fullscreen restore app");
    let mgr: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rt_cfg)));
    app.enable_guest_hot_swap(Rc::clone(&mgr));
    let trap_render_wasm: Vec<u8> = build_panic_log_trapping_wasm(b"exit-fullscreen-trap", 0);
    mgr.borrow_mut()
        .load_initial(
            trap_render_wasm,
            "1.0.0".to_string(),
            None,
            None,
            &init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load trapping guest");
    app.set_guest_immersive_fullscreen(true);
    app.get_mut_window_state()
        .set_fullscreen(FullscreenMode::Borderless);
    let _: FrameStats = app
        .step_frame()
        .expect("trapping guest falls back to native and restores windowed mode");
    assert!(!app.is_guest_hot_swap_active());
    assert!(!app.get_guest_immersive_fullscreen());
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Windowed
    );
}
