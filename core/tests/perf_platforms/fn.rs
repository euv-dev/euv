use super::*;

#[test]
fn miniapp_and_quickapp_present_framebuffer_zero_clone_by_default() {
    let mut fb: Framebuffer = Framebuffer::allocate(16, 12);
    fb.clear(Color::rgba(0x12, 0x34, 0x56, 0xFF));
    let cfg: WindowConfig = WindowConfig::default();
    let mut mini_off: MiniAppPlatform = MiniAppPlatform::default();
    assert!(!mini_off.get_capture_last_frame());
    let mini_off_state: WindowState = mini_off.create_window(&cfg).unwrap();
    let mini_off_id: WindowId = mini_off_state.get_id();
    mini_off.present_framebuffer(mini_off_id, &fb).unwrap();
    assert!(mini_off.last_framebuffer(mini_off_id).is_none());
    let mini_off_cmds: Vec<MiniAppHostCommand> = mini_off.drain_host_commands();
    assert!(mini_off_cmds.iter().any(|cmd: &MiniAppHostCommand| {
        matches!(
            *cmd,
            MiniAppHostCommand::PresentCanvas {
                width: 16,
                height: 12,
                ..
            }
        )
    }));
    let mut mini_on: MiniAppPlatform = MiniAppPlatform::default().with_capture_last_frame(true);
    assert!(mini_on.get_capture_last_frame());
    let mini_on_state: WindowState = mini_on.create_window(&cfg).unwrap();
    let mini_on_id: WindowId = mini_on_state.get_id();
    mini_on.present_framebuffer(mini_on_id, &fb).unwrap();
    let mini_captured: &Framebuffer = mini_on.last_framebuffer(mini_on_id).unwrap();
    assert_eq!(mini_captured.get_width(), 16);
    assert_eq!(mini_captured.get_height(), 12);
    assert_eq!(mini_captured.get_pixels(), fb.get_pixels());
    let mut quick_off: QuickAppPlatform = QuickAppPlatform::default();
    assert!(!quick_off.get_capture_last_frame());
    let quick_off_state: WindowState = quick_off.create_window(&cfg).unwrap();
    let quick_off_id: WindowId = quick_off_state.get_id();
    quick_off.present_framebuffer(quick_off_id, &fb).unwrap();
    assert!(quick_off.last_framebuffer(quick_off_id).is_none());
    let quick_off_cmds: Vec<QuickAppHostCommand> = quick_off.drain_host_commands();
    assert!(quick_off_cmds.iter().any(|cmd: &QuickAppHostCommand| {
        matches!(
            *cmd,
            QuickAppHostCommand::PresentCanvas {
                width: 16,
                height: 12
            }
        )
    }));
    let mut quick_on: QuickAppPlatform = QuickAppPlatform::default().with_capture_last_frame(true);
    assert!(quick_on.get_capture_last_frame());
    let quick_on_state: WindowState = quick_on.create_window(&cfg).unwrap();
    let quick_on_id: WindowId = quick_on_state.get_id();
    quick_on.present_framebuffer(quick_on_id, &fb).unwrap();
    let quick_captured: &Framebuffer = quick_on.last_framebuffer(quick_on_id).unwrap();
    assert_eq!(quick_captured.get_width(), 16);
    assert_eq!(quick_captured.get_height(), 12);
    assert_eq!(quick_captured.get_pixels(), fb.get_pixels());
}

