use super::*;

fn bridged_clipboard_reader_sample() -> Option<String> {
    Some("bridged-clipboard-payload".to_string())
}

fn bridged_theme_reader_dark() -> ThemeMode {
    ThemeMode::Dark
}

#[test]
fn ui_dispatcher_multithreaded_stress_priority_ordering_and_wakeup_coalescing() {
    reset_reactive_runtime();
    let dispatcher: UiDispatcher =
        UiDispatcher::with_capacity(2_048, DispatchBackpressurePolicy::RejectNew);
    let wakeups: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let wakeups_hook: Arc<AtomicUsize> = Arc::clone(&wakeups);
    dispatcher.set_wakeup_hook(move || {
        let _: usize = wakeups_hook.fetch_add(1, Ordering::Relaxed);
    });
    assert!(!dispatcher.has_pending());
    let shared_sum: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut workers: Vec<JoinHandle<()>> = Vec::new();
    for worker_idx in 0..8usize {
        let worker_dispatch: UiDispatcher = dispatcher.clone();
        let worker_sum: Arc<AtomicUsize> = Arc::clone(&shared_sum);
        let handle: JoinHandle<()> = thread::spawn(move || {
            for item_idx in 0..125usize {
                let delta: usize = (worker_idx * 1_000) + item_idx + 1;
                let sum_ref: Arc<AtomicUsize> = Arc::clone(&worker_sum);
                let seq_res: Result<u64, DispatchError> = worker_dispatch.dispatch(move || {
                    let _: usize = sum_ref.fetch_add(delta, Ordering::Relaxed);
                });
                assert!(seq_res.is_ok());
            }
        });
        workers.push(handle);
    }
    for worker in workers {
        assert!(worker.join().is_ok());
    }
    assert!(dispatcher.has_pending());
    assert_eq!(dispatcher.pending_len(), 1_000);
    assert_eq!(wakeups.load(Ordering::Relaxed), 1);
    let first_slice: UiDrainSummary = dispatcher.drain_budget(250);
    assert_eq!(first_slice.get_executed(), 250);
    assert_eq!(first_slice.get_remaining(), 750);
    let rest_summary: UiDrainSummary = dispatcher.drain_all();
    assert_eq!(rest_summary.get_executed(), 750);
    assert_eq!(rest_summary.get_remaining(), 0);
    assert!(!dispatcher.has_pending());
    let expected_sum: usize = (0..8usize)
        .flat_map(|w: usize| (0..125usize).map(move |i: usize| (w * 1_000) + i + 1))
        .sum();
    assert_eq!(shared_sum.load(Ordering::Relaxed), expected_sum);
    let order_log: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(Vec::new()));
    let bg_log: Arc<Mutex<Vec<&'static str>>> = Arc::clone(&order_log);
    assert!(
        dispatcher
            .dispatch_with_priority(DispatchPriority::Background, move || {
                if let Ok(mut guard) = bg_log.lock() {
                    guard.push("bg-1");
                }
            })
            .is_ok()
    );
    let norm_log_a: Arc<Mutex<Vec<&'static str>>> = Arc::clone(&order_log);
    assert!(
        dispatcher
            .dispatch_with_priority(DispatchPriority::Normal, move || {
                if let Ok(mut guard) = norm_log_a.lock() {
                    guard.push("norm-1");
                }
            })
            .is_ok()
    );
    let crit_log: Arc<Mutex<Vec<&'static str>>> = Arc::clone(&order_log);
    assert!(
        dispatcher
            .dispatch_with_priority(DispatchPriority::Critical, move || {
                if let Ok(mut guard) = crit_log.lock() {
                    guard.push("crit-1");
                }
            })
            .is_ok()
    );
    let norm_log_b: Arc<Mutex<Vec<&'static str>>> = Arc::clone(&order_log);
    assert!(
        dispatcher
            .dispatch_with_priority(DispatchPriority::Normal, move || {
                if let Ok(mut guard) = norm_log_b.lock() {
                    guard.push("norm-2");
                }
            })
            .is_ok()
    );
    assert_eq!(wakeups.load(Ordering::Relaxed), 2);
    let ordered_drain: UiDrainSummary = dispatcher.drain_all();
    assert_eq!(ordered_drain.get_executed(), 4);
    let recorded: Vec<&'static str> = order_log
        .lock()
        .map(|guard: MutexGuard<'_, Vec<&'static str>>| guard.clone())
        .unwrap_or_default();
    assert_eq!(recorded, vec!["crit-1", "norm-1", "norm-2", "bg-1"]);
    let reactive_counter: Signal<i32> = Signal::new(10i32);
    let effect_runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let effect_runs_clone: Rc<Cell<usize>> = effect_runs.clone();
    let _effect: Effect = Effect::new(move || {
        let _: i32 = reactive_counter.get();
        effect_runs_clone.set(effect_runs_clone.get() + 1);
    });
    assert_eq!(effect_runs.get(), 1);
    let reactive_dispatch: UiDispatcher = dispatcher.clone();
    let bg_thread: JoinHandle<()> = thread::spawn(move || {
        assert!(
            reactive_dispatch
                .dispatch(move || {
                    let _: bool = reactive_counter.set(21i32);
                })
                .is_ok()
        );
        assert!(
            reactive_dispatch
                .dispatch(move || {
                    let _: bool = reactive_counter.set(42i32);
                })
                .is_ok()
        );
    });
    assert!(bg_thread.join().is_ok());
    let _: UiDrainSummary = dispatcher.drain_all();
    assert_eq!(reactive_counter.get(), 42i32);
    assert_eq!(effect_runs.get(), 2);
    let reject_dispatcher: UiDispatcher =
        UiDispatcher::with_capacity(2, DispatchBackpressurePolicy::RejectNew);
    assert!(reject_dispatcher.dispatch(|| {}).is_ok());
    assert!(reject_dispatcher.dispatch(|| {}).is_ok());
    assert_eq!(
        reject_dispatcher.dispatch(|| {}),
        Err(DispatchError::QueueFull)
    );
    assert_eq!(reject_dispatcher.metrics().get_rejected_total(), 1);
    reject_dispatcher.close();
    assert!(reject_dispatcher.is_closed());
    assert_eq!(
        reject_dispatcher.dispatch(|| {}),
        Err(DispatchError::Closed)
    );
    let drop_dispatcher: UiDispatcher =
        UiDispatcher::with_capacity(2, DispatchBackpressurePolicy::DropOldest);
    let kept: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let kept_a: Arc<Mutex<Vec<u32>>> = Arc::clone(&kept);
    assert!(
        drop_dispatcher
            .dispatch_with_priority(DispatchPriority::Background, move || {
                if let Ok(mut guard) = kept_a.lock() {
                    guard.push(1);
                }
            })
            .is_ok()
    );
    let kept_b: Arc<Mutex<Vec<u32>>> = Arc::clone(&kept);
    assert!(
        drop_dispatcher
            .dispatch_with_priority(DispatchPriority::Normal, move || {
                if let Ok(mut guard) = kept_b.lock() {
                    guard.push(2);
                }
            })
            .is_ok()
    );
    let kept_c: Arc<Mutex<Vec<u32>>> = Arc::clone(&kept);
    assert!(
        drop_dispatcher
            .dispatch_with_priority(DispatchPriority::Critical, move || {
                if let Ok(mut guard) = kept_c.lock() {
                    guard.push(3);
                }
            })
            .is_ok()
    );
    assert_eq!(drop_dispatcher.metrics().get_dropped_total(), 1);
    let _: UiDrainSummary = drop_dispatcher.drain_all();
    let kept_vals: Vec<u32> = kept
        .lock()
        .map(|guard: MutexGuard<'_, Vec<u32>>| guard.clone())
        .unwrap_or_default();
    assert_eq!(kept_vals, vec![3, 2]);
}

