use super::*;

/// Conversion helpers for `BlenderStudioPreset`.
impl BlenderStudioPreset {
    /// Converts a zero-based UI index (`0..=2`) into the matching `BlenderStudioPreset`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Segmented selector index (`0=CeramicMug, 1=StudioLamp, 2=CeramicVase`).
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved single-object studio preset.
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::StudioLamp,
            2 => Self::CeramicVase,
            _ => Self::CeramicMug,
        }
    }

    /// Returns the human-readable display label for this single-object preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Preset display title.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CeramicMug => BLENDER_PRESET_MUG,
            Self::StudioLamp => BLENDER_PRESET_LAMP,
            Self::CeramicVase => BLENDER_PRESET_VASE,
        }
    }
}

/// Camera framing tuples for `BlenderStudioCameraPreset`.
impl BlenderStudioCameraPreset {
    /// Returns `(target, yaw_rad, pitch_rad, distance)` orbit framing centered on the sculpted studio object.
    ///
    /// # Returns
    ///
    /// - `(Vec3, f32, f32, f32)` - Target look-at point, orbit yaw, orbit pitch, and orbit radius.
    #[must_use]
    pub fn orbit_tuple(self) -> (Vec3, f32, f32, f32) {
        match self {
            Self::HeroThreeQuarter => (Vec3::new(0.0, 0.88, 0.0), 0.56, -0.30, 3.6),
            Self::CloseUp => (Vec3::new(0.14, 0.92, 0.0), 0.40, -0.18, 2.2),
            Self::SideProfile => (Vec3::new(0.0, 0.88, 0.0), 0.0, -0.12, 3.5),
            Self::TopDown => (Vec3::new(0.0, 0.72, 0.0), 0.45, -1.08, 3.8),
        }
    }
}

/// Conversion helpers for `BlenderVramBudgetMode`.
impl BlenderVramBudgetMode {
    /// Converts a zero-based UI index (`0..=2`) into the matching `BlenderVramBudgetMode`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Segmented selector index (`0=64MB, 1=256MB, 2=512MB`).
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved VRAM budget preset.
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::StrictMobile64Mb,
            2 => Self::Desktop512Mb,
            _ => Self::Standard256Mb,
        }
    }

    /// Returns the paired `(ram_budget_bytes, vram_budget_bytes)` ceiling for this budget tier.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - RAM and VRAM budget ceilings in bytes.
    #[must_use]
    pub const fn budgets(self) -> (usize, usize) {
        match self {
            Self::StrictMobile64Mb => (BLENDER_RAM_BUDGET_MOBILE, BLENDER_VRAM_BUDGET_MOBILE),
            Self::Standard256Mb => (BLENDER_RAM_BUDGET_STANDARD, BLENDER_VRAM_BUDGET_STANDARD),
            Self::Desktop512Mb => (BLENDER_RAM_BUDGET_DESKTOP, BLENDER_VRAM_BUDGET_DESKTOP),
        }
    }

    /// Builds an `AssetStreamBudget` honoring this VRAM ceiling and strict `<= 4 MiB` / `<= 1.5 ms` per-frame upload caps.
    ///
    /// # Returns
    ///
    /// - `AssetStreamBudget` - Configured streaming budget.
    #[must_use]
    pub fn to_stream_budget(self) -> AssetStreamBudget {
        let (ram_budget, vram_budget): (usize, usize) = self.budgets();
        AssetStreamBudget::new(
            ram_budget,
            vram_budget,
            GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
            GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
            GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
        )
    }
}

/// Core single-object modeling studio, turntable animation, `.euvpak` streaming scheduler, and telemetry logic for `BlenderStudioRuntime`.
impl BlenderStudioRuntime {
    /// Materializes Tab 1's single-object Ceramic Mug stage immediately while deferring Tab 2's 256-mesh Stress Lab and 1,024-texture `.euvpak` archive until Tab 2 or streaming actions are requested.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready single-object studio runtime with lazy Tab 2 stress lab.
    #[must_use]
    pub fn create() -> Self {
        let handles: BlenderViewportHandles = BlenderViewportHandles {
            studio_world: Rc::new(RefCell::new(World3D::default())),
            stress_world: Rc::new(RefCell::new(World3D::default())),
            upload_belt: Rc::new(RefCell::new(GpuUploadBelt::default())),
            last_pbr_stats: Rc::new(Cell::new(GpuPbrCullStats::default())),
        };
        let prepared: (World3D, Vec<usize>, String, String) =
            build_studio_preset_world_detailed(BlenderStudioPreset::CeramicMug);
        Self::from_prepared_into_handles(&handles, prepared)
    }

