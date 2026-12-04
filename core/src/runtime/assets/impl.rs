use super::*;

/// Human-readable formatting for `AssetError`.
impl fmt::Display for AssetError {
    /// Formats an `AssetError` diagnostic message.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let message: &str = match self {
            Self::ExceedsBudget => ASSET_ERR_BUDGET_EXCEEDED,
            Self::Canceled => ASSET_ERR_CANCELED,
            Self::InvalidHandle => ASSET_ERR_INVALID_HANDLE,
        };
        formatter.write_str(message)
    }
}

/// Standard `Error` implementation for `AssetError`.
impl Error for AssetError {}

/// Default RAM and VRAM asset budget configuration.
impl Default for AssetBudgetConfig {
    /// Creates the default `AssetBudgetConfig` (`64 MiB` RAM, `128 MiB` VRAM).
    ///
    /// # Returns
    ///
    /// - `Self` - Default budget configuration.
    fn default() -> Self {
        Self::new(
            DEFAULT_ASSET_RAM_BUDGET_BYTES,
            DEFAULT_ASSET_VRAM_BUDGET_BYTES,
        )
    }
}

/// Default empty `AssetManager` configured with default RAM and VRAM budgets.
impl Default for AssetManager {
    /// Creates an empty `AssetManager` with default budgets.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty budgeted asset manager.
    fn default() -> Self {
        Self::with_budget(AssetBudgetConfig::default())
    }
}

/// Cancelable loading, deterministic LRU budget enforcement, and `ResourceAccountant` lifecycle tracking for `AssetManager`.
impl AssetManager {
    /// Creates an empty `AssetManager` enforcing explicit RAM and VRAM byte budgets.
    ///
    /// # Arguments
    ///
    /// - `AssetBudgetConfig` - Maximum resident RAM and VRAM byte budgets.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured empty asset manager.
    #[must_use]
    pub fn with_budget(budget: AssetBudgetConfig) -> Self {
        Self {
            budget,
            entries: Vec::new(),
            generations: Vec::new(),
            free_slots: Vec::new(),
            key_index: HashMap::new(),
            ram_used_bytes: 0,
            vram_used_bytes: 0,
            access_clock: 0,
            clock_hand: 0,
            hits: 0,
            coalesced_hits: 0,
            misses: 0,
            evictions: 0,
            cancellations: 0,
        }
    }

    /// Advances and returns the next monotonic logical LRU access tick.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly incremented access tick.
    fn next_access_tick(&mut self) -> u64 {
        let next_tick: u64 = self.get_access_clock().saturating_add(1);
        self.set_access_clock(next_tick);
        next_tick
    }

    /// Removes and returns the entry at `slot_index`, updating key index, free-list, byte totals, and generation.
    ///
    /// # Arguments
    ///
    /// - `usize` - Slot index to clear.
    ///
    /// # Returns
    ///
    /// - `Option<AssetSlotEntry>` - Removed slot entry, if occupied.
    fn take_slot(&mut self, slot_index: usize) -> Option<AssetSlotEntry> {
        let removed: AssetSlotEntry = self.get_mut_entries().get_mut(slot_index)?.take()?;
        let removed_ram: usize = removed.get_ram_bytes();
        let removed_vram: usize = removed.get_vram_bytes();
        let next_ram: usize = self.get_ram_used_bytes().saturating_sub(removed_ram);
        let next_vram: usize = self.get_vram_used_bytes().saturating_sub(removed_vram);
        self.set_ram_used_bytes(next_ram);
        self.set_vram_used_bytes(next_vram);
        let handle: AssetHandle = removed.get_handle();
        let remove_key: bool = self.get_key_index().get(removed.get_key()).copied() == Some(handle);
        if remove_key {
            let _: Option<AssetHandle> = self.get_mut_key_index().remove(removed.get_key());
        }
        if let Some(gen_slot) = self.get_mut_generations().get_mut(slot_index) {
            *gen_slot = gen_slot.wrapping_add(1).max(1);
        }
        self.get_mut_free_slots().push(slot_index as u32);
        Some(removed)
    }

    /// Checks whether `handle` currently resolves to a live occupied slot with matching generation.
    ///
    /// # Arguments
    ///
    /// - `AssetHandle` - Candidate generation-stamped asset handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `handle` points to a live entry.
    #[must_use]
    pub fn is_handle_valid(&self, handle: AssetHandle) -> bool {
        let slot_index: usize = handle.get_slot_id() as usize;
        let Some(Some(entry)) = self.get_entries().get(slot_index) else {
            return false;
        };
        entry.get_handle() == handle
    }

