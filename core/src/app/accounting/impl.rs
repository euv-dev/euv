use super::*;

/// Single-owner registration, fence-deferred release, owner destruction, and leak attribution for `ResourceAccountant`.
impl ResourceAccountant {
    /// Registers or updates a tracked resource under a single authoritative `owner`, deduplicating by `(kind, handle_id)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable resource accountant.
    /// - `ResourceOwnerId` - Single authoritative resource owner.
    /// - `TrackedResourceKind` - Resource category.
    /// - `u64` - Unique resource handle identifier within `kind`.
    /// - `usize` - Estimated byte footprint.
    /// - `ResourceRetentionClass` - Initial retention classification.
    pub fn register_resource(
        &mut self,
        owner: ResourceOwnerId,
        kind: TrackedResourceKind,
        handle_id: u64,
        byte_size: usize,
        retention: ResourceRetentionClass,
    ) {
        let Self {
            live_resources,
            total_registrations,
            ..
        } = self;
        let record: TrackedResourceRecord = TrackedResourceRecord {
            owner,
            kind,
            handle_id,
            byte_size,
            retention,
            retire_fence_id: 0,
        };
        let _: Option<TrackedResourceRecord> = live_resources.insert((kind, handle_id), record);
        *total_registrations = total_registrations.saturating_add(1);
    }

    /// Updates the retention classification and optional GPU retirement fence of an already-tracked resource.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable resource accountant.
    /// - `TrackedResourceKind` - Resource category.
    /// - `u64` - Resource handle identifier.
    /// - `ResourceRetentionClass` - Replacement retention class.
    /// - `u64` - GPU fence required before release (`0` when immediate).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the resource was found and updated.
    pub fn update_retention(
        &mut self,
        kind: TrackedResourceKind,
        handle_id: u64,
        retention: ResourceRetentionClass,
        retire_fence_id: u64,
    ) -> bool {
        if let Some(rec) = self.get_mut_live_resources().get_mut(&(kind, handle_id)) {
            rec.set_retention(retention);
            rec.set_retire_fence_id(retire_fence_id);
            true
        } else {
            false
        }
    }

