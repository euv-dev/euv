use super::*;

/// Conversion helpers for `SlotId`.
impl SlotId {
    /// Converts the slot index into a `usize` for slice indexing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - The slot identifier to convert.
    ///
    /// # Returns
    ///
    /// - `usize` - The zero-based vector index.
    #[must_use]
    pub fn as_usize(&self) -> usize {
        self.get_index() as usize
    }
}

/// Construction and inspection helpers for `SignalId`.
impl SignalId {
    /// Creates a new `SignalId` wrapping the provided `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `SlotId` - The backing arena slot identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - The constructed signal identifier.
    #[must_use]
    pub fn from_slot(slot: SlotId) -> Self {
        Self(slot)
    }

    /// Returns the underlying `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - The signal identifier.
    ///
    /// # Returns
    ///
    /// - `SlotId` - The underlying slot identifier.
    #[must_use]
    pub fn slot(&self) -> SlotId {
        self.0
    }
}

/// Construction and inspection helpers for `MemoId`.
impl MemoId {
    /// Creates a new `MemoId` wrapping the provided `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `SlotId` - The backing arena slot identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - The constructed memo identifier.
    #[must_use]
    pub fn from_slot(slot: SlotId) -> Self {
        Self(slot)
    }

    /// Returns the underlying `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - The memo identifier.
    ///
    /// # Returns
    ///
    /// - `SlotId` - The underlying slot identifier.
    #[must_use]
    pub fn slot(&self) -> SlotId {
        self.0
    }
}

/// Construction and inspection helpers for `EffectId`.
impl EffectId {
    /// Creates a new `EffectId` wrapping the provided `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `SlotId` - The backing arena slot identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - The constructed effect identifier.
    #[must_use]
    pub fn from_slot(slot: SlotId) -> Self {
        Self(slot)
    }

    /// Returns the underlying `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - The effect identifier.
    ///
    /// # Returns
    ///
    /// - `SlotId` - The underlying slot identifier.
    #[must_use]
    pub fn slot(&self) -> SlotId {
        self.0
    }
}

/// Construction and inspection helpers for `ScopeId`.
impl ScopeId {
    /// Creates a new `ScopeId` wrapping the provided `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `SlotId` - The backing arena slot identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - The constructed scope identifier.
    #[must_use]
    pub fn from_slot(slot: SlotId) -> Self {
        Self(slot)
    }

    /// Returns the underlying `SlotId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - The scope identifier.
    ///
    /// # Returns
    ///
    /// - `SlotId` - The underlying slot identifier.
    #[must_use]
    pub fn slot(&self) -> SlotId {
        self.0
    }

    /// Packs this `ScopeId` into a lossless opaque `u64` tag (`(generation << 32) | index`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scope identifier to encode.
    ///
    /// # Returns
    ///
    /// - `u64` - Lossless 64-bit packed scope tag.
    #[must_use]
    #[inline(always)]
    pub fn to_raw_u64(&self) -> u64 {
        let slot: SlotId = self.slot();
        ((slot.get_generation() as u64) << 32) | (slot.get_index() as u64)
    }

    /// Restores a `ScopeId` from a packed `u64` tag created by `ScopeId::to_raw_u64`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Packed 64-bit scope tag.
    ///
    /// # Returns
    ///
    /// - `Self` - Restored scope identifier.
    #[must_use]
    #[inline(always)]
    pub fn from_raw_u64(raw: u64) -> Self {
        let index: u32 = (raw & 0xFFFF_FFFF) as u32;
        let generation: u32 = (raw >> 32) as u32;
        Self::from_slot(SlotId::new(index, generation))
    }
}