#[test]
fn error_boundary_catches_panics_recovers_and_isolates_dispatcher_batches() {
    let mut boundary: ErrorBoundary = ErrorBoundary::with_limits("ui-root", 3, 2);
    assert_eq!(boundary.get_state(), ErrorBoundaryState::Healthy);
    assert!(!boundary.is_tripped());
    let ok_val: Result<u32, FaultRecord> =
        boundary.guard(FaultOrigin::UserCallback, "btn_click", 100, || 7u32);
    assert_eq!(ok_val, Ok(7u32));
    let first_err: FaultRecord = boundary
        .guard(FaultOrigin::UserCallback, "btn_click", 200, || {
            panic!("intentional str panic");
        })
        .unwrap_err();
    assert_eq!(first_err.get_message(), "intentional str panic");
    assert_eq!(first_err.get_origin(), FaultOrigin::UserCallback);
    assert_eq!(boundary.get_state(), ErrorBoundaryState::Degraded);
    assert!(!boundary.is_tripped());
    let fallback_out: String = boundary.guard_or(
        FaultOrigin::ReactiveEffect,
        "effect_sync",
        300,
        || {
            panic!("{}", String::from("owned panic message"));
        },
        |fault: &FaultRecord| format!("recovered:{}", fault.get_message()),
    );
    assert_eq!(fallback_out, "recovered:owned panic message");
    assert_eq!(boundary.get_consecutive_faults(), 2);
    let third_err: FaultRecord = boundary
        .guard(FaultOrigin::RenderHook, "canvas_draw", 400, || {
            panic_any(999i32);
        })
        .unwrap_err();
    assert!(!third_err.get_message().is_empty());
    assert!(boundary.is_tripped());
    assert_eq!(boundary.get_state(), ErrorBoundaryState::Tripped);
    assert_eq!(boundary.recent_faults().len(), 2);
    let telemetry_before: ErrorBoundaryTelemetry = boundary.telemetry();
    assert_eq!(telemetry_before.get_total_faults(), 3);
    assert_eq!(telemetry_before.get_consecutive_faults(), 3);
    assert_eq!(telemetry_before.get_successful_invocations(), 1);
    assert!(boundary.recover());
    assert!(!boundary.recover());
    assert_eq!(boundary.get_state(), ErrorBoundaryState::Healthy);
    assert!(!boundary.is_tripped());
    assert_eq!(boundary.telemetry().get_recoveries(), 1);
    let dispatcher: UiDispatcher = UiDispatcher::default();
    let survived: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let s1: Arc<AtomicUsize> = Arc::clone(&survived);
    assert!(
        dispatcher
            .dispatch(move || {
                let _: usize = s1.fetch_add(1, Ordering::Relaxed);
            })
            .is_ok()
    );
    assert!(
        dispatcher
            .dispatch(|| {
                panic!("isolated task crash");
            })
            .is_ok()
    );
    let s2: Arc<AtomicUsize> = Arc::clone(&survived);
    assert!(
        dispatcher
            .dispatch(move || {
                let _: usize = s2.fetch_add(1, Ordering::Relaxed);
            })
            .is_ok()
    );
    let summary: UiDrainSummary = dispatcher.drain_budget_isolated(16, &mut boundary, 500);
    assert_eq!(summary.get_executed(), 3);
    assert_eq!(summary.get_panics_caught(), 1);
    assert_eq!(survived.load(Ordering::Relaxed), 2);
    assert_eq!(
        boundary
            .last_fault()
            .map(|f: &FaultRecord| f.get_message().as_str()),
        Some("isolated task crash")
    );
}