    /// Removes a released resource from the live registry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable resource accountant.
    /// - `TrackedResourceKind` - Resource category.
    /// - `u64` - Resource handle identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the resource existed and was released.
    pub fn release_resource(&mut self, kind: TrackedResourceKind, handle_id: u64) -> bool {
        let Self {
            live_resources,
            total_releases,
            ..
        } = self;
        if live_resources.remove(&(kind, handle_id)).is_some() {
            *total_releases = total_releases.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// Releases all non-GPU resources belonging to `owner` and transitions GPU resources awaiting `retire_fence_id` to `PendingFenceRelease`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable resource accountant.
    /// - `ResourceOwnerId` - Destroyed owner identifier.
    /// - `u64` - Monotonic destruction timestamp in milliseconds.
    /// - `u64` - GPU retirement fence identifier (`0` if no GPU work references this owner).
    ///
    /// # Returns
    ///
    /// - `usize` - Number of resources still remaining live under `owner` after marking destruction.
    pub fn mark_owner_destroyed(
        &mut self,
        owner: ResourceOwnerId,
        now_ms: u64,
        retire_fence_id: u64,
    ) -> usize {
        let Self {
            live_resources,
            destroyed_owners,
            completed_gpu_fence_id,
            ..
        } = self;
        let _: Option<(u64, u64)> = destroyed_owners.insert(owner, (now_ms, retire_fence_id));
        let completed_fence: u64 = *completed_gpu_fence_id;
        let mut remaining: usize = 0;
        for rec in live_resources.values_mut() {
            if rec.get_owner() == owner {
                remaining += 1;
                let is_gpu: bool = matches!(
                    rec.get_kind(),
                    TrackedResourceKind::GpuTexture | TrackedResourceKind::GpuBuffer
                );
                if is_gpu && retire_fence_id > completed_fence {
                    rec.set_retention(ResourceRetentionClass::PendingFenceRelease);
                    rec.set_retire_fence_id(retire_fence_id);
                }
            }
        }
        remaining
    }

    /// Marks GPU submission `fence_id` complete and automatically releases `PendingFenceRelease` GPU resources whose fence finished.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable resource accountant.
    /// - `u64` - Completed monotonic GPU fence identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of fence-deferred GPU resources released.
    pub fn complete_gpu_fence(&mut self, fence_id: u64) -> usize {
        let Self {
            live_resources,
            completed_gpu_fence_id,
            total_releases,
            ..
        } = self;
        if fence_id > *completed_gpu_fence_id {
            *completed_gpu_fence_id = fence_id;
        }
        let completed: u64 = *completed_gpu_fence_id;
        let before: usize = live_resources.len();
        live_resources.retain(|_, rec: &mut TrackedResourceRecord| {
            let ready_release: bool = rec.get_retention()
                == ResourceRetentionClass::PendingFenceRelease
                && rec.get_retire_fence_id() <= completed;
            !ready_release
        });
        let released: usize = before.saturating_sub(live_resources.len());
        *total_releases = total_releases.saturating_add(released as u64);
        released
    }

    /// Updates the high-level page lifecycle phase counters reported in snapshots.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable resource accountant.
    /// - `usize` - Active page count.
    /// - `usize` - Frozen page count.
    /// - `usize` - Evicted cold page snapshot count.
    /// - `u64` - Cumulative destroyed page count.
    pub fn set_page_counts(
        &mut self,
        active: usize,
        frozen: usize,
        evicted: usize,
        destroyed: u64,
    ) {
        self.set_pages_active(active);
        self.set_pages_frozen(frozen);
        self.set_pages_evicted(evicted);
        self.set_pages_destroyed(destroyed);
    }

    /// Captures a structured `ResourceAccountingSnapshot` cleanly separating `expected_retained` from `destroyed_owner.live_objects`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource accountant reference.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    /// - `u64` - Grace period in milliseconds after owner destruction before classifying remaining live objects as leaks.
    ///
    /// # Returns
    ///
    /// - `ResourceAccountingSnapshot` - Complete ownership and leak-attribution telemetry snapshot.
    #[must_use]
    pub fn snapshot(&self, now_ms: u64, grace_period_ms: u64) -> ResourceAccountingSnapshot {
        let mut snap: ResourceAccountingSnapshot = ResourceAccountingSnapshot {
            pages_active: self.get_pages_active(),
            pages_frozen: self.get_pages_frozen(),
            pages_evicted: self.get_pages_evicted(),
            pages_destroyed: self.get_pages_destroyed(),
            ..ResourceAccountingSnapshot::default()
        };
        let completed_fence: u64 = self.get_completed_gpu_fence_id();
        for rec in self.get_live_resources().values() {
            let bytes: usize = rec.get_byte_size();
            match rec.get_kind() {
                TrackedResourceKind::SceneNode => {
                    snap.set_scene_nodes(snap.get_scene_nodes().saturating_add(1));
                }
                TrackedResourceKind::ReactiveEffect => {
                    snap.set_reactive_effects(snap.get_reactive_effects().saturating_add(1));
                }
                TrackedResourceKind::Subscription => {
                    snap.set_subscriptions(snap.get_subscriptions().saturating_add(1));
                }
                TrackedResourceKind::Timer => {
                    snap.set_timers(snap.get_timers().saturating_add(1));
                }
                TrackedResourceKind::AsyncTask => {
                    snap.set_pending_async_tasks(snap.get_pending_async_tasks().saturating_add(1));
                }
                TrackedResourceKind::DynamicInstance => {
                    snap.set_dynamic_instances(snap.get_dynamic_instances().saturating_add(1));
                }
                TrackedResourceKind::OsHandle => {
                    snap.set_os_handles(snap.get_os_handles().saturating_add(1));
                }
                TrackedResourceKind::GpuTexture => {
                    snap.set_gpu_textures(snap.get_gpu_textures().saturating_add(1));
                    snap.set_gpu_live_bytes(snap.get_gpu_live_bytes().saturating_add(bytes));
                }
                TrackedResourceKind::GpuBuffer => {
                    snap.set_gpu_buffers(snap.get_gpu_buffers().saturating_add(1));
                    snap.set_gpu_live_bytes(snap.get_gpu_live_bytes().saturating_add(bytes));
                }
                TrackedResourceKind::CacheAllocation => {
                    snap.set_retained_cache_bytes(
                        snap.get_retained_cache_bytes().saturating_add(bytes),
                    );
                }
            }
            if let Some(&(destroyed_at, owner_fence)) =
                self.get_destroyed_owners().get(&rec.get_owner())
            {
                let eff_fence: u64 = rec.get_retire_fence_id().max(owner_fence);
                let awaiting_fence: bool = eff_fence > completed_fence
                    && rec.get_retention() == ResourceRetentionClass::PendingFenceRelease;
                let past_grace: bool = now_ms.saturating_sub(destroyed_at) >= grace_period_ms;
                if awaiting_fence {
                    snap.set_expected_retained_objects(
                        snap.get_expected_retained_objects().saturating_add(1),
                    );
                    snap.set_expected_retained_bytes(
                        snap.get_expected_retained_bytes().saturating_add(bytes),
                    );
                } else if past_grace {
                    snap.set_destroyed_owner_live_objects(
                        snap.get_destroyed_owner_live_objects().saturating_add(1),
                    );
                    snap.set_destroyed_owner_live_bytes(
                        snap.get_destroyed_owner_live_bytes().saturating_add(bytes),
                    );
                    snap.get_mut_leaks().push(LeakedResourceEntry::new(
                        rec.get_owner(),
                        rec.get_kind(),
                        rec.get_handle_id(),
                        bytes,
                        destroyed_at,
                        eff_fence,
                    ));
                } else {
                    snap.set_expected_retained_objects(
                        snap.get_expected_retained_objects().saturating_add(1),
                    );
                    snap.set_expected_retained_bytes(
                        snap.get_expected_retained_bytes().saturating_add(bytes),
                    );
                }
            } else if matches!(
                rec.get_retention(),
                ResourceRetentionClass::ExpectedRetained
                    | ResourceRetentionClass::PendingFenceRelease
            ) {
                snap.set_expected_retained_objects(
                    snap.get_expected_retained_objects().saturating_add(1),
                );
                snap.set_expected_retained_bytes(
                    snap.get_expected_retained_bytes().saturating_add(bytes),
                );
            }
        }
        snap
    }

    /// Allocates the next non-zero monotonic resource handle identifier for runtime subsystems.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique non-zero resource handle identifier.
    pub fn allocate_handle_id(&mut self) -> u64 {
        let next_id: u64 = self.get_next_handle_id().saturating_add(1).max(1);
        self.set_next_handle_id(next_id);
        next_id
    }

    /// Allocates a unique handle and registers a tracked resource under `owner` in one call.
    ///
    /// # Arguments
    ///
    /// - `ResourceOwnerId` - Authoritative resource owner.
    /// - `TrackedResourceKind` - Resource category.
    /// - `usize` - Estimated memory or VRAM byte footprint.
    /// - `ResourceRetentionClass` - Initial retention classification.
    ///
    /// # Returns
    ///
    /// - `u64` - Allocated unique resource handle identifier.
    pub fn register_auto_handle(
        &mut self,
        owner: ResourceOwnerId,
        kind: TrackedResourceKind,
        byte_size: usize,
        retention: ResourceRetentionClass,
    ) -> u64 {
        let handle_id: u64 = self.allocate_handle_id();
        self.register_resource(owner, kind, handle_id, byte_size, retention);
        handle_id
    }

    /// Releases all live resources attributed to `owner`, optionally restricted to a single resource kind.
    ///
    /// # Arguments
    ///
    /// - `ResourceOwnerId` - Owner whose resources should be released.
    /// - `Option<TrackedResourceKind>` - Optional category filter (`None` releases every category).
    ///
    /// # Returns
    ///
    /// - `usize` - Number of resources removed from the live registry.
    pub fn release_owner_resources(
        &mut self,
        owner: ResourceOwnerId,
        kind_filter: Option<TrackedResourceKind>,
    ) -> usize {
        let Self {
            live_resources,
            total_releases,
            ..
        } = self;
        let before_count: usize = live_resources.len();
        live_resources.retain(|_, record: &mut TrackedResourceRecord| {
            let owner_matches: bool = record.get_owner() == owner;
            let kind_matches: bool = match kind_filter {
                Some(target_kind) => record.get_kind() == target_kind,
                None => true,
            };
            !(owner_matches && kind_matches)
        });
        let released_count: usize = before_count.saturating_sub(live_resources.len());
        *total_releases = total_releases.saturating_add(released_count as u64);
        released_count
    }

    /// Returns the number of live tracked resources currently owned by `owner`.
    ///
    /// # Arguments
    ///
    /// - `ResourceOwnerId` - Owner identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Live resource count for `owner`.
    #[must_use]
    pub fn live_count_for_owner(&self, owner: ResourceOwnerId) -> usize {
        self.get_live_resources()
            .values()
            .filter(|record: &&TrackedResourceRecord| record.get_owner() == owner)
            .count()
    }

    /// Returns the aggregate live memory and VRAM bytes currently owned by `owner`.
    ///
    /// # Arguments
    ///
    /// - `ResourceOwnerId` - Owner identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Aggregate tracked byte footprint for `owner`.
    #[must_use]
    pub fn live_bytes_for_owner(&self, owner: ResourceOwnerId) -> usize {
        self.get_live_resources()
            .values()
            .filter(|record: &&TrackedResourceRecord| record.get_owner() == owner)
            .fold(0usize, |acc: usize, record: &TrackedResourceRecord| {
                acc.saturating_add(record.get_byte_size())
            })
    }

    /// Removes destroyed owner records that have zero remaining live resources to prevent unbounded growth.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of retired destroyed-owner entries pruned.
    pub fn prune_clean_destroyed_owners(&mut self) -> usize {
        let Self {
            live_resources,
            destroyed_owners,
            ..
        } = self;
        let active_owners: HashSet<ResourceOwnerId> = live_resources
            .values()
            .map(|record: &TrackedResourceRecord| record.get_owner())
            .collect();
        let before_count: usize = destroyed_owners.len();
        destroyed_owners.retain(|owner_id: &ResourceOwnerId, _: &mut (u64, u64)| {
            active_owners.contains(owner_id)
        });
        before_count.saturating_sub(destroyed_owners.len())
    }

    /// Reports whether any destroyed owner still retains overdue live resources past `grace_period_ms`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current monotonic timestamp in milliseconds.
    /// - `u64` - Grace period in milliseconds after owner destruction.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one leaked resource is attributed.
    #[must_use]
    pub fn has_leaks(&self, now_ms: u64, grace_period_ms: u64) -> bool {
        self.snapshot(now_ms, grace_period_ms)
            .get_destroyed_owner_live_objects()
            > 0
    }
}

/// Leak-status inspection helpers for `ResourceAccountingSnapshot`.
impl ResourceAccountingSnapshot {
    /// Returns `true` when zero overdue objects remain alive under destroyed owners.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when no leaked objects are present.
    #[must_use]
    pub fn is_leak_free(&self) -> bool {
        self.get_destroyed_owner_live_objects() == 0 && self.get_leaks().is_empty()
    }
}