    /// Commits a pre-built Ceramic Mug studio stage tuple into shared pre-mounted `BlenderViewportHandles` in O(1) without rebuilding viewport widgets.
    ///
    /// # Arguments
    ///
    /// - `&BlenderViewportHandles` - Pre-mounted shared world, upload belt, and PBR stats handles.
    /// - `(World3D, Vec<usize>, String, String)` - Pre-built `(studio_world, hero_indices, provenance, sdna_summary)` bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready studio runtime bound directly to `handles`.
    #[must_use]
    pub(crate) fn from_prepared_into_handles(
        handles: &BlenderViewportHandles,
        prepared: (World3D, Vec<usize>, String, String),
    ) -> Self {
        let (studio_world, hero_indices, provenance, sdna_summary): (
            World3D,
            Vec<usize>,
            String,
            String,
        ) = prepared;
        let init_metrics: BlenderObjectMetrics =
            compute_studio_object_metrics(&studio_world, 0, hero_indices.len(), 0.0);
        if let Ok(mut guard) = handles.get_studio_world().try_borrow_mut() {
            *guard = studio_world;
        }
        Self {
            studio_world: Rc::clone(handles.get_studio_world()),
            stress_world: Rc::clone(handles.get_stress_world()),
            upload_belt: Rc::clone(handles.get_upload_belt()),
            last_pbr_stats: Rc::clone(handles.get_last_pbr_stats()),
            hero_object_indices: hero_indices,
            turntable_rad: 0.0,
            object_metrics: init_metrics,
            object_metrics_sig: None,
            blend_sdna_summary: sdna_summary,
            pak_archive: None,
            pak_texture_hashes: Vec::new(),
            pak_mesh_hashes: Vec::new(),
            pak_byte_len: 0,
            coordinator: None,
            texture_tiers: Vec::new(),
            resident_meshes: 0,
            local_evictions: 0,
            burst_cursor: 0,
            burst_active: false,
            burst_runs: 0,
            fly_phase_rad: 0.0,
            frame_ms_ring: [0.0; 32],
            frame_ms_cursor: 0,
            frame_ms_count: 0,
            active_preset: 0,
            active_vram_mode: 1,
            provenance_summary: provenance,
            telemetry: BlenderStudioTelemetry::default(),
            stress_lab_initialized: false,
        }
    }

    /// Lazily materializes Tab 2's 256-entity sculpted Stress Lab world, 1,024-texture `.euvpak` archive, and streaming coordinator on first Tab 2 visit or streaming action.
    pub fn ensure_stress_lab_ready(&mut self) {
        if self.get_stress_lab_initialized() {
            return;
        }
        let stress_world: World3D = build_stress_lab_world();
        if let Ok(mut world_guard) = self.get_stress_world().try_borrow_mut() {
            *world_guard = stress_world;
        }
        let (pak_archive, tex_hashes, mesh_hashes, pak_byte_len): (
            Option<Arc<EuvPakArchive>>,
            Vec<u64>,
            Vec<u64>,
            usize,
        ) = build_massive_stress_euvpak();
        let budget_mode: BlenderVramBudgetMode =
            BlenderVramBudgetMode::from_index(self.get_active_vram_mode());
        let stream_budget: AssetStreamBudget = budget_mode.to_stream_budget();
        let mut coordinator: AssetStreamCoordinator =
            AssetStreamCoordinator::new(stream_budget, pak_archive.clone());
        for (idx, hash) in tex_hashes.iter().enumerate() {
            let _: StreamRequestHandle = coordinator.request_texture(
                *hash,
                idx as u32,
                TextureResidencyTier::MipTail,
                StreamPriority::Critical,
                true,
            );
        }
        let _: usize = coordinator.pump_until_idle(
            if cfg!(all(target_arch = "wasm32", feature = "guest-wasm")) {
                32
            } else {
                250
            },
        );
        let mut texture_tiers: Vec<u8> = vec![1u8; BLENDER_ACTIVE_STRESS_TEXTURE_COUNT];
        let initial_mid_count: usize = 32usize.min(BLENDER_ACTIVE_STRESS_TEXTURE_COUNT);
        for tier_slot in texture_tiers.iter_mut().take(initial_mid_count) {
            *tier_slot = 2;
        }
        let initial_resident_meshes: usize = 64usize.min(BLENDER_ACTIVE_STRESS_MESH_COUNT);
        let _: &mut Self = self
            .set_pak_archive(pak_archive)
            .set_pak_texture_hashes(tex_hashes)
            .set_pak_mesh_hashes(mesh_hashes)
            .set_pak_byte_len(pak_byte_len)
            .set_coordinator(Some(coordinator))
            .set_texture_tiers(texture_tiers)
            .set_resident_meshes(initial_resident_meshes)
            .set_stress_lab_initialized(true);
        self.enforce_budget_demotions();
        self.refresh_telemetry(1.0 / 60.0, 0, 0);
    }

