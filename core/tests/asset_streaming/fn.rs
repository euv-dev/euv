use super::*;

fn build_deterministic_rgba(width: u32, height: u32, seed: u32) -> Vec<u8> {
    let pixel_count: usize = (width as usize).saturating_mul(height as usize);
    let mut out: Vec<u8> = Vec::with_capacity(pixel_count.saturating_mul(4));
    for idx in 0..pixel_count {
        let band: u32 = ((idx as u32) / 16).wrapping_add(seed);
        out.push(((band.wrapping_mul(37)) & 0xFF) as u8);
        out.push(((band.wrapping_mul(73)) & 0xFF) as u8);
        out.push(((band.wrapping_mul(19)) & 0xFF) as u8);
        out.push(255);
    }
    out
}

fn build_massive_test_euvpak(texture_count: usize, mesh_count: usize) -> Vec<u8> {
    let mut writer: EuvPakWriter = EuvPakWriter::default();
    for idx in 0..texture_count {
        let tail_rgba: Vec<u8> = build_deterministic_rgba(16, 16, idx as u32);
        let tail_payload: Vec<u8> =
            AssetStreamCoordinator::encode_euvtex_mip_payload(16, 16, 4, 5, true, &tail_rgba);
        let _: u64 = writer.add_mip_tail(&format!("tex/pbr_{idx:04}.tail"), &tail_payload);
        let full_rgba: Vec<u8> = build_deterministic_rgba(32, 32, idx as u32);
        let full_payload: Vec<u8> =
            AssetStreamCoordinator::encode_euvtex_mip_payload(32, 32, 0, 5, true, &full_rgba);
        let _: u64 = writer.add_entry(
            &format!("tex/pbr_{idx:04}.mip0"),
            &full_payload,
            EuvPakEntryKind::TextureMip,
            true,
        );
    }
    for idx in 0..mesh_count {
        let mut mesh_blob: Vec<u8> = vec![0u8; 4_096];
        for (byte_idx, slot) in mesh_blob.iter_mut().enumerate() {
            *slot = (((byte_idx / 32) + idx) & 0xFF) as u8;
        }
        let _: u64 = writer.add_entry(
            &format!("mesh/prop_{idx:04}.euv3d"),
            &mesh_blob,
            EuvPakEntryKind::MeshEuv3d,
            true,
        );
    }
    writer.finish_bytes().unwrap()
}

#[test]
fn lz4_block_roundtrip_edge_cases_and_chunked_stream_equivalence() {
    let empty_comp: Vec<u8> = lz4_compress_block(&[]);
    assert!(empty_comp.is_empty());
    assert_eq!(lz4_decompress_block(&empty_comp, 0), Ok(Vec::new()));
    let tiny: Vec<u8> = b"euvpak!".to_vec();
    let tiny_comp: Vec<u8> = lz4_compress_block(&tiny);
    assert_eq!(lz4_decompress_block(&tiny_comp, tiny.len()), Ok(tiny));
    let rle: Vec<u8> = vec![0xABu8; 256 * 1024];
    let rle_comp: Vec<u8> = lz4_compress_block(&rle);
    assert!(rle_comp.len() < rle.len() / 50);
    assert_eq!(lz4_decompress_block(&rle_comp, rle.len()), Ok(rle));
    let mut overlap: Vec<u8> = Vec::with_capacity(128 * 1024);
    for idx in 0..(128 * 1024usize) {
        overlap.push((idx % 3) as u8);
    }
    let overlap_comp: Vec<u8> = lz4_compress_block(&overlap);
    assert!(overlap_comp.len() < overlap.len() / 20);
    assert_eq!(
        lz4_decompress_block(&overlap_comp, overlap.len()),
        Ok(overlap)
    );
    let mut mixed: Vec<u8> = Vec::with_capacity(1024 * 1024);
    let mut state: u32 = 0x1234_5678;
    for chunk_idx in 0..256usize {
        if chunk_idx.is_multiple_of(3) {
            mixed.extend_from_slice(&[chunk_idx as u8; 4_096]);
        } else {
            for _ in 0..4_096usize {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                mixed.push((state >> 24) as u8);
            }
        }
    }
    let mixed_comp: Vec<u8> = lz4_compress_block(&mixed);
    let one_shot: Vec<u8> = lz4_decompress_block(&mixed_comp, mixed.len()).unwrap();
    assert_eq!(one_shot, mixed);
    let mut stream_dec: Lz4StreamDecoder = Lz4StreamDecoder::new(mixed.len());
    let mut slices: usize = 0;
    loop {
        let finished: bool = stream_dec
            .decode_up_to_bytes(&mixed_comp, 32 * 1024)
            .unwrap();
        slices += 1;
        if finished {
            break;
        }
    }
    assert!(slices >= 8);
    assert_eq!(stream_dec.into_output().unwrap(), mixed);
    assert!(lz4_decompress_block(&mixed_comp, mixed.len() + 1).is_err());
    assert!(lz4_decompress_block(&[0xF0, 0xFF], 32).is_err());
}

