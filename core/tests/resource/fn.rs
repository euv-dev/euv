use super::*;

#[test]
fn resource_activity_flag_and_frame_poll_pacer_prevent_hot_polling() {
    let flag: ResourceActivityFlag = ResourceActivityFlag::default();
    assert_eq!(flag.state(), RESOURCE_ACTIVITY_IDLE);
    assert!(!flag.is_active());
    assert!(!flag.has_flag(RESOURCE_ACTIVITY_PLAYING));
    let mut last_gen: u64 = flag.generation();
    assert_eq!(flag.poll_changed(&mut last_gen), None);
    assert!(flag.set_flag(RESOURCE_ACTIVITY_PLAYING, true));
    assert!(!flag.set_flag(RESOURCE_ACTIVITY_PLAYING, true));
    assert!(flag.is_active());
    assert!(flag.has_flag(RESOURCE_ACTIVITY_PLAYING));
    assert_eq!(
        flag.poll_changed(&mut last_gen),
        Some(RESOURCE_ACTIVITY_PLAYING)
    );
    assert_eq!(flag.poll_changed(&mut last_gen), None);
    assert!(flag.set_flag(RESOURCE_ACTIVITY_LOADING | RESOURCE_ACTIVITY_DECODING, true));
    assert!(flag.has_flag(RESOURCE_ACTIVITY_PLAYING | RESOURCE_ACTIVITY_LOADING));
    assert!(flag.set_flag(RESOURCE_ACTIVITY_PLAYING, false));
    assert!(!flag.has_flag(RESOURCE_ACTIVITY_PLAYING));
    assert!(flag.set_state(RESOURCE_ACTIVITY_RECORDING));
    assert!(!flag.set_state(RESOURCE_ACTIVITY_RECORDING));
    assert_eq!(flag.state(), RESOURCE_ACTIVITY_RECORDING);
    let bumped: u64 = flag.bump_generation();
    assert_eq!(bumped, flag.generation());
    assert!(flag.set_state(RESOURCE_ACTIVITY_IDLE));
    assert!(!flag.is_active());
    let mut pacer: FramePollPacer = FramePollPacer::default();
    assert_eq!(pacer.get_interval_ms(), RESOURCE_DEFAULT_POLL_INTERVAL_MS);
    let g0: u64 = flag.generation();
    assert!(pacer.try_acquire_poll(1000, g0));
    assert!(!pacer.should_poll(1016, g0));
    assert!(!pacer.try_acquire_poll(1080, g0));
    let _: u64 = flag.bump_generation();
    let g1: u64 = flag.generation();
    assert!(pacer.try_acquire_poll(1088, g1));
    assert!(!pacer.try_acquire_poll(1150, g1));
    assert!(pacer.try_acquire_poll(1088 + RESOURCE_DEFAULT_POLL_INTERVAL_MS, g1));
}

#[test]
fn resource_budgeted_channel_enforces_item_and_time_budgets() {
    let ch: BudgetedEventChannel<u32> = BudgetedEventChannel::default();
    let empty_receipt: ResourceDrainReceipt = ch.drain_within_budget(8, 0, |_: u32| {});
    assert_eq!(empty_receipt.get_drained_count(), 0);
    assert!(!empty_receipt.get_deferred_by_budget());
    for idx in 0..5u32 {
        assert!(ch.push(idx));
    }
    let mut batch1: Vec<u32> = Vec::new();
    let r1: ResourceDrainReceipt = ch.drain_within_budget(2, 0, |v: u32| batch1.push(v));
    assert_eq!(batch1, vec![0, 1]);
    assert_eq!(r1.get_drained_count(), 2);
    assert!(r1.get_deferred_by_budget());
    let mut batch2: Vec<u32> = Vec::new();
    let r2: ResourceDrainReceipt = ch.drain_within_budget(10, 1, |v: u32| {
        batch2.push(v);
        sleep(Duration::from_millis(2));
    });
    assert_eq!(r2.get_drained_count(), 1);
    assert!(r2.get_deferred_by_budget());
    let mut batch3: Vec<u32> = Vec::new();
    let r3: ResourceDrainReceipt = ch.drain_within_budget(10, 0, |v: u32| batch3.push(v));
    assert_eq!(batch3, vec![3, 4]);
    assert_eq!(r3.get_drained_count(), 2);
    assert!(!r3.get_deferred_by_budget());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let tx: Sender<u32> = ch.sender();
        assert!(tx.send(99).is_ok());
        let mut out: Vec<u32> = Vec::new();
        let r4: ResourceDrainReceipt = ch.drain_within_budget(4, 0, |v: u32| out.push(v));
        assert_eq!(out, vec![99]);
        assert_eq!(r4.get_drained_count(), 1);
    }
}