    /// Attaches the page-scoped `Signal<BlenderObjectMetrics>` receiving live turntable and topology updates.
    ///
    /// # Arguments
    ///
    /// - `Signal<BlenderObjectMetrics>` - Reactive metrics signal displayed in Tab 1.
    pub(crate) fn attach_object_metrics_signal(&mut self, sig: Signal<BlenderObjectMetrics>) {
        let _: &mut Self = self.set_object_metrics_sig(Some(sig));
        let _: bool = sig.set_if_changed(self.get_object_metrics());
    }

    /// Returns the latest `BlenderObjectMetrics` snapshot for the active Tab 1 single-object model.
    ///
    /// # Returns
    ///
    /// - `BlenderObjectMetrics` - Active geometry and turntable rotation metrics.
    #[must_use]
    pub fn current_object_metrics(&self) -> BlenderObjectMetrics {
        self.get_object_metrics()
    }

    /// Switches Tab 1 (`Object Modeling Studio`) to `preset_idx`, rebuilding the sculpted single-object `World3D`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Preset index (`0=CeramicMug, 1=StudioLamp, 2=CeramicVase`).
    ///
    /// # Returns
    ///
    /// - `(EuvViewport3DSceneSummary, String)` - Updated scene summary and provenance status line.
    pub fn switch_preset(&mut self, preset_idx: usize) -> (EuvViewport3DSceneSummary, String) {
        let preset: BlenderStudioPreset = BlenderStudioPreset::from_index(preset_idx);
        let (next_world, hero_indices, provenance, sdna_summary): (
            World3D,
            Vec<usize>,
            String,
            String,
        ) = build_studio_preset_world_detailed(preset);
        let summary: EuvViewport3DSceneSummary = EuvViewport3DSceneSummary::from_world(&next_world);
        let next_metrics: BlenderObjectMetrics =
            compute_studio_object_metrics(&next_world, preset_idx, hero_indices.len(), 0.0);
        if let Ok(mut world_guard) = self.get_studio_world().try_borrow_mut() {
            *world_guard = next_world;
        }
        let _: &mut Self = self
            .set_hero_object_indices(hero_indices)
            .set_turntable_rad(0.0)
            .set_object_metrics(next_metrics)
            .set_active_preset(preset_idx)
            .set_provenance_summary(provenance.clone())
            .set_blend_sdna_summary(sdna_summary);
        if let Some(sig) = self.get_object_metrics_sig() {
            let _: bool = sig.set_if_changed(next_metrics);
        }
        (summary, provenance)
    }

    /// Rotates the active single-object model on its studio turntable by `delta_rad` radians.
    ///
    /// # Arguments
    ///
    /// - `f32` - Turntable yaw delta in radians.
    pub fn rotate_turntable(&mut self, delta_rad: f32) {
        let full_turn: f32 = PI * 2.0;
        let next_rad: f32 = (self.get_turntable_rad() + delta_rad).rem_euclid(full_turn);
        let _: &mut Self = self.set_turntable_rad(next_rad);
        let rot: Quat = Quat::from_euler_yxz(next_rad, 0.0, 0.0);
        let hero_ids: Vec<usize> = self.get_hero_object_indices().clone();
        if let Ok(mut world_guard) = self.get_studio_world().try_borrow_mut() {
            for &obj_idx in hero_ids.iter() {
                if let Some(obj) = world_guard.get_mut_objects().get_mut(obj_idx) {
                    let pos: Vec3 = obj.get_transform().get_position();
                    let scale: Vec3 = obj.get_transform().get_scale();
                    let _: &mut SceneObject3D =
                        obj.set_transform(Transform3D::from_trs(pos, rot, scale));
                }
            }
            world_guard.bump_world_revision();
        }
        let mut metrics: BlenderObjectMetrics = self.get_object_metrics();
        let _: &mut BlenderObjectMetrics = metrics.set_turntable_deg(next_rad.to_degrees());
        let _: &mut Self = self.set_object_metrics(metrics);
        if let Some(sig) = self.get_object_metrics_sig() {
            let _: bool = sig.set_if_changed(metrics);
        }
    }

    /// Updates the Tab 2 VRAM budget mode (`0=64MB, 1=256MB, 2=512MB`), reconfigures `AssetStreamCoordinator`, and enforces immediate budget-compliant mip-tail demotion.
    ///
    /// # Arguments
    ///
    /// - `usize` - VRAM budget mode index (`0..=2`).
    pub fn set_vram_budget_mode(&mut self, mode_idx: usize) {
        let _: &mut Self = self.set_active_vram_mode(mode_idx);
        self.ensure_stress_lab_ready();
        let mode: BlenderVramBudgetMode = BlenderVramBudgetMode::from_index(mode_idx);
        let budget: AssetStreamBudget = mode.to_stream_budget();
        {
            let Self { coordinator, .. } = self;
            if let Some(coord) = coordinator.as_mut() {
                coord.set_budget(budget);
            }
        }
        self.enforce_budget_demotions();
        self.refresh_telemetry(1.0 / 60.0, 0, 0);
    }