    /// Starts a cancelable asset load request and registers its pending `AsyncTask` under `owner` in `accountant`.
    ///
    /// # Arguments
    ///
    /// - `KeyType` - Logical asset key (URI, path, or hash).
    /// - `ResourceOwnerId` - Single authoritative resource owner.
    /// - `AssetStorageKind` - Target residency domain (`Ram`, `Vram`, or `Hybrid`).
    /// - `&mut ResourceAccountant` - Framework resource accountant tracking the pending task.
    ///
    /// # Returns
    ///
    /// - `AssetHandle` - Generation-stamped handle for completing, canceling, or querying the asset.
    pub fn begin_load<KeyType>(
        &mut self,
        key: KeyType,
        owner: ResourceOwnerId,
        storage: AssetStorageKind,
        accountant: &mut ResourceAccountant,
    ) -> AssetHandle
    where
        KeyType: Into<String>,
    {
        let key_string: String = key.into();
        if let Some(existing_handle) = self.get_key_index().get(&key_string).copied()
            && self.is_handle_valid(existing_handle)
        {
            let existing_slot: usize = existing_handle.get_slot_id() as usize;
            let tick: u64 = self.next_access_tick();
            let mut is_ready_hit: bool = false;
            if let Some(Some(existing_entry)) = self.get_mut_entries().get_mut(existing_slot) {
                existing_entry.set_last_access_tick(tick);
                existing_entry.set_clock_referenced(true);
                is_ready_hit = existing_entry.get_state() == AssetLoadState::Ready;
            }
            let next_coalesced: u64 = self.get_coalesced_hits().saturating_add(1);
            self.set_coalesced_hits(next_coalesced);
            if is_ready_hit {
                let next_hits: u64 = self.get_hits().saturating_add(1);
                self.set_hits(next_hits);
            }
            return existing_handle;
        }
        let slot_index: usize = if let Some(reused) = self.get_mut_free_slots().pop() {
            reused as usize
        } else {
            let next_index: usize = self.get_entries().len();
            self.get_mut_entries().push(None);
            self.get_mut_generations().push(1);
            next_index
        };
        let generation: u32 = self.get_generations().get(slot_index).copied().unwrap_or(1);
        let handle: AssetHandle = AssetHandle::new(slot_index as u32, generation);
        let task_handle: u64 = accountant.register_auto_handle(
            owner,
            TrackedResourceKind::AsyncTask,
            0,
            ResourceRetentionClass::Active,
        );
        let tick: u64 = self.next_access_tick();
        let entry: AssetSlotEntry = AssetSlotEntry {
            handle,
            key: key_string.clone(),
            owner,
            storage,
            state: AssetLoadState::Pending,
            ram_bytes: 0,
            vram_bytes: 0,
            last_access_tick: tick,
            clock_referenced: false,
            pinned: false,
            payload: Vec::new(),
            task_account_handle: task_handle,
            ram_account_handle: 0,
            vram_account_handle: 0,
        };
        if let Some(slot_ref) = self.get_mut_entries().get_mut(slot_index) {
            *slot_ref = Some(entry);
        }
        let _: Option<AssetHandle> = self.get_mut_key_index().insert(key_string, handle);
        handle
    }

    /// Cancels an in-flight pending load, releases its `AsyncTask` from `accountant`, and invalidates `handle`.
    ///
    /// # Arguments
    ///
    /// - `AssetHandle` - Handle returned by `begin_load`.
    /// - `&mut ResourceAccountant` - Resource accountant releasing the pending task.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a pending load was canceled.
    pub fn cancel_load(
        &mut self,
        handle: AssetHandle,
        accountant: &mut ResourceAccountant,
    ) -> bool {
        let slot_index: usize = handle.get_slot_id() as usize;
        let is_pending: bool = self
            .get_entries()
            .get(slot_index)
            .and_then(|slot_opt: &Option<AssetSlotEntry>| slot_opt.as_ref())
            .is_some_and(|entry: &AssetSlotEntry| {
                entry.get_handle() == handle && entry.get_state() == AssetLoadState::Pending
            });
        if !is_pending {
            return false;
        }
        if let Some(entry) = self.take_slot(slot_index) {
            release_entry_accounting(&entry, accountant, false);
            let next_cancels: u64 = self.get_cancellations().saturating_add(1);
            self.set_cancellations(next_cancels);
            true
        } else {
            false
        }
    }

