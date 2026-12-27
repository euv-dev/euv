use super::*;

fn deliver_guest_event(event: &GuestHostEvent) {
    let mut wire: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(event, &mut wire).expect("encode guest event");
    let ptr: i32 = GuestSdkHost::alloc(wire.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(ptr, &wire));
    assert_eq!(
        GuestSdkHost::handle_event::<StorageAbiProbeGuest>(ptr, wire.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    GuestSdkHost::dealloc(ptr, wire.len() as i32, 4);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_storage_abi_round_trip_decodes_get_set_remove_and_clear_responses() {
    GuestSdkHost::native_reset();
    let init: GuestHostInit = GuestHostInit {
        viewport_width: 320.0,
        viewport_height: 240.0,
        scale_factor: 1.0,
        platform_name: "macos".to_string(),
        app_version: "0.77.16".to_string(),
        ..GuestHostInit::default()
    };
    let init_bytes: Vec<u8> = init.encode_json().expect("encode init");
    let init_ptr: i32 = GuestSdkHost::alloc(init_bytes.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr, &init_bytes));
    assert_eq!(
        GuestSdkHost::init_app::<StorageAbiProbeGuest>(init_ptr, init_bytes.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    GuestSdkHost::dealloc(init_ptr, init_bytes.len() as i32, 4);
    let host_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    assert!(host_storage.set("prefs:theme", "dark").is_ok());
    let mut bridge: AppGuestHostBridge =
        AppGuestHostBridge::with_host_services(host_storage.clone(), false, 1.0);
    let first_miss: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:theme", |op_bytes: &[u8]| {
            bridge.storage_op(op_bytes)
        });
    assert_eq!(first_miss, None);
    let dedup_calls: Cell<u32> = Cell::new(0);
    let second_in_flight: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:theme", |_op_bytes: &[u8]| {
            dedup_calls.set(dedup_calls.get() + 1);
            999
        });
    assert_eq!(second_in_flight, None);
    assert_eq!(dedup_calls.get(), 0);
    let pending: Vec<GuestHostEvent> = bridge.drain_pending_host_events();
    assert_eq!(pending.len(), 1);
    for ev in pending.iter() {
        deliver_guest_event(ev);
    }
    let hydrated_val: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:theme", |_op_bytes: &[u8]| {
            dedup_calls.set(dedup_calls.get() + 1);
            999
        });
    assert_eq!(hydrated_val.as_deref(), Some("dark"));
    assert_eq!(dedup_calls.get(), 0);
    let ns_snapshot: HashMap<String, String> =
        GuestSdkHost::guest_storage_hydrate_namespace("prefs");
    assert_eq!(ns_snapshot.get("theme").map(String::as_str), Some("dark"));
    let missing_probe: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:absent", |op_bytes: &[u8]| {
            bridge.storage_op(op_bytes)
        });
    assert_eq!(missing_probe, None);
    for ev in bridge.drain_pending_host_events().iter() {
        deliver_guest_event(ev);
    }
    let absent_calls: Cell<u32> = Cell::new(0);
    let confirmed_absent: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:absent", |_op_bytes: &[u8]| {
            absent_calls.set(absent_calls.get() + 1);
            999
        });
    assert_eq!(confirmed_absent, None);
    assert_eq!(absent_calls.get(), 0);
    let stale_get: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:locale", |op_bytes: &[u8]| {
            bridge.storage_op(op_bytes)
        });
    assert_eq!(stale_get, None);
    let stale_events: Vec<GuestHostEvent> = bridge.drain_pending_host_events();
    let set_op_id: u64 =
        GuestSdkHost::guest_storage_set_with("prefs:locale", "en-US", |op_bytes: &[u8]| {
            bridge.storage_op(op_bytes)
        });
    assert!(set_op_id > 0);
    assert_eq!(host_storage.get("prefs:locale").as_deref(), Some("en-US"));
    for ev in stale_events.iter() {
        deliver_guest_event(ev);
    }
    let after_stale_event: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:locale", |_op_bytes: &[u8]| 0);
    assert_eq!(after_stale_event.as_deref(), Some("en-US"));
    let removed_prev: Option<String> =
        GuestSdkHost::guest_storage_remove_with("prefs:locale", |op_bytes: &[u8]| {
            bridge.storage_op(op_bytes)
        });
    assert_eq!(removed_prev.as_deref(), Some("en-US"));
    assert_eq!(host_storage.get("prefs:locale"), None);
    assert_eq!(
        GuestSdkHost::guest_storage_get_with("prefs:locale", |_op_bytes: &[u8]| 0),
        None
    );
    let clear_id: u64 = GuestSdkHost::guest_storage_clear_with("prefs:", |op_bytes: &[u8]| {
        bridge.storage_op(op_bytes)
    });
    assert!(clear_id > 0);
    assert!(GuestSdkHost::guest_storage_hydrate_namespace("prefs").is_empty());
    let inline_val: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:inline", |op_bytes: &[u8]| {
            let _: &[u8] = op_bytes;
            77
        });
    assert_eq!(inline_val, None);
    GuestSdkHost::ingest_storage_result(77, true, b"sync-val");
    let resolved_inline: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:inline", |_op_bytes: &[u8]| 0);
    assert_eq!(resolved_inline.as_deref(), Some("sync-val"));
    let zero_op_probe: Option<String> =
        GuestSdkHost::guest_storage_get_with("prefs:zero-op", |_op_bytes: &[u8]| 0);
    assert_eq!(zero_op_probe, None);
    let _: u64 = GuestSdkHost::guest_storage_set_with("other:k", "v", |_op_bytes: &[u8]| 1);
    let _: Option<String> =
        GuestSdkHost::guest_storage_remove_with("prefs:removed", |_op_bytes: &[u8]| 2);
    let prefs_hydrated: HashMap<String, String> =
        GuestSdkHost::guest_storage_hydrate_namespace("prefs");
    assert_eq!(
        prefs_hydrated.get("inline").map(String::as_str),
        Some("sync-val")
    );
    assert!(!prefs_hydrated.contains_key("removed"));
    assert!(!prefs_hydrated.contains_key("k"));
    let _: u64 = GuestSdkHost::guest_storage_clear_with("", |_op_bytes: &[u8]| 3);
    assert!(GuestSdkHost::guest_storage_hydrate_namespace("prefs").is_empty());
    assert!(GuestSdkHost::guest_storage_hydrate_namespace("other").is_empty());
}