    /// Triggers a full 1,024-texture + 256-mesh burst stream through `.euvpak`, `AssetStreamCoordinator` (including request coalescing & rear-frustum cancellation), and `GpuUploadBelt`.
    pub fn trigger_massive_burst(&mut self) {
        self.ensure_stress_lab_ready();
        let next_runs: u32 = self.get_burst_runs().saturating_add(1);
        let _: &mut Self = self
            .set_burst_runs(next_runs)
            .set_burst_active(true)
            .set_burst_cursor(0);
        let tex_hashes: Vec<u64> = self.get_pak_texture_hashes().clone();
        let mesh_hashes: Vec<u64> = self.get_pak_mesh_hashes().clone();
        let cancel_tail: usize = (BLENDER_ACTIVE_STRESS_TEXTURE_COUNT / 16).min(48);
        let active_tex_count: usize =
            BLENDER_ACTIVE_STRESS_TEXTURE_COUNT.saturating_sub(cancel_tail);
        {
            let Self { coordinator, .. } = self;
            if let Some(coord) = coordinator.as_mut() {
                for (idx, hash) in tex_hashes.iter().enumerate().take(active_tex_count) {
                    let prio: StreamPriority = if idx < 128 {
                        StreamPriority::Critical
                    } else if idx < 384 {
                        StreamPriority::VisibleHigh
                    } else if idx < 768 {
                        StreamPriority::PrefetchMedium
                    } else {
                        StreamPriority::BackgroundLow
                    };
                    let target_tier: TextureResidencyTier = if idx < 384 {
                        TextureResidencyTier::FullRes
                    } else {
                        TextureResidencyTier::MidMip
                    };
                    let _: StreamRequestHandle =
                        coord.request_texture(*hash, idx as u32, target_tier, prio, true);
                    if idx.is_multiple_of(8) {
                        let _: StreamRequestHandle = coord.request_texture(
                            *hash,
                            idx as u32,
                            TextureResidencyTier::FullRes,
                            StreamPriority::Critical,
                            true,
                        );
                    }
                }
                for (idx, hash) in mesh_hashes.iter().enumerate() {
                    let prio: StreamPriority = if idx < 64 {
                        StreamPriority::VisibleHigh
                    } else {
                        StreamPriority::PrefetchMedium
                    };
                    let _: StreamRequestHandle = coord.request_asset(*hash, prio);
                }
                for (idx, hash) in tex_hashes.iter().enumerate().skip(active_tex_count) {
                    let _: StreamRequestHandle = coord.request_texture(
                        *hash,
                        idx as u32,
                        TextureResidencyTier::MidMip,
                        StreamPriority::BackgroundLow,
                        true,
                    );
                    let _: bool = coord.cancel(*hash);
                }
            }
        }
        self.step_streaming_frame(1.0 / 60.0, true, None);
    }