    /// Completes a pending asset load, enforcing RAM/VRAM budgets via deterministic LRU eviction and registering allocations in `accountant`.
    ///
    /// # Arguments
    ///
    /// - `AssetHandle` - Pending load handle returned by `begin_load`.
    /// - `Vec<u8>` - Decoded CPU payload bytes (discarded for `AssetStorageKind::Vram`).
    /// - `usize` - GPU VRAM byte footprint (ignored for `AssetStorageKind::Ram`).
    /// - `&mut ResourceAccountant` - Resource accountant updated with released tasks, evictions, and live allocations.
    ///
    /// # Returns
    ///
    /// - `Result<(), AssetError>` - `Ok(())` once resident, or `InvalidHandle` / `ExceedsBudget` on failure.
    pub fn complete_load(
        &mut self,
        handle: AssetHandle,
        payload: Vec<u8>,
        vram_bytes: usize,
        accountant: &mut ResourceAccountant,
    ) -> Result<(), AssetError> {
        let slot_index: usize = handle.get_slot_id() as usize;
        let (owner, storage, pinned, task_handle): (ResourceOwnerId, AssetStorageKind, bool, u64) = {
            let Some(Some(entry)) = self.get_entries().get(slot_index) else {
                return Err(AssetError::InvalidHandle);
            };
            if entry.get_handle() != handle {
                return Err(AssetError::InvalidHandle);
            }
            if entry.get_state() == AssetLoadState::Ready {
                let tick: u64 = self.next_access_tick();
                if let Some(Some(live_entry)) = self.get_mut_entries().get_mut(slot_index) {
                    live_entry.set_last_access_tick(tick);
                    live_entry.set_clock_referenced(true);
                }
                return Ok(());
            }
            if entry.get_state() != AssetLoadState::Pending {
                return Err(AssetError::Canceled);
            }
            (
                entry.get_owner(),
                entry.get_storage(),
                entry.get_pinned(),
                entry.get_task_account_handle(),
            )
        };
        let (stored_payload, ram_bytes, effective_vram): (Vec<u8>, usize, usize) = match storage {
            AssetStorageKind::Ram => {
                let len: usize = payload.len();
                (payload, len, 0)
            }
            AssetStorageKind::Vram => (Vec::new(), 0, vram_bytes),
            AssetStorageKind::Hybrid => {
                let len: usize = payload.len();
                (payload, len, vram_bytes)
            }
        };
        let budget: AssetBudgetConfig = self.get_budget();
        if ram_bytes > budget.get_ram_budget_bytes()
            || effective_vram > budget.get_vram_budget_bytes()
        {
            if let Some(removed) = self.take_slot(slot_index) {
                release_entry_accounting(&removed, accountant, false);
            }
            return Err(AssetError::ExceedsBudget);
        }
        let target_ram: usize = budget.get_ram_budget_bytes().saturating_sub(ram_bytes);
        let target_vram: usize = budget
            .get_vram_budget_bytes()
            .saturating_sub(effective_vram);
        let _: usize = self.evict_to_budget(target_ram, target_vram, accountant);
        if self.get_ram_used_bytes().saturating_add(ram_bytes) > budget.get_ram_budget_bytes()
            || self.get_vram_used_bytes().saturating_add(effective_vram)
                > budget.get_vram_budget_bytes()
        {
            if let Some(removed) = self.take_slot(slot_index) {
                release_entry_accounting(&removed, accountant, false);
            }
            return Err(AssetError::ExceedsBudget);
        }
        if task_handle != 0 {
            let _: bool = accountant.release_resource(TrackedResourceKind::AsyncTask, task_handle);
        }
        let retention: ResourceRetentionClass = if pinned {
            ResourceRetentionClass::Active
        } else {
            ResourceRetentionClass::ExpectedRetained
        };
        let ram_account_handle: u64 = if ram_bytes > 0 {
            accountant.register_auto_handle(
                owner,
                TrackedResourceKind::CacheAllocation,
                ram_bytes,
                retention,
            )
        } else {
            0
        };
        let vram_account_handle: u64 = if effective_vram > 0 {
            accountant.register_auto_handle(
                owner,
                TrackedResourceKind::GpuTexture,
                effective_vram,
                retention,
            )
        } else {
            0
        };
        let tick: u64 = self.next_access_tick();
        if let Some(Some(entry)) = self.get_mut_entries().get_mut(slot_index) {
            entry.set_state(AssetLoadState::Ready);
            entry.set_ram_bytes(ram_bytes);
            entry.set_vram_bytes(effective_vram);
            entry.set_last_access_tick(tick);
            entry.set_clock_referenced(false);
            entry.set_payload(stored_payload);
            entry.set_task_account_handle(0);
            entry.set_ram_account_handle(ram_account_handle);
            entry.set_vram_account_handle(vram_account_handle);
        }
        let next_ram: usize = self.get_ram_used_bytes().saturating_add(ram_bytes);
        let next_vram: usize = self.get_vram_used_bytes().saturating_add(effective_vram);
        self.set_ram_used_bytes(next_ram);
        self.set_vram_used_bytes(next_vram);
        Ok(())
    }