#[test]
fn asset_manager_lru_budget_eviction_and_fifty_cycle_zero_leak_gate() {
    let mut accountant: ResourceAccountant = ResourceAccountant::default();
    let mut manager: AssetManager = AssetManager::with_budget(AssetBudgetConfig::new(256, 512));
    let owner_main: ResourceOwnerId = ResourceOwnerId::new(ResourceOwnerKind::Page, 1, 1);
    let handle_a: AssetHandle = manager
        .insert_ready(
            "tex://a",
            owner_main,
            AssetStorageKind::Ram,
            vec![1u8; 100],
            0,
            &mut accountant,
        )
        .unwrap();
    let handle_b: AssetHandle = manager
        .insert_ready(
            "tex://b",
            owner_main,
            AssetStorageKind::Ram,
            vec![2u8; 100],
            0,
            &mut accountant,
        )
        .unwrap();
    assert_eq!(manager.get(handle_a).map(|b: &[u8]| b.len()), Some(100));
    let handle_c: AssetHandle = manager
        .insert_ready(
            "tex://c",
            owner_main,
            AssetStorageKind::Ram,
            vec![3u8; 100],
            0,
            &mut accountant,
        )
        .unwrap();
    assert!(!manager.is_handle_valid(handle_b));
    assert!(manager.get(handle_b).is_none());
    assert!(manager.is_handle_valid(handle_a));
    assert!(manager.is_handle_valid(handle_c));
    assert_eq!(manager.stats().get_evictions(), 1);
    assert_eq!(manager.stats().get_ram_used_bytes(), 200);
    assert!(manager.set_pinned(handle_a, true));
    assert!(manager.set_pinned(handle_c, true));
    let over_budget: Result<AssetHandle, AssetError> = manager.insert_ready(
        "tex://overflow",
        owner_main,
        AssetStorageKind::Ram,
        vec![4u8; 100],
        0,
        &mut accountant,
    );
    assert_eq!(over_budget, Err(AssetError::ExceedsBudget));
    assert!(manager.set_pinned(handle_a, false));
    assert!(manager.set_pinned(handle_c, false));
    let pending: AssetHandle = manager.begin_load(
        "tex://cancel_me",
        owner_main,
        AssetStorageKind::Ram,
        &mut accountant,
    );
    assert_eq!(manager.stats().get_pending_assets(), 1);
    assert!(manager.cancel_load(pending, &mut accountant));
    assert_eq!(
        manager.complete_load(pending, vec![9u8; 16], 0, &mut accountant),
        Err(AssetError::InvalidHandle)
    );
    assert_eq!(manager.stats().get_cancellations(), 1);
    let _: usize = manager.release_owner(owner_main, 1_000, 0, &mut accountant);
    assert_eq!(accountant.live_count_for_owner(owner_main), 0);
    for cycle in 1u64..=50u64 {
        let page_owner: ResourceOwnerId =
            ResourceOwnerId::new(ResourceOwnerKind::Page, cycle, cycle);
        let ram_handle: AssetHandle = manager
            .insert_ready(
                format!("page/{cycle}/meta"),
                page_owner,
                AssetStorageKind::Ram,
                vec![7u8; 64],
                0,
                &mut accountant,
            )
            .unwrap();
        let vram_handle: AssetHandle = manager
            .insert_ready(
                format!("page/{cycle}/atlas"),
                page_owner,
                AssetStorageKind::Hybrid,
                vec![5u8; 64],
                256,
                &mut accountant,
            )
            .unwrap();
        assert!(manager.get_by_key(&format!("page/{cycle}/meta")).is_some());
        assert!(manager.is_handle_valid(ram_handle));
        assert!(manager.is_handle_valid(vram_handle));
        let canceled: AssetHandle = manager.begin_load(
            format!("page/{cycle}/prefetch"),
            page_owner,
            AssetStorageKind::Ram,
            &mut accountant,
        );
        assert!(manager.cancel_load(canceled, &mut accountant));
        let fence_id: u64 = cycle * 10;
        let now_ms: u64 = cycle * 1_000;
        let released: usize = manager.release_owner(page_owner, now_ms, fence_id, &mut accountant);
        assert_eq!(released, 2);
        let during_fence: ResourceAccountingSnapshot =
            accountant.snapshot(now_ms + 50, ACCOUNTING_DEFAULT_GRACE_MS);
        assert!(during_fence.is_leak_free());
        let retired: usize = accountant.complete_gpu_fence(fence_id);
        assert_eq!(retired, 1);
        let _: usize = accountant.prune_clean_destroyed_owners();
        assert_eq!(accountant.live_count_for_owner(page_owner), 0);
        assert_eq!(accountant.live_bytes_for_owner(page_owner), 0);
    }
    let final_snap: ResourceAccountingSnapshot =
        accountant.snapshot(100_000, ACCOUNTING_DEFAULT_GRACE_MS);
    assert!(final_snap.is_leak_free());
    assert_eq!(final_snap.get_destroyed_owner_live_objects(), 0);
    assert_eq!(final_snap.get_gpu_live_bytes(), 0);
    assert_eq!(final_snap.get_retained_cache_bytes(), 0);
    assert_eq!(manager.stats().get_live_assets(), 0);
    assert_eq!(manager.stats().get_ram_used_bytes(), 0);
    assert_eq!(manager.stats().get_vram_used_bytes(), 0);
    let leaky_owner: ResourceOwnerId =
        ResourceOwnerId::new(ResourceOwnerKind::DynamicModule, 99, 1);
    let _: u64 = accountant.register_auto_handle(
        leaky_owner,
        TrackedResourceKind::OsHandle,
        4_096,
        ResourceRetentionClass::Active,
    );
    let _: usize = accountant.mark_owner_destroyed(leaky_owner, 200_000, 0);
    assert!(accountant.has_leaks(202_000, ACCOUNTING_DEFAULT_GRACE_MS));
    let leak_snap: ResourceAccountingSnapshot =
        accountant.snapshot(202_000, ACCOUNTING_DEFAULT_GRACE_MS);
    assert!(!leak_snap.is_leak_free());
    assert_eq!(leak_snap.get_destroyed_owner_live_objects(), 1);
    assert_eq!(leak_snap.get_destroyed_owner_live_bytes(), 4_096);
    assert_eq!(leak_snap.get_leaks()[0].get_owner(), leaky_owner);
    let _: usize = accountant.release_owner_resources(leaky_owner, None);
    let _: usize = accountant.prune_clean_destroyed_owners();
    assert!(!accountant.has_leaks(203_000, ACCOUNTING_DEFAULT_GRACE_MS));
}