#[test]
fn docs_and_web_js_bridge_zero_dom_thrash_and_demand_driven_raf_contracts() {
    let docs_bundle: &str = include_str!("../../../docs/src/bundle/const.rs");
    let docs_viewer: &str = include_str!("../../../docs/src/viewer/fn.rs");
    let example_const: &str = include_str!("../../../example/src/app/const.rs");
    let example_fn: &str = include_str!("../../../example/src/app/fn.rs");
    let example_main: &str = include_str!("../../../example/src/main.rs");
    assert!(docs_viewer.contains("docs_default_render_config"));
    assert!(docs_viewer.contains("RenderConfig::adaptive()"));
    assert!(docs_viewer.contains("wasm_docs_needs_frame"));
    assert!(docs_viewer.contains("register_frame_wakeup(web_docs_wake_raf)"));
    assert!(!docs_bundle.contains("setInterval("));
    assert!(docs_bundle.contains("devicePixelContentBoxSize"));
    assert!(docs_bundle.contains("euv_docs_needs_frame"));
    assert!(docs_bundle.contains("__euvDocsWake"));
    assert!(docs_bundle.contains("wakeRaf"));
    assert!(docs_bundle.contains("hasPendingMove"));
    assert!(docs_bundle.contains("hasPendingWheel"));
    assert!(!example_const.contains("setInterval("));
    assert!(example_const.contains("devicePixelContentBoxSize"));
    assert!(example_const.contains("MACOS_EVENT_TRACKING_RUN_LOOP_MODE"));
    assert!(example_fn.contains("WEB_PENDING_POINTER_MOVE"));
    assert!(example_fn.contains("WEB_PENDING_SCROLL"));
    assert!(example_fn.contains("WEB_PENDING_RESIZE"));
    assert!(example_fn.contains("sync_showcase_adaptive_if_changed"));
    assert!(example_fn.contains("euv_host_needs_frame"));
    assert!(example_main.contains("macos_install_tracking_resize_timer"));
    assert!(example_main.contains("sync_showcase_adaptive_if_changed"));
    assert!(example_main.contains("wait_background_events"));
}

#[test]
fn mobile_and_ecosystem_host_templates_zero_alloc_dirty_rect_and_demand_vsync() {
    let ios_rust: &str = include_str!("../../../cli/src/builder/apple/ios_host_lib.rs.tmpl");
    let ios_objc: &str = include_str!("../../../cli/src/builder/apple/ios_main.m.tmpl");
    let android_rust: &str = include_str!("../../../cli/src/builder/android/host_lib.rs.tmpl");
    let android_java: &str =
        include_str!("../../../cli/src/builder/android/euv_activity.java.tmpl");
    let android_bridge: &str =
        include_str!("../../../cli/src/builder/android/euv_native_bridge.java.tmpl");
    let harmony_rust: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_host_lib.rs.tmpl");
    let harmony_cpp: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_napi_init.cpp.tmpl");
    let harmony_ets: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_entry_ability.ets.tmpl");
    let miniapp_js: &str =
        include_str!("../../../cli/src/builder/ecosystem/miniapp_bridge.js.tmpl");
    let quickapp_js: &str =
        include_str!("../../../cli/src/builder/ecosystem/quickapp_bridge.js.tmpl");
    let wearable_js: &str =
        include_str!("../../../cli/src/builder/ecosystem/wearable_wasm_bridge.js.tmpl");
    let oppo_java: &str =
        include_str!("../../../cli/src/builder/ecosystem/oppo_watch_activity.java.tmpl");
    assert!(!ios_rust.contains("get_display_list().clone()"));
    assert!(ios_rust.contains("std::mem::take(renderer.get_mut_display_list())"));
    assert!(ios_rust.contains("euv_ios_needs_frame"));
    assert!(ios_rust.contains("euv_ios_request_frame_wakeup"));
    assert!(ios_objc.contains("directInstanceBuf0"));
    assert!(ios_objc.contains("directInstanceBuf1"));
    assert!(ios_objc.contains("directInstanceBuf2"));
    assert!(ios_objc.contains("replaceRegion:MTLRegionMake2D(0, dy"));
    assert!(ios_objc.contains("_displayLink.paused = YES"));
    assert!(ios_objc.contains("wakeDisplayLink"));
    assert!(!android_rust.contains("get_display_list().clone()"));
    assert!(android_rust.contains("std::mem::take(renderer.get_mut_display_list())"));
    assert!(android_rust.contains("glTexStorage2D"));
    assert!(android_rust.contains("glTexSubImage2D"));
    assert!(!android_rust.contains("glTexImage2D"));
    assert!(android_rust.contains("glBlitFramebuffer"));
    assert!(!android_rust.contains("glCopyTexSubImage2D"));
    assert!(android_rust.contains("nativeNeedsFrame"));
    assert!(android_bridge.contains("nativeNeedsFrame"));
    assert!(android_java.contains("choreographerArmed"));
    assert!(android_java.contains("EuvNativeBridge.nativeNeedsFrame"));
    assert!(!harmony_rust.contains("get_display_list().clone()"));
    assert!(harmony_rust.contains("euv_harmony_host_step_direct_gpu"));
    assert!(harmony_rust.contains("euv_harmony_host_needs_frame"));
    assert!(harmony_cpp.contains("glDrawArraysInstanced"));
    assert!(harmony_cpp.contains("glTexStorage2D"));
    assert!(harmony_cpp.contains("euv_harmony_host_needs_frame"));
    assert!(harmony_cpp.contains("napi_create_threadsafe_function"));
    assert!(!harmony_ets.contains("setInterval("));
    assert!(harmony_ets.contains("euvHarmonySetCommandHandler"));
    for js_bridge in [miniapp_js, quickapp_js, wearable_js] {
        assert!(js_bridge.contains("getCachedRgbaView"));
        assert!(js_bridge.contains("drawArraysInstanced"));
        assert!(js_bridge.contains("texStorage2D"));
        assert!(js_bridge.contains("texSubImage2D"));
        assert!(js_bridge.contains("putImageData"));
        assert!(js_bridge.contains("wakeLoop"));
        assert!(js_bridge.contains("hostNeedsFrame"));
        assert!(!js_bridge.contains("new Uint8ClampedArray(wasmMemory.buffer"));
        assert!(!js_bridge.contains("new Uint8ClampedArray(state.wasmMemory.buffer"));
    }
    assert!(oppo_java.contains("choreographerArmed"));
    assert!(oppo_java.contains("nativeNeedsFrame"));
    assert!(oppo_java.contains("wakeFramePump"));
}