    /// Synchronously inserts a ready asset under `owner`, enforcing budgets and registering with `accountant`.
    ///
    /// # Arguments
    ///
    /// - `KeyType` - Logical asset key.
    /// - `ResourceOwnerId` - Single authoritative resource owner.
    /// - `AssetStorageKind` - Memory residency domain.
    /// - `Vec<u8>` - Decoded CPU payload bytes.
    /// - `usize` - GPU VRAM byte footprint.
    /// - `&mut ResourceAccountant` - Resource accountant receiving lifecycle updates.
    ///
    /// # Returns
    ///
    /// - `Result<AssetHandle, AssetError>` - Live generation-stamped handle or budget error.
    pub fn insert_ready<KeyType>(
        &mut self,
        key: KeyType,
        owner: ResourceOwnerId,
        storage: AssetStorageKind,
        payload: Vec<u8>,
        vram_bytes: usize,
        accountant: &mut ResourceAccountant,
    ) -> Result<AssetHandle, AssetError>
    where
        KeyType: Into<String>,
    {
        let handle: AssetHandle = self.begin_load(key, owner, storage, accountant);
        self.complete_load(handle, payload, vram_bytes, accountant)?;
        Ok(handle)
    }

    /// Looks up a resident asset payload by generation-stamped `handle`, updating LRU recency and hit/miss counters.
    ///
    /// # Arguments
    ///
    /// - `AssetHandle` - Generation-stamped asset handle.
    ///
    /// # Returns
    ///
    /// - `Option<&[u8]>` - Borrowed payload slice when resident and valid.
    pub fn get(&mut self, handle: AssetHandle) -> Option<&[u8]> {
        let slot_index: usize = handle.get_slot_id() as usize;
        let is_ready: bool = self
            .get_entries()
            .get(slot_index)
            .and_then(|slot_opt: &Option<AssetSlotEntry>| slot_opt.as_ref())
            .is_some_and(|entry: &AssetSlotEntry| {
                entry.get_handle() == handle && entry.get_state() == AssetLoadState::Ready
            });
        if !is_ready {
            let next_misses: u64 = self.get_misses().saturating_add(1);
            self.set_misses(next_misses);
            return None;
        }
        let tick: u64 = self.next_access_tick();
        let next_hits: u64 = self.get_hits().saturating_add(1);
        self.set_hits(next_hits);
        if let Some(Some(entry)) = self.get_mut_entries().get_mut(slot_index) {
            entry.set_last_access_tick(tick);
            entry.set_clock_referenced(true);
            Some(entry.get_payload().as_slice())
        } else {
            None
        }
    }

    /// Looks up a resident asset by logical string `key`, refreshing its LRU timestamp on hit.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical asset key.
    ///
    /// # Returns
    ///
    /// - `Option<(AssetHandle, &[u8])>` - Live handle and borrowed payload slice on hit.
    pub fn get_by_key(&mut self, key: &str) -> Option<(AssetHandle, &[u8])> {
        let Some(handle) = self.get_key_index().get(key).copied() else {
            let next_misses: u64 = self.get_misses().saturating_add(1);
            self.set_misses(next_misses);
            return None;
        };
        let payload: &[u8] = self.get(handle)?;
        Some((handle, payload))
    }

    /// Pins or unpins a live asset to protect or expose it during automatic LRU budget eviction.
    ///
    /// # Arguments
    ///
    /// - `AssetHandle` - Generation-stamped asset handle.
    /// - `bool` - `true` to pin against LRU eviction, `false` to allow eviction.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the handle was valid and updated.
    pub fn set_pinned(&mut self, handle: AssetHandle, pinned: bool) -> bool {
        let slot_index: usize = handle.get_slot_id() as usize;
        if let Some(Some(entry)) = self.get_mut_entries().get_mut(slot_index)
            && entry.get_handle() == handle
        {
            entry.set_pinned(pinned);
            return true;
        }
        false
    }

    /// Explicitly releases one asset and removes all associated entries from `accountant`.
    ///
    /// # Arguments
    ///
    /// - `AssetHandle` - Generation-stamped asset handle.
    /// - `&mut ResourceAccountant` - Resource accountant receiving release notifications.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the asset existed and was released.
    pub fn release(&mut self, handle: AssetHandle, accountant: &mut ResourceAccountant) -> bool {
        if !self.is_handle_valid(handle) {
            return false;
        }
        let slot_index: usize = handle.get_slot_id() as usize;
        if let Some(entry) = self.take_slot(slot_index) {
            release_entry_accounting(&entry, accountant, false);
            true
        } else {
            false
        }
    }