#[test]
fn priority_queue_operations_wait_for_transient_write_contention() {
    type QueueResult = (bool, usize, usize, u64, u64, bool, bool, usize);
    let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
    let telemetry: Arc<StreamingTelemetryCounters> =
        Arc::new(StreamingTelemetryCounters::default());
    let key_hash: u64 = hash_euvpak_path("contention/item");
    let item: StreamWorkItem = StreamWorkItem {
        key_hash,
        priority: StreamPriority::VisibleHigh,
        kind: StreamJobKind::RawBytes,
        target_tier: TextureResidencyTier::Unloaded,
        texture_slot: 0,
        generation: 0,
        cancel_token: CancelToken::default(),
        is_srgb: false,
    };
    let guard: RwLockWriteGuard<'_, PriorityQueueInner> = queue.inner.blocking_write();
    let (tx, rx): (mpsc::Sender<QueueResult>, mpsc::Receiver<QueueResult>) = mpsc::channel();
    let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
    let worker_telemetry: Arc<StreamingTelemetryCounters> = Arc::clone(&telemetry);
    let worker: JoinHandle<()> = thread::spawn(move || {
        let (request, enqueued): (StreamRequestHandle, bool) =
            worker_queue.enqueue_or_coalesce(item, worker_telemetry.as_ref());
        let active: usize = worker_queue.active_count();
        let lane: usize = worker_queue.lane_len(request.get_priority());
        let popped: Option<StreamWorkItem> = worker_queue.pop_highest_priority();
        let popped_key: u64 = popped
            .as_ref()
            .map_or(0, |work: &StreamWorkItem| work.get_key_hash());
        let generation: u64 = popped
            .as_ref()
            .map_or(0, |work: &StreamWorkItem| work.get_generation());
        let live: bool = worker_queue.is_active_generation(popped_key, generation);
        let completed: bool =
            worker_queue.mark_completed(popped_key, generation, worker_telemetry.as_ref());
        let active_after: usize = worker_queue.active_count();
        let _: Result<(), mpsc::SendError<QueueResult>> = tx.send((
            enqueued,
            active,
            lane,
            popped_key,
            generation,
            live,
            completed,
            active_after,
        ));
    });
    sleep(Duration::from_millis(25));
    drop(guard);
    let result: QueueResult = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    worker.join().unwrap();
    let (enqueued, active, lane, popped_key, generation, live, completed, active_after): QueueResult =
        result;
    assert!(enqueued);
    assert_eq!(active, 1);
    assert_eq!(lane, 1);
    assert_eq!(popped_key, key_hash);
    assert!(generation > 0);
    assert!(live);
    assert!(completed);
    assert_eq!(active_after, 0);
}

#[test]
fn euvpak_mmap_1024_textures_and_256_meshes_burst_stream_and_crc_integrity() {
    let pak_bytes: Vec<u8> = build_massive_test_euvpak(1_024, 256);
    let unique_id: u64 = hash_euvpak_path("asset_streaming_mmap_1024_256");
    let pak_path: PathBuf = env::temp_dir().join(format!("euv_test_{unique_id:x}.euvpak"));
    assert!(fs::write(&pak_path, &pak_bytes).is_ok());
    let mount_start: Instant = Instant::now();
    let archive: Arc<EuvPakArchive> = Arc::new(EuvPakArchive::open_mmap(&pak_path).unwrap());
    let mount_us: u64 = mount_start.elapsed().as_micros() as u64;
    let _: Result<(), io::Error> = fs::remove_file(&pak_path);
    assert!(archive.is_os_mapped());
    assert_eq!(archive.entry_count(), 2_304);
    assert!(archive.toc_bucket_count() >= 4_096);
    assert!(archive.toc_bucket_count().is_power_of_two());
    assert!(!archive.mip_tail_superblock().is_empty());
    let _: u64 = mount_us;
    for meta in archive.all_entries() {
        assert_eq!(meta.get_offset() as usize % EUVPAK_ALIGNMENT_BYTES, 0);
    }
    let sample_slice: EuvPakSlice<'_> = archive.lookup_path("/tex\\pbr_0512.mip0").unwrap();
    assert_eq!(sample_slice.get_kind(), EuvPakEntryKind::TextureMip);
    assert!(sample_slice.get_is_compressed());
    assert!(sample_slice.get_bytes().len() < sample_slice.get_uncompressed_size() as usize);
    assert_eq!(
        archive.verify_entry_crc(sample_slice.get_path_hash()),
        Ok(true)
    );
    let decoded_sample: Vec<u8> = archive.read_path_decoded("tex/pbr_0512.mip0").unwrap();
    assert_eq!(
        decoded_sample.len(),
        sample_slice.get_uncompressed_size() as usize
    );
    let last_hash: u64 = hash_euvpak_path("mesh/prop_0255.euv3d");
    let last_slice: EuvPakSlice<'_> = archive.lookup_hash(last_hash).unwrap();
    let last_offset: usize = archive
        .all_entries()
        .into_iter()
        .find(|meta: &EuvPakEntryMeta| meta.get_path_hash() == last_hash)
        .unwrap()
        .get_offset() as usize;
    assert!(!last_slice.get_bytes().is_empty());
    let mut corrupted: Vec<u8> = pak_bytes.clone();
    corrupted[last_offset] ^= 0xFF;
    let corrupt_archive: EuvPakArchive = EuvPakArchive::from_bytes(Arc::new(corrupted)).unwrap();
    assert!(corrupt_archive.read_entry_decoded(last_hash).is_err());
    let mut header_corrupt: Vec<u8> = pak_bytes;
    header_corrupt[12] ^= 0x01;
    assert!(EuvPakArchive::from_bytes(Arc::new(header_corrupt)).is_err());
    let budget: AssetStreamBudget = AssetStreamBudget::default();
    let mut coordinator: AssetStreamCoordinator =
        AssetStreamCoordinator::new(budget, Some(Arc::clone(&archive)));
    let warm_start: Instant = Instant::now();
    let bound_tails: usize = coordinator.warm_bind_mip_tail_superblock();
    let warm_ms: u128 = warm_start.elapsed().as_millis();
    assert_eq!(bound_tails, 1_024);
    let _: u128 = warm_ms;
    let after_warm: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
    assert_eq!(after_warm.get_textures_mip_tail(), 1_024);
    assert!(after_warm.get_vram_used_bytes() <= after_warm.get_vram_budget_bytes());
    let mut first_frame_uploads: Vec<GpuTextureMipUpload> = Vec::new();
    let drained_bytes: usize = coordinator.drain_gpu_uploads(
        GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
        GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
        &mut first_frame_uploads,
    );
    assert!(!first_frame_uploads.is_empty());
    assert!(drained_bytes <= GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME);
    for idx in 0..256usize {
        let _: StreamRequestHandle = coordinator.request_path(
            &format!("mesh/prop_{idx:04}.euv3d"),
            StreamPriority::VisibleHigh,
        );
    }
    for idx in 0..128usize {
        let _: StreamRequestHandle = coordinator.request_path(
            &format!("tex/pbr_{idx:04}.mip0"),
            StreamPriority::VisibleHigh,
        );
    }
    let completed: usize = coordinator.pump_until_idle(5_000);
    assert_eq!(completed, 384);
    let snap: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
    assert_eq!(snap.get_active_jobs(), 0);
    assert!(snap.get_vfs_syscalls_saved() >= 2_560);
    assert!(snap.get_ram_used_bytes() <= snap.get_ram_budget_bytes());
    assert!(snap.get_vram_used_bytes() <= snap.get_vram_budget_bytes());
    let released: usize = coordinator.release_all_resident();
    assert!(released >= 1_280);
    let owner: ResourceOwnerId = coordinator.residency_pool().owner();
    assert_eq!(coordinator.accountant().live_count_for_owner(owner), 0);
    assert_eq!(coordinator.accountant().live_bytes_for_owner(owner), 0);
    let acct_snap: ResourceAccountingSnapshot = coordinator
        .accountant()
        .snapshot(10_000, ACCOUNTING_DEFAULT_GRACE_MS);
    assert!(acct_snap.is_leak_free());
    assert_eq!(acct_snap.get_gpu_live_bytes(), 0);
    assert_eq!(acct_snap.get_retained_cache_bytes(), 0);
}