#[test]
fn windows_and_linux_native_gpu_and_idle_sleep_contracts() {
    let win_const: &str = include_str!("../../src/platform/windows/const.rs");
    let win_fn: &str = include_str!("../../src/platform/windows/fn.rs");
    let win_impl: &str = include_str!("../../src/platform/windows/impl.rs");
    let linux_const: &str = include_str!("../../src/platform/linux/const.rs");
    let linux_fn: &str = include_str!("../../src/platform/linux/fn.rs");
    let linux_impl: &str = include_str!("../../src/platform/linux/impl.rs");
    assert!(win_const.contains("dxgi.dll"));
    assert!(win_const.contains("d3d11.dll"));
    assert!(win_const.contains("DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT"));
    assert!(win_fn.contains("MsgWaitForMultipleObjects"));
    assert!(win_fn.contains("CreateEventW"));
    assert!(win_fn.contains("SetEvent"));
    assert!(win_fn.contains("LoadLibraryA"));
    assert!(win_fn.contains("DrawInstanced"));
    assert!(win_fn.contains("SetDIBitsToDevice"));
    assert!(win_impl.contains("fn wait_for_events"));
    assert!(win_impl.contains("fn wake_event_loop"));
    assert!(win_impl.contains("fn present_direct_gpu_batch"));
    assert!(linux_const.contains("libEGL.so.1"));
    assert!(linux_const.contains("libGLESv2.so.2"));
    assert!(linux_const.contains("glDrawArraysInstanced"));
    assert!(linux_const.contains("glTexStorage2D"));
    assert!(linux_fn.contains("fn poll("));
    assert!(linux_fn.contains("fn pipe2("));
    assert!(linux_fn.contains("dlopen"));
    assert!(linux_fn.contains("wl_display_prepare_read"));
    assert!(linux_fn.contains("XConnectionNumber"));
    assert!(linux_fn.contains("linux_wl_arm_frame_callback"));
    assert!(linux_impl.contains("fn wait_for_events"));
    assert!(linux_impl.contains("fn wake_event_loop"));
    assert!(linux_impl.contains("fn present_direct_gpu_batch"));
}