    /// Evicts unpinned least-recently-used assets until RAM and VRAM usage fall within the requested target ceilings.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target maximum resident CPU RAM bytes.
    /// - `usize` - Target maximum resident GPU VRAM bytes.
    /// - `&mut ResourceAccountant` - Resource accountant receiving release calls for each evicted entry.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of assets evicted.
    pub fn evict_to_budget(
        &mut self,
        target_ram_bytes: usize,
        target_vram_bytes: usize,
        accountant: &mut ResourceAccountant,
    ) -> usize {
        let mut evicted_count: usize = 0;
        loop {
            let need_ram: bool = self.get_ram_used_bytes() > target_ram_bytes;
            let need_vram: bool = self.get_vram_used_bytes() > target_vram_bytes;
            if !need_ram && !need_vram {
                break;
            }
            let mut hand: usize = self.get_clock_hand();
            let victim_opt: Option<usize> = select_clock_lru_eviction_slot(
                self.get_mut_entries().as_mut_slice(),
                &mut hand,
                need_ram,
                need_vram,
            );
            self.set_clock_hand(hand);
            let Some(victim_slot) = victim_opt else {
                break;
            };
            if let Some(victim) = self.take_slot(victim_slot) {
                release_entry_accounting(&victim, accountant, false);
                evicted_count = evicted_count.saturating_add(1);
                let next_evictions: u64 = self.get_evictions().saturating_add(1);
                self.set_evictions(next_evictions);
            } else {
                break;
            }
        }
        evicted_count
    }

    /// Releases every asset owned by `owner`, deferring VRAM retirement when `retire_fence_id` is still in flight on the GPU.
    ///
    /// # Arguments
    ///
    /// - `ResourceOwnerId` - Destroyed owner identifier.
    /// - `u64` - Monotonic destruction timestamp in milliseconds.
    /// - `u64` - GPU fence required before VRAM release (`0` for immediate release).
    /// - `&mut ResourceAccountant` - Resource accountant recording owner destruction and releases.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of asset entries removed from the manager.
    pub fn release_owner(
        &mut self,
        owner: ResourceOwnerId,
        now_ms: u64,
        retire_fence_id: u64,
        accountant: &mut ResourceAccountant,
    ) -> usize {
        let defer_vram: bool = retire_fence_id > accountant.get_completed_gpu_fence_id();
        let matching_slots: Vec<usize> = self
            .get_entries()
            .iter()
            .enumerate()
            .filter_map(|(slot_index, slot_opt): (usize, &Option<AssetSlotEntry>)| {
                let entry: &AssetSlotEntry = slot_opt.as_ref()?;
                if entry.get_owner() == owner {
                    Some(slot_index)
                } else {
                    None
                }
            })
            .collect();
        let mut released_count: usize = 0;
        for slot_index in matching_slots {
            if let Some(entry) = self.take_slot(slot_index) {
                release_entry_accounting(&entry, accountant, defer_vram);
                released_count = released_count.saturating_add(1);
            }
        }
        let _: usize = accountant.mark_owner_destroyed(owner, now_ms, retire_fence_id);
        let _: usize = accountant.prune_clean_destroyed_owners();
        released_count
    }

    /// Captures a structured telemetry snapshot of current asset counts, memory footprints, and cache statistics.
    ///
    /// # Returns
    ///
    /// - `AssetManagerStats` - Current asset manager telemetry snapshot.
    #[must_use]
    pub fn stats(&self) -> AssetManagerStats {
        let mut live_assets: usize = 0;
        let mut pending_assets: usize = 0;
        for entry in self.get_entries().iter().flatten() {
            match entry.get_state() {
                AssetLoadState::Ready => live_assets = live_assets.saturating_add(1),
                AssetLoadState::Pending => pending_assets = pending_assets.saturating_add(1),
                AssetLoadState::Canceled | AssetLoadState::Evicted => {}
            }
        }
        let budget: AssetBudgetConfig = self.get_budget();
        AssetManagerStats {
            live_assets,
            pending_assets,
            ram_used_bytes: self.get_ram_used_bytes(),
            ram_budget_bytes: budget.get_ram_budget_bytes(),
            vram_used_bytes: self.get_vram_used_bytes(),
            vram_budget_bytes: budget.get_vram_budget_bytes(),
            hits: self.get_hits(),
            misses: self.get_misses(),
            evictions: self.get_evictions(),
            cancellations: self.get_cancellations(),
        }
    }
}