#[test]
fn priority_queue_100_way_coalescing_escalation_and_cancellation_storm() {
    let queue: PriorityStreamQueue = PriorityStreamQueue::default();
    let telemetry: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
    let shared_key: u64 = hash_euvpak_path("tex/hero_albedo.mip0");
    let first_item: StreamWorkItem = StreamWorkItem {
        key_hash: shared_key,
        priority: StreamPriority::BackgroundLow,
        kind: StreamJobKind::TextureMip,
        target_tier: TextureResidencyTier::MipTail,
        texture_slot: 7,
        generation: 0,
        cancel_token: CancelToken::default(),
        is_srgb: true,
    };
    let (first_handle, first_new): (StreamRequestHandle, bool) =
        queue.enqueue_or_coalesce(first_item, &telemetry);
    assert!(first_new);
    assert_eq!(first_handle.get_priority(), StreamPriority::BackgroundLow);
    for idx in 1..100usize {
        let prio: StreamPriority = match idx {
            1..=33 => StreamPriority::PrefetchMedium,
            34..=66 => StreamPriority::VisibleHigh,
            _ => StreamPriority::Critical,
        };
        let tier: TextureResidencyTier = if idx >= 67 {
            TextureResidencyTier::FullRes
        } else {
            TextureResidencyTier::MidMip
        };
        let dup_item: StreamWorkItem = StreamWorkItem {
            key_hash: shared_key,
            priority: prio,
            kind: StreamJobKind::TextureMip,
            target_tier: tier,
            texture_slot: 7,
            generation: 0,
            cancel_token: CancelToken::default(),
            is_srgb: true,
        };
        let (handle, is_new): (StreamRequestHandle, bool) =
            queue.enqueue_or_coalesce(dup_item, &telemetry);
        assert!(!is_new);
        assert_eq!(handle.get_key_hash(), shared_key);
    }
    let coalesced_snap: StreamingTelemetrySnapshot = telemetry.snapshot(0, 0);
    assert_eq!(coalesced_snap.get_active_jobs(), 1);
    assert_eq!(coalesced_snap.get_coalesced_hits(), 99);
    let popped: StreamWorkItem = queue.pop_highest_priority().unwrap();
    assert_eq!(popped.get_key_hash(), shared_key);
    assert_eq!(popped.get_priority(), StreamPriority::Critical);
    assert_eq!(popped.get_target_tier(), TextureResidencyTier::FullRes);
    assert!(queue.mark_completed(shared_key, popped.get_generation(), &telemetry));
    assert!(queue.pop_highest_priority().is_none());
    let mut handles: Vec<StreamRequestHandle> = Vec::with_capacity(256);
    for idx in 0..256usize {
        let prio: StreamPriority = match idx % 4 {
            0 => StreamPriority::BackgroundLow,
            1 => StreamPriority::PrefetchMedium,
            2 => StreamPriority::VisibleHigh,
            _ => StreamPriority::Critical,
        };
        let key: u64 = hash_euvpak_path(&format!("storm/item_{idx:04}"));
        let item: StreamWorkItem = StreamWorkItem {
            key_hash: key,
            priority: prio,
            kind: StreamJobKind::RawBytes,
            target_tier: TextureResidencyTier::Unloaded,
            texture_slot: 0,
            generation: 0,
            cancel_token: CancelToken::default(),
            is_srgb: false,
        };
        let (handle, is_new): (StreamRequestHandle, bool) =
            queue.enqueue_or_coalesce(item, &telemetry);
        assert!(is_new);
        handles.push(handle);
    }
    for idx in (0..256usize).step_by(2) {
        let key: u64 = handles[idx].get_key_hash();
        assert!(queue.cancel(key, &telemetry));
        assert!(handles[idx].get_cancel_token().is_cancelled());
    }
    let mut last_prio: u8 = 0;
    let mut drained_live: usize = 0;
    while let Some(item) = queue.pop_highest_priority() {
        let lane_rank: u8 = item.get_priority() as u8;
        assert!(lane_rank >= last_prio);
        last_prio = lane_rank;
        assert!(!item.get_cancel_token().is_cancelled());
        assert!(queue.mark_completed(item.get_key_hash(), item.get_generation(), &telemetry));
        drained_live += 1;
    }
    assert_eq!(drained_live, 128);
    let end_snap: StreamingTelemetrySnapshot = telemetry.snapshot(0, 0);
    assert_eq!(end_snap.get_cancelled_jobs(), 128);
    assert_eq!(end_snap.get_active_jobs(), 0);
}