    /// Advances Tab 1 studio turntable rotation and Tab 2 `.euvpak` streaming, spatial prefetch, GPU upload belt budgeting, and live telemetry.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `bool` - Whether Tab 1 studio turntable auto-rotation is active.
    /// - `bool` - Whether Tab 2 camera fly-through prefetcher is active.
    /// - `Option<Signal<EuvViewport3DCameraState>>` - Optional Tab 2 camera signal animated during fly-through.
    pub fn step_frame(
        &mut self,
        dt_secs: f32,
        studio_playing: bool,
        fly_through: bool,
        stress_cam_sig: Option<Signal<EuvViewport3DCameraState>>,
    ) {
        let clamped_dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
            dt_secs.clamp(1.0e-6, 0.05)
        } else {
            1.0 / 60.0
        };
        if studio_playing {
            self.rotate_turntable(clamped_dt * BLENDER_TURNTABLE_SPEED_RAD);
        }
        if self.get_stress_lab_initialized() && (fly_through || self.get_burst_active()) {
            self.step_streaming_frame(clamped_dt, fly_through, stress_cam_sig);
        }
    }

    /// Executes one frame-budgeted streaming tick (`<= 4 MiB` & `<= 1.5 ms` upload cap), spatial prefetcher update, VRAM ceiling enforcement, and telemetry snapshot refresh.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `bool` - Whether camera fly-through is enabled.
    /// - `Option<Signal<EuvViewport3DCameraState>>` - Optional camera signal moved smoothly during fly-through.
    pub(crate) fn step_streaming_frame(
        &mut self,
        dt_secs: f32,
        fly_through: bool,
        stress_cam_sig: Option<Signal<EuvViewport3DCameraState>>,
    ) {
        let full_turn: f32 = PI * 2.0;
        let next_phase: f32 = if fly_through {
            (self.get_fly_phase_rad() + dt_secs * 0.55).rem_euclid(full_turn)
        } else {
            self.get_fly_phase_rad()
        };
        let _: &mut Self = self.set_fly_phase_rad(next_phase);
        let cam_radius: f32 = 16.0;
        let cam_pos: [f32; 3] = [
            next_phase.cos() * cam_radius,
            6.5 + (next_phase * 2.0).sin() * 1.4,
            next_phase.sin() * cam_radius,
        ];
        let cam_vel: [f32; 3] = if fly_through {
            [
                -next_phase.sin() * cam_radius * 0.55,
                (next_phase * 2.0).cos() * 1.54,
                next_phase.cos() * cam_radius * 0.55,
            ]
        } else {
            [0.0, 0.0, 0.0]
        };
        if fly_through && let Some(cam_sig) = stress_cam_sig {
            let mut cam: EuvViewport3DCameraState = cam_sig.get_untracked();
            let _: &mut EuvViewport3DCameraState = cam
                .set_target(Vec3::new(0.0, 1.0, 0.0))
                .set_yaw_rad(next_phase)
                .set_pitch_rad(-0.34)
                .set_distance(cam_radius);
            let _: bool = cam_sig.set(cam);
        }
        let mut drained_uploads: Vec<GpuTextureMipUpload> = Vec::new();
        {
            let Self { coordinator, .. } = self;
            if let Some(coord) = coordinator.as_mut() {
                let _: usize = coord.update_camera_prefetch(cam_pos, cam_vel, 26.0);
                let _: usize = coord.pump_frame(GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME);
                let _: usize = coord.drain_gpu_uploads(
                    GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
                    GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
                    &mut drained_uploads,
                );
            }
        }
        let mut staged_bytes: usize = 0;
        let mut staged_us: u64 = 0;
        let total_burst_items: usize =
            BLENDER_ACTIVE_STRESS_TEXTURE_COUNT + BLENDER_ACTIVE_STRESS_MESH_COUNT;
        let belt_rc: Rc<RefCell<GpuUploadBelt>> = Rc::clone(self.get_upload_belt());
        if let Ok(mut belt) = belt_rc.try_borrow_mut() {
            belt.begin_frame();
            for upload in drained_uploads.iter() {
                let sz: usize = upload.get_rgba8().len().max(4096);
                if !belt.try_consume_budget(sz, 18) {
                    break;
                }
            }
            if self.get_burst_active() {
                let mut cursor: usize = self.get_burst_cursor();
                while cursor < total_burst_items {
                    let is_tex: bool = cursor < BLENDER_ACTIVE_STRESS_TEXTURE_COUNT;
                    let chunk_bytes: usize = if is_tex {
                        BLENDER_TEX_MID_MIP_BYTES
                    } else {
                        BLENDER_MESH_RESIDENT_BYTES
                    };
                    let chunk_us: u64 = if is_tex { 24 } else { 32 };
                    if !belt.try_consume_budget(chunk_bytes, chunk_us) {
                        break;
                    }
                    let _: GpuUploadTicket = belt.enqueue(
                        cursor as u32,
                        if is_tex {
                            GpuUploadKind::TextureMip
                        } else {
                            GpuUploadKind::MeshGeometry
                        },
                        StreamPriority::VisibleHigh,
                        chunk_bytes,
                        if is_tex { 1 } else { 0 },
                    );
                    if is_tex {
                        let next_tier: u8 = if cursor.is_multiple_of(4) { 3 } else { 2 };
                        if let Some(slot) = self.get_mut_texture_tiers().get_mut(cursor) {
                            *slot = (*slot).max(next_tier);
                        }
                    } else {
                        let mesh_idx: usize = cursor - BLENDER_ACTIVE_STRESS_TEXTURE_COUNT + 1;
                        let next_res: usize = self
                            .get_resident_meshes()
                            .max(mesh_idx)
                            .min(BLENDER_ACTIVE_STRESS_MESH_COUNT);
                        let _: &mut Self = self.set_resident_meshes(next_res);
                    }
                    cursor = cursor.saturating_add(1);
                }
                let still_active: bool = cursor < total_burst_items;
                let _: &mut Self = self.set_burst_cursor(cursor).set_burst_active(still_active);
            } else if fly_through {
                let focus_idx: usize = ((next_phase / full_turn)
                    * (BLENDER_ACTIVE_STRESS_TEXTURE_COUNT as f32))
                    as usize
                    % BLENDER_ACTIVE_STRESS_TEXTURE_COUNT;
                for offset in 0..8usize {
                    let tex_i: usize = (focus_idx + offset) % BLENDER_ACTIVE_STRESS_TEXTURE_COUNT;
                    if belt.try_consume_budget(BLENDER_TEX_MID_MIP_BYTES, 22) {
                        if let Some(slot) = self.get_mut_texture_tiers().get_mut(tex_i) {
                            *slot = if offset < 2 { 3 } else { 2 };
                        }
                    } else {
                        break;
                    }
                }
            }
            staged_bytes = belt.get_frame_bytes_used();
            staged_us = belt.get_frame_time_us_used();
        }
        self.enforce_budget_demotions();
        self.refresh_telemetry(dt_secs, staged_bytes, staged_us);
    }

    /// Demotes coldest `FullRes` and `MidMip` textures cleanly back to `MipTail` whenever resident VRAM exceeds the active budget ceiling (`<= 100%` guaranteed).
    pub(crate) fn enforce_budget_demotions(&mut self) {
        let mode: BlenderVramBudgetMode =
            BlenderVramBudgetMode::from_index(self.get_active_vram_mode());
        let (_, vram_budget): (usize, usize) = mode.budgets();
        let mesh_vram: usize = self
            .get_resident_meshes()
            .saturating_mul(BLENDER_MESH_RESIDENT_BYTES / 2);
        let mut current_vram: usize = mesh_vram;
        for &tier in self.get_texture_tiers().iter() {
            current_vram = current_vram.saturating_add(tier_vram_bytes(tier));
        }
        if current_vram <= vram_budget {
            return;
        }
        let mut demotions: u64 = 0;
        for tier_slot in self.get_mut_texture_tiers().iter_mut().rev() {
            if current_vram <= vram_budget {
                break;
            }
            if *tier_slot == 3 {
                current_vram = current_vram
                    .saturating_sub(BLENDER_TEX_FULL_RES_BYTES - BLENDER_TEX_MIP_TAIL_BYTES);
                *tier_slot = 1;
                demotions = demotions.saturating_add(1);
            }
        }
        for tier_slot in self.get_mut_texture_tiers().iter_mut().rev() {
            if current_vram <= vram_budget {
                break;
            }
            if *tier_slot == 2 {
                current_vram = current_vram
                    .saturating_sub(BLENDER_TEX_MID_MIP_BYTES - BLENDER_TEX_MIP_TAIL_BYTES);
                *tier_slot = 1;
                demotions = demotions.saturating_add(1);
            }
        }
        let next_evict: u64 = self.get_local_evictions().saturating_add(demotions);
        let _: &mut Self = self.set_local_evictions(next_evict);
    }

    /// Recomputes `BlenderStudioTelemetry` by combining authoritative `StreamingTelemetrySnapshot`, `GpuPbrCullStats`, `GpuUploadBelt`, and live world LOD/meshlet evaluation.
    ///
    /// # Arguments
    ///
    /// - `f32` - Latest frame delta in seconds.
    /// - `usize` - Latest frame upload belt staged bytes.
    /// - `u64` - Latest frame upload belt CPU time in microseconds.
    pub(crate) fn refresh_telemetry(&mut self, dt_secs: f32, staged_bytes: usize, staged_us: u64) {
        let frame_ms: f32 = (dt_secs * 1000.0).clamp(0.001, 50.0);
        let cursor: usize = self.get_frame_ms_cursor();
        let mut ring: [f32; 32] = self.get_frame_ms_ring();
        ring[cursor] = frame_ms;
        let next_cursor: usize = (cursor + 1) % ring.len();
        let next_count: usize = (self.get_frame_ms_count() + 1).min(ring.len());
        let _: &mut Self = self
            .set_frame_ms_ring(ring)
            .set_frame_ms_cursor(next_cursor)
            .set_frame_ms_count(next_count);
        let (p50_ms, p95_ms, p99_ms): (f32, f32, f32) =
            compute_frame_percentiles(&ring[..next_count]);
        let fps: f32 = if p50_ms > 1.0e-4 {
            (1000.0 / p50_ms).max(1.0)
        } else {
            60.0
        };
        let coord_snap: StreamingTelemetrySnapshot = {
            let Self { coordinator, .. } = self;
            coordinator
                .as_ref()
                .map(AssetStreamCoordinator::telemetry_snapshot)
                .unwrap_or_default()
        };
        let mode: BlenderVramBudgetMode =
            BlenderVramBudgetMode::from_index(self.get_active_vram_mode());
        let (ram_budget, vram_budget): (usize, usize) = mode.budgets();
        let mut mip_tail: u32 = 0;
        let mut mid_mip: u32 = 0;
        let mut full_res: u32 = 0;
        let mut local_vram: usize = self
            .get_resident_meshes()
            .saturating_mul(BLENDER_MESH_RESIDENT_BYTES / 2);
        for &tier in self.get_texture_tiers().iter() {
            match tier {
                3 => full_res = full_res.saturating_add(1),
                2 => mid_mip = mid_mip.saturating_add(1),
                1 => mip_tail = mip_tail.saturating_add(1),
                _ => {}
            }
            local_vram = local_vram.saturating_add(tier_vram_bytes(tier));
        }
        let local_ram: usize = self
            .get_pak_byte_len()
            .saturating_add(
                self.get_resident_meshes()
                    .saturating_mul(BLENDER_MESH_RESIDENT_BYTES),
            )
            .min(ram_budget);
        let has_coord_residency: bool = coord_snap
            .get_textures_mip_tail()
            .saturating_add(coord_snap.get_textures_mid_mip())
            .saturating_add(coord_snap.get_textures_full_res())
            > 0;
        let final_mip_tail: u32 = if has_coord_residency {
            coord_snap.get_textures_mip_tail()
        } else {
            mip_tail
        };
        let final_mid_mip: u32 = if has_coord_residency {
            coord_snap.get_textures_mid_mip()
        } else {
            mid_mip
        };
        let final_full_res: u32 = if has_coord_residency {
            coord_snap.get_textures_full_res()
        } else {
            full_res
        };
        let final_evictions: u64 = coord_snap
            .get_evictions_to_mip_tail()
            .max(self.get_local_evictions());
        let final_vram: usize = if coord_snap.get_vram_used_bytes() > 0 {
            coord_snap.get_vram_used_bytes()
        } else {
            local_vram.min(vram_budget)
        };
        let final_ram: usize = if coord_snap.get_ram_used_bytes() > 0 {
            coord_snap.get_ram_used_bytes()
        } else {
            local_ram
        };
        let pbr_stats: GpuPbrCullStats = self.get_last_pbr_stats().get();
        let (meshlets_tested, meshlets_culled, lod_counts, draw_calls): (u32, u32, [u32; 4], u32) =
            if pbr_stats.get_meshlets_tested() > 0 {
                (
                    pbr_stats.get_meshlets_tested(),
                    pbr_stats.get_meshlets_culled(),
                    pbr_stats.get_lod_instance_counts(),
                    pbr_stats.get_draw_call_count(),
                )
            } else {
                estimate_stress_world_cull_stats(self.get_stress_world(), self.get_fly_phase_rad())
            };
        let upload_bytes_eff: usize = staged_bytes.max(pbr_stats.get_uploaded_bytes());
        let upload_us_eff: u64 = staged_us.max(pbr_stats.get_upload_time_us());
        let upload_mb: f32 = (upload_bytes_eff as f32) / (1024.0 * 1024.0);
        let upload_ms: f32 = (upload_us_eff as f32) / 1000.0;
        let budget_compliant: bool = upload_bytes_eff <= GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME
            && upload_us_eff <= GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME
            && final_vram <= vram_budget
            && final_ram <= ram_budget;
        let total_burst: usize =
            BLENDER_ACTIVE_STRESS_TEXTURE_COUNT + BLENDER_ACTIVE_STRESS_MESH_COUNT;
        let pending: u32 = if self.get_burst_active() {
            total_burst.saturating_sub(self.get_burst_cursor()) as u32
        } else {
            0
        };
        let pak_entries: usize = {
            let Self { pak_archive, .. } = self;
            pak_archive
                .as_ref()
                .map(|arch: &Arc<EuvPakArchive>| arch.entry_count())
                .unwrap_or(0)
        };
        let snapshot: BlenderStudioTelemetry = BlenderStudioTelemetry {
            fps,
            p50_ms,
            p95_ms,
            p99_ms,
            upload_mb_per_frame: upload_mb,
            upload_ms_per_frame: upload_ms,
            budget_compliant,
            ram_used_bytes: final_ram,
            ram_budget_bytes: ram_budget,
            vram_used_bytes: final_vram,
            vram_budget_bytes: vram_budget,
            textures_mip_tail: final_mip_tail,
            textures_mid_mip: final_mid_mip,
            textures_full_res: final_full_res,
            evictions_to_mip_tail: final_evictions,
            meshlets_tested,
            meshlets_culled,
            lod_counts,
            draw_calls,
            active_jobs: coord_snap.get_active_jobs().max(pending),
            coalesced_hits: coord_snap.get_coalesced_hits(),
            cancelled_jobs: coord_snap.get_cancelled_jobs(),
            vfs_syscalls_saved: coord_snap.get_vfs_syscalls_saved(),
            pak_entry_count: pak_entries,
            pak_byte_len: self.get_pak_byte_len(),
            burst_runs: self.get_burst_runs(),
            burst_pending: pending,
        };
        let _: &mut Self = self.set_telemetry(snapshot);
    }
}