#[test]
fn resource_isolation_pool_and_cached_snapshot_offload_and_recover() {
    assert_eq!(recommended_background_worker_count(1), 1);
    assert_eq!(recommended_background_worker_count(2), 2);
    assert_eq!(recommended_background_worker_count(4), 2);
    assert_eq!(recommended_background_worker_count(6), 2);
    assert_eq!(recommended_background_worker_count(8), 2);
    assert_eq!(recommended_background_worker_count(12), 4);
    assert_eq!(
        recommended_background_worker_count(64),
        RESOURCE_ISOLATION_MAX_WORKERS
    );
    apply_background_thread_qos(ResourcePriority::Background);
    apply_background_thread_qos(ResourcePriority::Media);
    apply_background_thread_qos(ResourcePriority::Interactive);
    let pool: ResourceIsolationPool = ResourceIsolationPool::with_workers(2);
    assert!(pool.worker_count() >= 1);
    let done: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    for prio in [
        ResourcePriority::Background,
        ResourcePriority::Media,
        ResourcePriority::Interactive,
    ] {
        let done_c: Arc<AtomicUsize> = Arc::clone(&done);
        pool.submit(prio, move || {
            let _: usize = done_c.fetch_add(1, Ordering::AcqRel);
        });
    }
    pool.submit(ResourcePriority::Background, || {
        panic!("isolated worker panic test");
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(3);
    while pool.completed_count() < 4 && Instant::now() < deadline {
        sleep(Duration::from_millis(5));
    }
    assert_eq!(done.load(Ordering::Acquire), 3);
    assert_eq!(pool.submitted_count(), 4);
    assert_eq!(pool.completed_count(), 4);
    assert_eq!(pool.in_flight_count(), 0);
    let snap: CachedResourceSnapshot<Vec<String>> = CachedResourceSnapshot::new(500);
    assert_eq!(snap.try_get(), None);
    assert_eq!(snap.version(), 0);
    assert!(!snap.is_refreshing());
    assert!(snap.trigger_refresh_if_stale(&pool, 1000, || {
        vec!["voice-a".to_string(), "voice-b".to_string()]
    }));
    let snap_deadline: Instant = Instant::now() + Duration::from_secs(3);
    while snap.version() < 1 && Instant::now() < snap_deadline {
        sleep(Duration::from_millis(5));
    }
    assert_eq!(
        snap.try_get(),
        Some(vec!["voice-a".to_string(), "voice-b".to_string()])
    );
    assert!(!snap.trigger_refresh_if_stale(&pool, 1200, || vec!["stale".to_string()]));
    snap.invalidate();
    assert!(snap.trigger_refresh_if_stale(&pool, 1250, || {
        panic!("simulated loader failure");
    }));
    let panic_deadline: Instant = Instant::now() + Duration::from_secs(3);
    while snap.is_refreshing() && Instant::now() < panic_deadline {
        sleep(Duration::from_millis(5));
    }
    assert!(!snap.is_refreshing());
    assert!(snap.trigger_refresh_if_stale(&pool, 2000, || vec!["reloaded".to_string()]));
    let reload_deadline: Instant = Instant::now() + Duration::from_secs(3);
    while snap.version() < 2 && Instant::now() < reload_deadline {
        sleep(Duration::from_millis(5));
    }
    assert_eq!(snap.try_get(), Some(vec!["reloaded".to_string()]));
    let global_pool: &ResourceIsolationPool = ResourceIsolationPool::global();
    assert!(global_pool.worker_count() >= 1);
}

#[test]
fn resource_pool_reserves_media_worker_from_background_starvation() {
    let pool: ResourceIsolationPool = ResourceIsolationPool::with_workers(2);
    let release_bg: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let bg_started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let media_done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let bg_started_c: Arc<AtomicBool> = Arc::clone(&bg_started);
    let release_bg_c: Arc<AtomicBool> = Arc::clone(&release_bg);
    pool.submit(ResourcePriority::Background, move || {
        bg_started_c.store(true, Ordering::Release);
        while !release_bg_c.load(Ordering::Acquire) {
            sleep(Duration::from_millis(2));
        }
    });
    let start_deadline: Instant = Instant::now() + Duration::from_secs(2);
    while !bg_started.load(Ordering::Acquire) && Instant::now() < start_deadline {
        sleep(Duration::from_millis(2));
    }
    assert!(bg_started.load(Ordering::Acquire));
    let media_done_c: Arc<AtomicBool> = Arc::clone(&media_done);
    pool.submit(ResourcePriority::Media, move || {
        media_done_c.store(true, Ordering::Release);
    });
    let media_deadline: Instant = Instant::now() + Duration::from_secs(2);
    while !media_done.load(Ordering::Acquire) && Instant::now() < media_deadline {
        sleep(Duration::from_millis(2));
    }
    assert!(media_done.load(Ordering::Acquire));
    release_bg.store(true, Ordering::Release);
}

#[test]
fn gpu_shaders_enforce_crisp_glyph_pixel_snapping_and_exact_texel_sampling() {
    assert!(WGSL_UI_SHADER.contains(
        "let snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);"
    ));
    assert!(WGSL_UI_SHADER.contains("textureLoad(glyph_atlas_r8, gc, 0).r"));
    assert!(WGSL_UI_SHADER.contains("textureLoad(glyph_atlas_rgba8, ec, 0)"));
    assert!(WGSL_UI_SHADER.contains("textureLoad(image_tex, ic, 0)"));
    assert!(!WGSL_UI_SHADER.contains("textureSample(glyph_atlas_r8"));
    assert!(MSL_UI_SHADER.contains(
        "bool snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);"
    ));
    assert!(MSL_UI_SHADER.contains("constexpr sampler nearest_sampler(mag_filter::nearest, min_filter::nearest, address::clamp_to_edge);"));
    assert!(MSL_UI_SHADER.contains("glyph_atlas_r8.sample(nearest_sampler, in.uv).r"));
    assert!(MSL_UI_SHADER.contains("glyph_atlas_rgba8.sample(nearest_sampler, in.uv)"));
    assert!(!MSL_UI_SHADER.contains("glyph_atlas_r8.sample(linear_sampler"));
    assert!(GLSL_ES3_UI_VERTEX_SHADER.contains(
        "bool snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);"
    ));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("texelFetch(u_glyph_r8, gc, 0).r"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("texelFetch(u_glyph_rgba8, ec, 0)"));
    assert!(!GLSL_ES3_UI_FRAGMENT_SHADER.contains("texture(u_glyph_r8"));
    #[cfg(not(target_arch = "wasm32"))]
    {
        assert!(HLSL_UI_SHADER.contains(
            "bool snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);"
        ));
        assert!(HLSL_UI_SHADER.contains("GlyphAtlasR8.Load(int3(gc, 0))"));
        assert!(HLSL_UI_SHADER.contains("GlyphAtlasRgba8.Load(int3(ec, 0))"));
        assert!(!HLSL_UI_SHADER.contains("GlyphAtlasR8.Sample(LinearSampler"));
    }
}