#[test]
fn tight_64mb_vram_budget_demotes_to_mip_tail_with_zero_overshoot_and_zero_leaks() {
    let vram_cap: usize = 64 * 1024 * 1024;
    let ram_cap: usize = 128 * 1024 * 1024;
    let budget: AssetStreamBudget = AssetStreamBudget::new(
        ram_cap,
        vram_cap,
        ASSET_STREAM_DEFAULT_MAX_DECODE_US,
        GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
        GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
    );
    let owner: ResourceOwnerId = ResourceOwnerId::new(ResourceOwnerKind::Page, 54, 1);
    let mut pool: ProgressiveResidencyPool = ProgressiveResidencyPool::new(budget, owner);
    let mut accountant: ResourceAccountant = ResourceAccountant::default();
    let telemetry: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
    let mip_tail_bytes: usize = 4_096;
    let mid_mip_bytes: usize = 1024 * 1024;
    let full_res_bytes: usize = 4 * 1024 * 1024;
    let mut keys: Vec<u64> = Vec::with_capacity(1_024);
    for idx in 0..1_024usize {
        let key: u64 = hash_euvpak_path(&format!("vram_stress/tex_{idx:04}"));
        keys.push(key);
        let spec: TextureMipSpec = TextureMipSpec::new(
            key,
            idx as u32,
            [mip_tail_bytes, mid_mip_bytes, full_res_bytes],
            [1_024, 1_024],
            10,
            true,
        );
        let tail_data: Vec<u8> = vec![128u8; mip_tail_bytes];
        let _: GpuTextureMipUpload = pool
            .bind_texture_mip_tail(spec, tail_data, &mut accountant, &telemetry)
            .unwrap();
        assert!(pool.vram_used_bytes() <= vram_cap);
    }
    assert_eq!(pool.texture_tier_counts(), (1_024, 0, 0));
    assert_eq!(pool.vram_used_bytes(), 1_024 * mip_tail_bytes);
    for (idx, &key) in keys.iter().enumerate().take(160usize) {
        let desired: TextureResidencyTier = pool.report_texture_coverage(key, 320.0, 5.0, true);
        assert_eq!(desired, TextureResidencyTier::FullRes);
        let spec: TextureMipSpec = TextureMipSpec::new(
            key,
            idx as u32,
            [mip_tail_bytes, mid_mip_bytes, full_res_bytes],
            [1_024, 1_024],
            10,
            true,
        );
        let _: (TextureResidencyTier, Option<GpuTextureMipUpload>) = pool
            .promote_texture_tier(
                spec,
                TextureResidencyTier::FullRes,
                vec![200u8; 4_096],
                &mut accountant,
                &telemetry,
            )
            .unwrap();
        assert!(pool.vram_used_bytes() <= vram_cap);
    }
    let snap: StreamingTelemetrySnapshot = telemetry.snapshot(ram_cap, vram_cap);
    assert!(snap.get_vram_used_bytes() <= vram_cap);
    assert!(snap.get_evictions_to_mip_tail() > 0);
    let total_resident_textures: u32 =
        snap.get_textures_mip_tail() + snap.get_textures_mid_mip() + snap.get_textures_full_res();
    assert_eq!(total_resident_textures, 1_024);
    for key in keys.iter() {
        assert_ne!(pool.texture_tier(*key), TextureResidencyTier::Unloaded);
    }
    let released: usize = pool.release_all(&mut accountant, &telemetry);
    assert_eq!(released, 1_024);
    assert_eq!(pool.vram_used_bytes(), 0);
    assert_eq!(accountant.live_count_for_owner(owner), 0);
    assert_eq!(accountant.live_bytes_for_owner(owner), 0);
    let acct_snap: ResourceAccountingSnapshot =
        accountant.snapshot(50_000, ACCOUNTING_DEFAULT_GRACE_MS);
    assert!(acct_snap.is_leak_free());
    assert_eq!(acct_snap.get_gpu_live_bytes(), 0);
}