#[test]
fn audio_output_backend_drains_bus_mixes_stereo_pan_and_prevents_clipping_or_nan() {
    let mut bus: AudioBus = AudioBus::default();
    let config: AudioOutputConfig = AudioOutputConfig::new(48_000, 2, 1_024, 16, 1.0);
    let mut backend: AudioOutputBackend = AudioOutputBackend::new_pull_mixer(config);
    assert_eq!(backend.get_driver_kind(), AudioDriverKind::PullMixer);
    assert_eq!(backend.get_state(), AudioOutputState::Running);
    bus.play(SoundCue::Laser, 0.9, -1.0, 1.0);
    let ingested_left: usize = backend.ingest_bus(&mut bus);
    assert_eq!(ingested_left, 1);
    assert!(bus.get_queue().is_empty());
    let mut left_pcm: Vec<f32> = vec![0.0; 512];
    let pulled_frames: usize = backend.pull_interleaved_f32(&mut left_pcm);
    assert_eq!(pulled_frames, 256);
    let mut left_energy: f32 = 0.0;
    let mut right_energy: f32 = 0.0;
    for pair in left_pcm.as_chunks::<2>().0 {
        assert!(pair[0].is_finite() && pair[1].is_finite());
        assert!(pair[0].abs() <= 1.0 && pair[1].abs() <= 1.0);
        left_energy += pair[0].abs();
        right_energy += pair[1].abs();
    }
    assert!(left_energy > 1.0);
    assert!(left_energy > right_energy * 10.0);
    let mut right_backend: AudioOutputBackend = AudioOutputBackend::new_pull_mixer(config);
    right_backend.enqueue_command(AudioCommand::new(SoundCue::Pickup, 0.9, 1.0, 1.0));
    let mixed_into_ring: usize = right_backend.mix_into_ring(256);
    assert_eq!(mixed_into_ring, 256);
    assert_eq!(right_backend.metrics().get_ring_buffered_frames(), 256);
    let mut right_pcm: Vec<f32> = vec![0.0; 512];
    let _: usize = right_backend.pull_interleaved_f32(&mut right_pcm);
    let mut r_left_energy: f32 = 0.0;
    let mut r_right_energy: f32 = 0.0;
    for pair in right_pcm.as_chunks::<2>().0 {
        assert!(pair[0].is_finite() && pair[1].is_finite());
        r_left_energy += pair[0].abs();
        r_right_energy += pair[1].abs();
    }
    assert!(r_right_energy > 1.0);
    assert!(r_right_energy > r_left_energy * 10.0);
    let mut stress_backend: AudioOutputBackend = AudioOutputBackend::new_pull_mixer(config);
    for idx in 0..48u32 {
        let cue: SoundCue = match idx % 6 {
            0 => SoundCue::Laser,
            1 => SoundCue::Explosion,
            2 => SoundCue::Pickup,
            3 => SoundCue::Bounce,
            4 => SoundCue::Dash,
            _ => SoundCue::Custom(idx),
        };
        stress_backend.enqueue_command(AudioCommand::new(cue, 1.0, 0.0, 1.0));
    }
    stress_backend.enqueue_command(AudioCommand::new(
        SoundCue::UiClick,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ));
    assert_eq!(stress_backend.metrics().get_active_voices(), 16);
    let mut loud_pcm: Vec<f32> = vec![0.0; 2_048];
    let _: usize = stress_backend.pull_interleaved_f32(&mut loud_pcm);
    for &sample in &loud_pcm {
        assert!(sample.is_finite());
        assert!((-1.0..=1.0).contains(&sample));
    }
    assert!(stress_backend.metrics().get_clipped_samples() > 0);
    assert!(stress_backend.metrics().get_peak_amplitude() <= 1.0);
    stress_backend.set_muted(true);
    let mut muted_pcm: Vec<f32> = vec![1.0; 128];
    let _: usize = stress_backend.pull_interleaved_f32(&mut muted_pcm);
    assert!(muted_pcm.iter().all(|s: &f32| *s == 0.0));
    let (limited_hi, was_clipped): (f32, bool) = soft_limit_pcm_sample(8.0);
    assert!(was_clipped);
    assert!(limited_hi > 0.85 && limited_hi <= 1.0);
    assert_eq!(sanitize_pcm_sample(f32::NAN), 0.0);
    assert_eq!(sanitize_pcm_sample(f32::INFINITY), 0.0);
    let (pan_l, pan_r): (f32, f32) = equal_power_stereo_gains(0.0);
    assert!((pan_l - pan_r).abs() < 1e-4);
    stress_backend.stop();
    assert_eq!(stress_backend.get_state(), AudioOutputState::Stopped);
    assert_eq!(stress_backend.metrics().get_active_voices(), 0);
    let native_attempt: Result<AudioOutputBackend, AudioOutputError> =
        AudioOutputBackend::start_native(config);
    match native_attempt {
        Ok(mut native_backend) => {
            let expected: AudioDriverKind = if cfg!(target_os = "android") {
                AudioDriverKind::AndroidAAudio
            } else if cfg!(target_os = "windows") {
                AudioDriverKind::WindowsWaveOut
            } else if cfg!(target_env = "ohos") {
                AudioDriverKind::OpenHarmonyAudio
            } else if cfg!(target_os = "linux") {
                AudioDriverKind::LinuxAlsa
            } else if cfg!(target_os = "ios") {
                AudioDriverKind::CoreAudioRemoteIo
            } else if cfg!(target_arch = "wasm32") {
                AudioDriverKind::WebAudio
            } else {
                AudioDriverKind::CoreAudioAuhal
            };
            assert_eq!(native_backend.get_driver_kind(), expected);
            assert_eq!(native_backend.get_state(), AudioOutputState::Running);
            native_backend.stop();
            assert_eq!(native_backend.get_state(), AudioOutputState::Stopped);
        }
        Err(err) => {
            assert!(!err.to_string().is_empty());
        }
    }
}