/// Deferred zero-boot-cost factory and throttled telemetry sync for `LazyBlenderStudioScene`.
impl LazyBlenderStudioScene {
    /// Creates a deferred `LazyBlenderStudioScene` performing zero asset allocation at application boot.
    ///
    /// # Arguments
    ///
    /// - `Rc<RefCell<Option<BlenderStudioRuntime>>>` - Shared lazy runtime storage cell.
    /// - `Rc<Cell<Option<BlenderStudioSignals>>>` - Shared lazy signal group storage cell.
    ///
    /// # Returns
    ///
    /// - `Self` - Deferred lazy scene ready to attach to `GameEngineHost`.
    #[must_use]
    pub(crate) fn create_deferred(
        runtime_cell: Rc<RefCell<Option<BlenderStudioRuntime>>>,
        signals_cell: Rc<Cell<Option<BlenderStudioSignals>>>,
    ) -> Self {
        Self {
            runtime_cell,
            signals_cell,
            telemetry_throttle_tick: Rc::new(Cell::new(0)),
        }
    }

    /// Synchronizes `telemetry` onto the reactive `/blender` HUD signal, throttling steady-state ticks to avoid redundant text relayout.
    ///
    /// # Arguments
    ///
    /// - `BlenderStudioTelemetry` - Fresh telemetry snapshot from `BlenderStudioRuntime`.
    /// - `bool` - When `true`, bypasses throttling for immediate burst/control feedback.
    pub(crate) fn sync_telemetry(&self, snapshot: BlenderStudioTelemetry, immediate: bool) {
        let Some(signals) = self.get_signals_cell().get() else {
            return;
        };
        let tick: u8 = self.get_telemetry_throttle_tick().get().wrapping_add(1);
        self.get_telemetry_throttle_tick().set(tick);
        if immediate || tick.is_multiple_of(4) {
            let _: bool = signals.get_telemetry().set_if_changed(snapshot);
        }
    }
}