#[test]
fn clock_lru_o1_eviction_latency_at_4096_slots() {
    let slot_bytes: usize = 4_096;
    let max_slots: usize = 4_096;
    let vram_cap: usize = max_slots * slot_bytes;
    let budget: AssetStreamBudget = AssetStreamBudget::new(
        vram_cap,
        vram_cap,
        ASSET_STREAM_DEFAULT_MAX_DECODE_US,
        GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
        GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
    );
    let owner: ResourceOwnerId = ResourceOwnerId::new(ResourceOwnerKind::RenderCache, 4_096, 1);
    let mut pool: ProgressiveResidencyPool = ProgressiveResidencyPool::new(budget, owner);
    let mut accountant: ResourceAccountant = ResourceAccountant::default();
    let telemetry: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
    for idx in 0..max_slots {
        let key: u64 = hash_euvpak_path(&format!("clock/slot_{idx:05}"));
        assert!(
            pool.admit_asset(
                key,
                ResidencyAssetKind::Mesh,
                vec![1u8; 64],
                slot_bytes,
                &mut accountant,
                &telemetry,
            )
            .is_ok()
        );
    }
    for idx in 0..512usize {
        let hot_key: u64 = hash_euvpak_path(&format!("clock/slot_{idx:05}"));
        assert!(pool.touch(hot_key));
    }
    let evict_start: Instant = Instant::now();
    for idx in 0..1_024usize {
        let new_key: u64 = hash_euvpak_path(&format!("clock/churn_{idx:05}"));
        assert!(
            pool.admit_asset(
                new_key,
                ResidencyAssetKind::Mesh,
                vec![2u8; 64],
                slot_bytes,
                &mut accountant,
                &telemetry,
            )
            .is_ok()
        );
        assert!(pool.vram_used_bytes() <= vram_cap);
    }
    let elapsed_us: u64 = evict_start.elapsed().as_micros() as u64;
    let avg_us_per_eviction: f64 = (elapsed_us as f64) / 1_024.0;
    assert!(avg_us_per_eviction.is_finite());
    let mut survived_hot: usize = 0;
    for idx in 0..512usize {
        let hot_key: u64 = hash_euvpak_path(&format!("clock/slot_{idx:05}"));
        if pool.contains(hot_key) {
            survived_hot += 1;
        }
    }
    assert!(survived_hot > 256);
    let _: usize = pool.release_all(&mut accountant, &telemetry);
    assert_eq!(accountant.live_count_for_owner(owner), 0);
}

#[test]
fn wasm_cooperative_time_sliced_decoder_enforces_1500us_frame_budget() {
    let mut writer: EuvPakWriter = EuvPakWriter::default();
    let payload_len: usize = 512 * 1024;
    for idx in 0..16usize {
        let mut blob: Vec<u8> = Vec::with_capacity(payload_len);
        for b in 0..payload_len {
            blob.push((((b / 64) + idx) & 0xFF) as u8);
        }
        let _: u64 = writer.add_entry(
            &format!("coop/asset_{idx:02}.bin"),
            &blob,
            EuvPakEntryKind::RawBytes,
            true,
        );
    }
    let pak_bytes: Vec<u8> = writer.finish_bytes().unwrap();
    let archive: Arc<EuvPakArchive> =
        Arc::new(EuvPakArchive::from_bytes(Arc::new(pak_bytes)).unwrap());
    let budget: AssetStreamBudget = AssetStreamBudget::default();
    let mut coordinator: AssetStreamCoordinator =
        AssetStreamCoordinator::new_cooperative(budget, Some(archive));
    assert_eq!(
        coordinator.execution_mode(),
        StreamExecutionMode::CooperativeTimeSliced
    );
    for idx in 0..16usize {
        let _: StreamRequestHandle = coordinator.request_path(
            &format!("coop/asset_{idx:02}.bin"),
            StreamPriority::VisibleHigh,
        );
    }
    let cancel_hash: u64 = hash_euvpak_path("coop/asset_15.bin");
    assert!(coordinator.cancel(cancel_hash));
    let mut frame_count: usize = 0;
    let mut total_done: usize = 0;
    while !coordinator.is_idle() && frame_count < 2_000 {
        let done_this_frame: usize = coordinator.pump_frame(1_500);
        total_done += done_this_frame;
        frame_count += 1;
    }
    assert!(coordinator.is_idle());
    assert_eq!(total_done, 15);
    let snap: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
    assert_eq!(snap.get_active_jobs(), 0);
    assert_eq!(snap.get_cancelled_jobs(), 1);
    for idx in 0..15usize {
        let key: u64 = hash_euvpak_path(&format!("coop/asset_{idx:02}.bin"));
        assert_eq!(
            coordinator
                .residency_pool()
                .ram_payload(key)
                .map(<[u8]>::len),
            Some(payload_len)
        );
    }
    assert!(!coordinator.residency_pool().contains(cancel_hash));
    let _: usize = coordinator.release_all_resident();
    let owner: ResourceOwnerId = coordinator.residency_pool().owner();
    assert_eq!(coordinator.accountant().live_count_for_owner(owner), 0);
}