#[test]
fn text_edit_history_undo_redo_word_jump_and_ime_preedit() {
    let mut editor: TextEditHistory = TextEditHistory::with_limits(64, 500);
    editor.insert_text("h", 100);
    editor.insert_text("e", 200);
    editor.insert_text("l", 300);
    editor.insert_text("l", 400);
    editor.insert_text("o", 500);
    assert_eq!(editor.get_text(), "hello");
    assert!(editor.can_undo());
    assert!(editor.undo());
    assert_eq!(editor.get_text(), "");
    assert!(editor.can_redo());
    assert!(editor.redo());
    assert_eq!(editor.get_text(), "hello");
    editor.insert_text(" ", 600);
    editor.insert_text("world", 700);
    assert_eq!(editor.get_text(), "hello world");
    editor.move_word_left(true);
    assert_eq!(editor.selected_text(), "world");
    editor.replace_selection("rust", 1_500);
    assert_eq!(editor.get_text(), "hello rust");
    assert!(editor.undo());
    assert_eq!(editor.get_text(), "hello world");
    assert!(editor.redo());
    assert_eq!(editor.get_text(), "hello rust");
    editor.move_word_left(false);
    assert_eq!(editor.get_selection().get_focus(), 6);
    editor.move_word_right(false);
    assert_eq!(editor.get_selection().get_focus(), 10);
    assert!(editor.delete_word_backward(2_500));
    assert_eq!(editor.get_text(), "hello ");
    let anchor: Rect = Rect::new(42.0, 128.0, 12.0, 20.0);
    let underlines: Vec<ImeUnderlineSpan> = vec![
        ImeUnderlineSpan::new(0, 6, ImeUnderlineStyle::Thick),
        ImeUnderlineSpan::new(6, 12, ImeUnderlineStyle::Thin),
    ];
    editor.update_ime_preedit("你好世界".to_string(), 0, 6, underlines, anchor);
    assert!(editor.get_ime_preedit().is_composing());
    assert_eq!(editor.get_ime_preedit().get_candidate_anchor_rect(), anchor);
    assert_eq!(editor.get_ime_preedit().get_underlines().len(), 2);
    assert_eq!(editor.get_text(), "hello ");
    assert_eq!(editor.composed_display_text(), "hello 你好世界");
    editor.cancel_ime_preedit();
    assert!(!editor.get_ime_preedit().is_composing());
    assert_eq!(editor.composed_display_text(), "hello ");
    editor.update_ime_preedit("世界".to_string(), 0, 6, Vec::new(), anchor);
    editor.commit_ime_preedit("世界🚀", 3_000);
    assert!(!editor.get_ime_preedit().is_composing());
    assert_eq!(editor.get_text(), "hello 世界🚀");
    assert!(editor.delete_backward(4_000));
    assert_eq!(editor.get_text(), "hello 世界");
    assert!(editor.undo());
    assert_eq!(editor.get_text(), "hello 世界🚀");
    assert!(editor.undo());
    assert_eq!(editor.get_text(), "hello ");
}