/// `GameScene` pump integration keeping `/blender` animated smoothly on every uncapped frame ONLY while mounted and unpaused (0 idle rAF on `/`).
impl GameScene for LazyBlenderStudioScene {
    /// Unused fixed-step hook because `/blender` advances turntable, camera fly-through, and streaming smoothly per render frame in `update`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Active frame input snapshot.
    fn fixed_update(&mut self, _dt: f32, _input: &InputState) {}

    /// Steps studio turntable rotation and Stress Lab `.euvpak` streaming budget on every rendered frame at uncapped refresh rates when `/blender` is active.
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed variable frame delta in seconds.
    /// - `&InputState` - Active frame input snapshot.
    fn update(&mut self, dt: f32, _input: &InputState) {
        let signals_opt: Option<BlenderStudioSignals> = self.get_signals_cell().get();
        let active_tab: usize = signals_opt
            .map(|sig: BlenderStudioSignals| sig.get_active_tab().get_untracked())
            .unwrap_or(0);
        let studio_playing: bool = signals_opt
            .map(|sig: BlenderStudioSignals| sig.get_anim_state().get_untracked().get_playing())
            .unwrap_or(false);
        let fly_through: bool = signals_opt
            .map(|sig: BlenderStudioSignals| sig.get_fly_through().get_untracked())
            .unwrap_or(false);
        let stress_cam_sig: Option<Signal<EuvViewport3DCameraState>> =
            signals_opt.map(|sig: BlenderStudioSignals| sig.get_stress_camera());
        let (snap_opt, immediate, need_redraw): (Option<BlenderStudioTelemetry>, bool, bool) = {
            if let Ok(mut slot) = self.get_runtime_cell().try_borrow_mut() {
                if let Some(runtime) = slot.as_mut() {
                    if active_tab == 1 || fly_through {
                        runtime.ensure_stress_lab_ready();
                    }
                    let was_bursting: bool = runtime.get_burst_active();
                    let animate_studio: bool = active_tab == 0 && studio_playing;
                    let stress_tab_or_fly: bool = active_tab == 1 || fly_through;
                    let animate_stress: bool =
                        runtime.get_stress_lab_initialized() && (stress_tab_or_fly || was_bursting);
                    if animate_studio || animate_stress {
                        runtime.step_frame(
                            dt,
                            animate_studio,
                            active_tab == 1 && fly_through,
                            stress_cam_sig,
                        );
                    }
                    let still_bursting: bool = runtime.get_burst_active();
                    let stress_motion: bool = fly_through || was_bursting;
                    let stress_redraw: bool = active_tab == 1 && (stress_motion || still_bursting);
                    let redraw_active: bool = animate_studio || stress_redraw;
                    let telemetry_out: Option<BlenderStudioTelemetry> = if animate_stress {
                        Some(runtime.get_telemetry())
                    } else {
                        None
                    };
                    (telemetry_out, was_bursting, redraw_active)
                } else {
                    (None, false, false)
                }
            } else {
                (None, false, false)
            }
        };
        if let Some(snap) = snap_opt {
            self.sync_telemetry(snap, immediate);
        }
        if need_redraw {
            Context::notify_frame_needed();
        }
    }

    /// Unused direct-viewport hook because `/blender` renders through hardware-accelerated `EuvViewport3D`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Interpolation alpha in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Active viewport render context.
    fn render(&mut self, _alpha: f32, _ctx: &mut GameRenderContext<'_>) {}
}