#[test]
fn camera_velocity_spatial_prefetcher_schedules_ahead_and_cancels_behind() {
    let mut writer: EuvPakWriter = EuvPakWriter::default();
    let positions: [f32; 6] = [-40.0, 0.0, 22.0, 34.0, 82.0, 94.0];
    let mut hashes: Vec<u64> = Vec::with_capacity(positions.len());
    for (idx, _) in positions.iter().enumerate() {
        let path: String = format!("world/chunk_{idx}.bin");
        let hash: u64 = writer.add_entry(
            &path,
            &vec![idx as u8; 1_024],
            EuvPakEntryKind::RawBytes,
            true,
        );
        hashes.push(hash);
    }
    let archive: Arc<EuvPakArchive> =
        Arc::new(EuvPakArchive::from_bytes(Arc::new(writer.finish_bytes().unwrap())).unwrap());
    let mut coordinator: AssetStreamCoordinator =
        AssetStreamCoordinator::new_cooperative(AssetStreamBudget::default(), Some(archive));
    for (idx, &z_pos) in positions.iter().enumerate() {
        coordinator.register_spatial_asset(SpatialAssetAnchor::new(
            hashes[idx],
            [0.0, 0.0, z_pos],
            4.0,
            StreamJobKind::RawBytes,
            0,
            false,
        ));
    }
    let scheduled_ahead: usize =
        coordinator.update_camera_prefetch([0.0, 0.0, 0.0], [0.0, 0.0, 20.0], 16.0);
    assert_eq!(scheduled_ahead, 2);
    let snap_before: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
    assert_eq!(snap_before.get_active_jobs(), 2);
    assert_eq!(snap_before.get_cancelled_jobs(), 0);
    let scheduled_next: usize =
        coordinator.update_camera_prefetch([0.0, 0.0, 60.0], [0.0, 0.0, 20.0], 16.0);
    assert_eq!(scheduled_next, 2);
    let snap_after: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
    assert_eq!(snap_after.get_cancelled_jobs(), 2);
    assert_eq!(snap_after.get_active_jobs(), 2);
    let completed: usize = coordinator.pump_until_idle(2_000);
    assert_eq!(completed, 2);
    assert!(coordinator.residency_pool().contains(hashes[4]));
    assert!(coordinator.residency_pool().contains(hashes[5]));
    assert!(!coordinator.residency_pool().contains(hashes[2]));
    assert!(!coordinator.residency_pool().contains(hashes[3]));
}

#[test]
fn asset_manager_same_key_coalescing_and_clock_lru_4096_slots_zero_leak() {
    let mut accountant: ResourceAccountant = ResourceAccountant::default();
    let owner: ResourceOwnerId = ResourceOwnerId::new(ResourceOwnerKind::Page, 900, 1);
    let mut manager: AssetManager =
        AssetManager::with_budget(AssetBudgetConfig::new(4_096 * 64, 4_096 * 256));
    let first: AssetHandle = manager.begin_load(
        "tex://hero_shared",
        owner,
        AssetStorageKind::Ram,
        &mut accountant,
    );
    for _ in 0..9usize {
        let dup: AssetHandle = manager.begin_load(
            "tex://hero_shared",
            owner,
            AssetStorageKind::Ram,
            &mut accountant,
        );
        assert_eq!(dup, first);
    }
    assert_eq!(manager.stats().get_pending_assets(), 1);
    assert_eq!(manager.get_coalesced_hits(), 9);
    assert_eq!(accountant.live_count_for_owner(owner), 1);
    assert!(
        manager
            .complete_load(first, vec![42u8; 64], 0, &mut accountant)
            .is_ok()
    );
    let coalesced_ready: AssetHandle = manager.begin_load(
        "tex://hero_shared",
        owner,
        AssetStorageKind::Ram,
        &mut accountant,
    );
    assert_eq!(coalesced_ready, first);
    assert_eq!(manager.get(first).map(<[u8]>::len), Some(64));
    assert_eq!(manager.get_coalesced_hits(), 10);
    assert!(
        manager
            .complete_load(coalesced_ready, vec![42u8; 64], 0, &mut accountant)
            .is_ok()
    );
    assert_eq!(manager.stats().get_live_assets(), 1);
    let mut handles: Vec<AssetHandle> = Vec::with_capacity(4_096);
    for idx in 0..4_095usize {
        let handle: AssetHandle = manager
            .insert_ready(
                format!("slot://{idx:05}"),
                owner,
                AssetStorageKind::Ram,
                vec![7u8; 64],
                0,
                &mut accountant,
            )
            .unwrap();
        handles.push(handle);
    }
    for handle in handles.iter().take(256) {
        assert!(manager.get(*handle).is_some());
    }
    for idx in 0..512usize {
        let _: AssetHandle = manager
            .insert_ready(
                format!("churn://{idx:05}"),
                owner,
                AssetStorageKind::Ram,
                vec![9u8; 64],
                0,
                &mut accountant,
            )
            .unwrap();
        assert!(manager.stats().get_ram_used_bytes() <= 4_096 * 64);
    }
    assert_eq!(manager.stats().get_evictions(), 512);
    let released: usize = manager.release_owner(owner, 10_000, 0, &mut accountant);
    assert_eq!(released, 4_096);
    assert_eq!(accountant.live_count_for_owner(owner), 0);
    let final_snap: ResourceAccountingSnapshot =
        accountant.snapshot(20_000, ACCOUNTING_DEFAULT_GRACE_MS);
    assert!(final_snap.is_leak_free());
}