#[test]
fn system_clipboard_and_os_theme_contracts() {
    assert_eq!(
        SystemCapabilities::parse_windows_apps_use_light_theme(0),
        ThemeMode::Dark
    );
    assert_eq!(
        SystemCapabilities::parse_windows_apps_use_light_theme(1),
        ThemeMode::Light
    );
    assert_eq!(
        SystemCapabilities::parse_linux_theme_hint("'prefer-dark'"),
        Some(ThemeMode::Dark)
    );
    assert_eq!(
        SystemCapabilities::parse_linux_theme_hint("Adwaita:dark"),
        Some(ThemeMode::Dark)
    );
    assert_eq!(
        SystemCapabilities::parse_linux_theme_hint("Yaru-light"),
        Some(ThemeMode::Light)
    );
    assert_eq!(SystemCapabilities::parse_linux_theme_hint("   "), None);
    assert_eq!(
        SystemCapabilities::parse_colorfgbg_theme_hint("15;0"),
        Some(ThemeMode::Dark)
    );
    assert_eq!(
        SystemCapabilities::parse_colorfgbg_theme_hint("0;15"),
        Some(ThemeMode::Light)
    );
    SystemCapabilities::clear_theme_query_bridge();
    let live_theme: ThemeMode = SystemCapabilities::query_system_theme_mode();
    assert!(matches!(live_theme, ThemeMode::Light | ThemeMode::Dark));
    SystemCapabilities::register_theme_query_bridge(bridged_theme_reader_dark);
    assert_eq!(
        SystemCapabilities::query_system_theme_mode(),
        ThemeMode::Dark
    );
    SystemCapabilities::clear_theme_query_bridge();
    SystemCapabilities::clear_clipboard_read_bridge();
    let original_clipboard: Option<String> = read_system_clipboard();
    SystemCapabilities::register_clipboard_read_bridge(bridged_clipboard_reader_sample);
    assert_eq!(
        read_system_clipboard().as_deref(),
        Some("bridged-clipboard-payload")
    );
    SystemCapabilities::clear_clipboard_read_bridge();
    let probe_text: &str = "euv-runtime-prod-clipboard-probe-你好";
    let _: bool = write_system_clipboard(probe_text);
    assert_eq!(read_system_clipboard().as_deref(), Some(probe_text));
    if let Some(previous_text) = original_clipboard {
        let _: bool = write_system_clipboard(&previous_text);
    } else {
        clear_clipboard_cache();
    }
}