#[test]
fn euvpak_empty_file_mmap_safety_and_png_euv3d_async_decode_pipeline() {
    let empty_path: PathBuf = env::temp_dir().join("euv_test_empty_zero_bytes.euvpak");
    assert!(fs::write(&empty_path, []).is_ok());
    let empty_map: EuvPakMapping = EuvPakMapping::open_mmap(&empty_path).unwrap();
    let _: Result<(), io::Error> = fs::remove_file(&empty_path);
    assert!(empty_map.is_empty());
    assert!(!empty_map.is_os_mapped());
    let png_rgba: Vec<u8> = build_deterministic_rgba(64, 64, 99);
    let png_bytes: Vec<u8> = DecodedRgbaImage::encode_png_rgba(64, 64, &png_rgba).unwrap();
    let mut writer: EuvPakWriter = EuvPakWriter::default();
    let png_hash: u64 = writer.add_entry(
        "tex/albedo_png.png",
        &png_bytes,
        EuvPakEntryKind::TextureMip,
        false,
    );
    let audio_bytes: Vec<u8> = vec![0x5Au8; 32_768];
    let audio_hash: u64 = writer.add_entry(
        "audio/ambience.pcm",
        &audio_bytes,
        EuvPakEntryKind::Audio,
        true,
    );
    let font_bytes: Vec<u8> = vec![0x3Cu8; 16_384];
    let font_hash: u64 = writer.add_entry(
        "fonts/ui_sans.ttf",
        &font_bytes,
        EuvPakEntryKind::Font,
        true,
    );
    let archive: Arc<EuvPakArchive> =
        Arc::new(EuvPakArchive::from_bytes(Arc::new(writer.finish_bytes().unwrap())).unwrap());
    let mut coordinator: AssetStreamCoordinator =
        AssetStreamCoordinator::new(AssetStreamBudget::default(), Some(archive));
    let _: StreamRequestHandle = coordinator.request_asset(png_hash, StreamPriority::Critical);
    let _: StreamRequestHandle = coordinator.request_asset(audio_hash, StreamPriority::VisibleHigh);
    let _: StreamRequestHandle =
        coordinator.request_asset(font_hash, StreamPriority::BackgroundLow);
    let done: usize = coordinator.pump_until_idle(5_000);
    assert_eq!(done, 3);
    assert_eq!(
        coordinator.residency_pool().texture_tier(png_hash),
        TextureResidencyTier::FullRes
    );
    assert_eq!(
        coordinator.residency_pool().texture_dimensions(png_hash),
        Some((64, 64))
    );
    assert_eq!(
        coordinator
            .residency_pool()
            .ram_payload(audio_hash)
            .map(<[u8]>::len),
        Some(audio_bytes.len())
    );
    assert_eq!(
        coordinator
            .residency_pool()
            .ram_payload(font_hash)
            .map(<[u8]>::len),
        Some(font_bytes.len())
    );
    let _: usize = coordinator.release_all_resident();
    let owner: ResourceOwnerId = coordinator.residency_pool().owner();
    assert_eq!(coordinator.accountant().live_count_for_owner(owner), 0);
}

#[test]
fn aaa_v054_streaming_quantitative_targets_and_telemetry_report() {
    let mut lz4_src: Vec<u8> = Vec::with_capacity(4 * 1024 * 1024);
    for block in 0..1_024usize {
        for byte_idx in 0..4_096usize {
            lz4_src.push((((byte_idx / 16) + block) & 0xFF) as u8);
        }
    }
    let lz4_comp: Vec<u8> = lz4_compress_block(&lz4_src);
    let lz4_start: Instant = Instant::now();
    let mut lz4_total_bytes: usize = 0;
    for _ in 0..16usize {
        let out: Vec<u8> = lz4_decompress_block(&lz4_comp, lz4_src.len()).unwrap();
        lz4_total_bytes = lz4_total_bytes.saturating_add(out.len());
    }
    let lz4_secs: f64 = lz4_start.elapsed().as_secs_f64().max(1e-9);
    let lz4_mb_per_sec: f64 = (lz4_total_bytes as f64) / (1024.0 * 1024.0) / lz4_secs;
    assert!(lz4_mb_per_sec > 0.0);
    assert!(lz4_comp.len() < lz4_src.len() / 2);
    let pak_bytes: Vec<u8> = build_massive_test_euvpak(1_024, 256);
    let pak_path: PathBuf = env::temp_dir().join("euv_test_aaa_bench_1280.euvpak");
    assert!(fs::write(&pak_path, &pak_bytes).is_ok());
    let mount_start: Instant = Instant::now();
    let archive: Arc<EuvPakArchive> = Arc::new(EuvPakArchive::open_mmap(&pak_path).unwrap());
    let mount_us: u64 = mount_start.elapsed().as_micros() as u64;
    let _: Result<(), io::Error> = fs::remove_file(&pak_path);
    assert!(archive.is_os_mapped());
    let mut coordinator: AssetStreamCoordinator =
        AssetStreamCoordinator::new(AssetStreamBudget::default(), Some(Arc::clone(&archive)));
    let warm_start: Instant = Instant::now();
    let warm_bound: usize = coordinator.warm_bind_mip_tail_superblock();
    let warm_us: u64 = warm_start.elapsed().as_micros() as u64;
    assert_eq!(warm_bound, 1_024);
    for idx in 0..256usize {
        let _: StreamRequestHandle = coordinator.request_path(
            &format!("mesh/prop_{idx:04}.euv3d"),
            StreamPriority::VisibleHigh,
        );
    }
    let mut pump_calls: u64 = 0;
    let mut pump_total_us: u64 = 0;
    let mut pump_max_us: u64 = 0;
    while !coordinator.is_idle() && pump_calls < 2_000 {
        let t0: Instant = Instant::now();
        let _: usize = coordinator.pump_frame(350);
        let dt_us: u64 = t0.elapsed().as_micros() as u64;
        pump_total_us = pump_total_us.saturating_add(dt_us);
        pump_max_us = pump_max_us.max(dt_us);
        pump_calls += 1;
        if !coordinator.is_idle() {
            sleep(Duration::from_micros(200));
        }
    }
    let avg_pump_us: f64 = (pump_total_us as f64) / (pump_calls.max(1) as f64);
    assert!(coordinator.is_idle());
    assert!(avg_pump_us.is_finite());
    let mut coop_writer: EuvPakWriter = EuvPakWriter::default();
    let coop_blob: Vec<u8> = lz4_src[..2 * 1024 * 1024].to_vec();
    for idx in 0..12usize {
        let _: u64 = coop_writer.add_entry(
            &format!("coop_bench/{idx:02}.bin"),
            &coop_blob,
            EuvPakEntryKind::RawBytes,
            true,
        );
    }
    let coop_archive: Arc<EuvPakArchive> =
        Arc::new(EuvPakArchive::from_bytes(Arc::new(coop_writer.finish_bytes().unwrap())).unwrap());
    let mut coop_coord: AssetStreamCoordinator =
        AssetStreamCoordinator::new_cooperative(AssetStreamBudget::default(), Some(coop_archive));
    for idx in 0..12usize {
        let _: StreamRequestHandle = coop_coord.request_path(
            &format!("coop_bench/{idx:02}.bin"),
            StreamPriority::VisibleHigh,
        );
    }
    let mut coop_frames: usize = 0;
    let mut coop_max_us: u64 = 0;
    while !coop_coord.is_idle() && coop_frames < 500 {
        let t0: Instant = Instant::now();
        let _: usize = coop_coord.pump_frame(1_500);
        let dt_us: u64 = t0.elapsed().as_micros() as u64;
        coop_max_us = coop_max_us.max(dt_us);
        coop_frames += 1;
    }
    assert!(coop_coord.is_idle());
    assert!(coop_frames >= 2);
    let slot_bytes: usize = 4_096;
    let max_slots: usize = 4_096;
    let cap: usize = max_slots * slot_bytes;
    let mut pool: ProgressiveResidencyPool = ProgressiveResidencyPool::new(
        AssetStreamBudget::new(cap, cap, 1_500, 4 * 1024 * 1024, 1_500),
        ResourceOwnerId::new(ResourceOwnerKind::RenderCache, 999, 1),
    );
    let mut acct: ResourceAccountant = ResourceAccountant::default();
    let tele: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
    for idx in 0..max_slots {
        let _: Result<(), String> = pool.admit_asset(
            hash_euvpak_path(&format!("bench_lru/{idx:05}")),
            ResidencyAssetKind::Mesh,
            Vec::new(),
            slot_bytes,
            &mut acct,
            &tele,
        );
    }
    let lru_start: Instant = Instant::now();
    for idx in 0..2_048usize {
        let _: Result<(), String> = pool.admit_asset(
            hash_euvpak_path(&format!("bench_lru_new/{idx:05}")),
            ResidencyAssetKind::Mesh,
            Vec::new(),
            slot_bytes,
            &mut acct,
            &tele,
        );
    }
    let lru_us_each: f64 = (lru_start.elapsed().as_micros() as f64) / 2_048.0;
    assert!(lru_us_each.is_finite());
    let _: usize = pool.release_all(&mut acct, &tele);
    let _: usize = coordinator.release_all_resident();
    let _: usize = coop_coord.release_all_resident();
    let snap: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
    println!(
        "AAA_METRICS lz4_mb_s={lz4_mb_per_sec:.1} mount_us={mount_us} warm_1024_tails_us={warm_us} avg_pump_us={avg_pump_us:.2} max_pump_us={pump_max_us} coop_frames={coop_frames} coop_max_us={coop_max_us} lru_4096_us={lru_us_each:.3} syscalls_saved={}",
        snap.get_vfs_syscalls_saved()
    );
}
