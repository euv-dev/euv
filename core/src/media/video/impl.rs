use super::*;

/// Blanket `PlatformSend` implementation for all `Send` types on native multi-threaded targets.
#[cfg(not(target_arch = "wasm32"))]
impl<T> PlatformSend for T where T: Send + ?Sized {}

/// Blanket `PlatformSend` implementation for all types on single-threaded WebAssembly targets.
#[cfg(target_arch = "wasm32")]
impl<T> PlatformSend for T where T: ?Sized {}

/// Default SDR BT.709 color profile for `VideoColorInfo`.
impl Default for VideoColorInfo {
    /// Creates standard 8-bit limited-range BT.709 SDR color metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - Default SDR color metadata.
    fn default() -> Self {
        Self::sdr_bt709()
    }
}

/// Color-space constructors, CICP `nclx` decoding, and HDR helpers for `VideoColorInfo`.
impl VideoColorInfo {
    /// Constructs standard 8-bit limited-range ITU-R BT.709 SDR color metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - SDR BT.709 color metadata.
    #[must_use]
    pub const fn sdr_bt709() -> Self {
        Self {
            primaries: ColorPrimaries::Bt709,
            transfer: TransferCharacteristics::Bt709,
            matrix: MatrixCoefficients::Bt709,
            range: ColorRange::Limited,
            bit_depth: 8,
            max_cll_nits: 0,
            max_fall_nits: 0,
        }
    }

    /// Constructs 10-bit HDR10 BT.2020 PQ ST.2084 color metadata with mastering light levels.
    ///
    /// # Arguments
    ///
    /// - `u16` - Maximum Content Light Level (`MaxCLL`) in nits.
    /// - `u16` - Maximum Frame-Average Light Level (`MaxFALL`) in nits.
    ///
    /// # Returns
    ///
    /// - `Self` - HDR10 BT.2020 PQ color metadata.
    #[must_use]
    pub const fn hdr10_bt2020_pq(max_cll_nits: u16, max_fall_nits: u16) -> Self {
        Self {
            primaries: ColorPrimaries::Bt2020,
            transfer: TransferCharacteristics::PqSt2084,
            matrix: MatrixCoefficients::Bt2020Ncl,
            range: ColorRange::Limited,
            bit_depth: 10,
            max_cll_nits,
            max_fall_nits,
        }
    }

    /// Decodes ISO/IEC 23091-2 (`colr` `nclx`) CICP integer codes into `VideoColorInfo`.
    ///
    /// # Arguments
    ///
    /// - `u16` - CICP color primaries code.
    /// - `u16` - CICP transfer characteristics code.
    /// - `u16` - CICP matrix coefficients code.
    /// - `bool` - `true` for full-range quantization, `false` for studio limited range.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded color space and HDR metadata.
    #[must_use]
    pub const fn from_nclx(
        primaries_code: u16,
        transfer_code: u16,
        matrix_code: u16,
        full_range: bool,
    ) -> Self {
        let primaries: ColorPrimaries = match primaries_code {
            1 => ColorPrimaries::Bt709,
            5 | 6 => ColorPrimaries::Bt601,
            9 => ColorPrimaries::Bt2020,
            12 => ColorPrimaries::DisplayP3,
            other => ColorPrimaries::Unknown(other),
        };
        let transfer: TransferCharacteristics = match transfer_code {
            1 => TransferCharacteristics::Bt709,
            8 => TransferCharacteristics::Linear,
            13 => TransferCharacteristics::Srgb,
            16 => TransferCharacteristics::PqSt2084,
            18 => TransferCharacteristics::Hlg,
            other => TransferCharacteristics::Unknown(other),
        };
        let matrix: MatrixCoefficients = match matrix_code {
            0 => MatrixCoefficients::Identity,
            1 => MatrixCoefficients::Bt709,
            5 | 6 => MatrixCoefficients::Bt601,
            9 => MatrixCoefficients::Bt2020Ncl,
            other => MatrixCoefficients::Unknown(other),
        };
        let range: ColorRange = if full_range {
            ColorRange::Full
        } else {
            ColorRange::Limited
        };
        let bit_depth: u8 = if matches!(
            transfer,
            TransferCharacteristics::PqSt2084 | TransferCharacteristics::Hlg
        ) {
            10
        } else {
            8
        };
        Self {
            primaries,
            transfer,
            matrix,
            range,
            bit_depth,
            max_cll_nits: 0,
            max_fall_nits: 0,
        }
    }

    /// Encodes this color metadata back into ISO/IEC 23091-2 (`nclx`) CICP integer codes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Color metadata reference.
    ///
    /// # Returns
    ///
    /// - `(u16, u16, u16, bool)` - `(primaries, transfer, matrix, full_range)` tuple.
    #[must_use]
    pub const fn to_nclx(&self) -> (u16, u16, u16, bool) {
        let Self {
            primaries,
            transfer,
            matrix,
            range,
            ..
        } = *self;
        let p_code: u16 = match primaries {
            ColorPrimaries::Bt709 => 1,
            ColorPrimaries::Bt601 => 6,
            ColorPrimaries::Bt2020 => 9,
            ColorPrimaries::DisplayP3 => 12,
            ColorPrimaries::Unknown(code) => code,
        };
        let t_code: u16 = match transfer {
            TransferCharacteristics::Bt709 => 1,
            TransferCharacteristics::Linear => 8,
            TransferCharacteristics::Srgb => 13,
            TransferCharacteristics::PqSt2084 => 16,
            TransferCharacteristics::Hlg => 18,
            TransferCharacteristics::Unknown(code) => code,
        };
        let m_code: u16 = match matrix {
            MatrixCoefficients::Identity => 0,
            MatrixCoefficients::Bt709 => 1,
            MatrixCoefficients::Bt601 => 6,
            MatrixCoefficients::Bt2020Ncl => 9,
            MatrixCoefficients::Unknown(code) => code,
        };
        let full_range: bool = matches!(range, ColorRange::Full);
        (p_code, t_code, m_code, full_range)
    }

    /// Returns `true` when the transfer function indicates HDR (`PQ ST.2084` or `HLG`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Color metadata reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for HDR streams.
    #[must_use]
    pub const fn is_hdr(&self) -> bool {
        let Self { transfer, .. } = *self;
        matches!(
            transfer,
            TransferCharacteristics::PqSt2084 | TransferCharacteristics::Hlg
        )
    }
}

/// Platform hardware video decoder capability probe helpers.
impl HardwareDecoderProbe {
    /// Returns the preferred native hardware decode backend kind for the active compilation target.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderKind` - Target OS hardware decoder backend kind.
    #[must_use]
    pub const fn preferred_for_host() -> HardwareDecoderKind {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            HardwareDecoderKind::VideoToolbox
        }
        #[cfg(target_os = "android")]
        {
            HardwareDecoderKind::MediaCodec
        }
        #[cfg(target_os = "windows")]
        {
            HardwareDecoderKind::Dxva
        }
        #[cfg(target_os = "linux")]
        {
            HardwareDecoderKind::Vaapi
        }
        #[cfg(target_arch = "wasm32")]
        {
            HardwareDecoderKind::WebCodecs
        }
        #[cfg(not(any(
            target_os = "macos",
            target_os = "ios",
            target_os = "android",
            target_os = "windows",
            target_os = "linux",
            target_arch = "wasm32"
        )))]
        {
            HardwareDecoderKind::SoftwareFallback
        }
    }

    /// Returns baseline hardware capabilities associated with a target decoder backend kind.
    ///
    /// # Arguments
    ///
    /// - `HardwareDecoderKind` - Backend kind to query.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderCapabilities` - Advertised capability profile.
    #[must_use]
    pub const fn capabilities_for(kind: HardwareDecoderKind) -> HardwareDecoderCapabilities {
        match kind {
            HardwareDecoderKind::VideoToolbox => HardwareDecoderCapabilities {
                kind,
                zero_copy_gpu_interop: true,
                supports_h264: true,
                supports_h265: true,
                supports_vp9: true,
                supports_av1: true,
                supports_hdr10: true,
                max_width: 7_680,
                max_height: 4_320,
            },
            HardwareDecoderKind::MediaCodec => HardwareDecoderCapabilities {
                kind,
                zero_copy_gpu_interop: true,
                supports_h264: true,
                supports_h265: true,
                supports_vp9: true,
                supports_av1: true,
                supports_hdr10: true,
                max_width: 3_840,
                max_height: 2_160,
            },
            HardwareDecoderKind::Dxva | HardwareDecoderKind::Vaapi => HardwareDecoderCapabilities {
                kind,
                zero_copy_gpu_interop: true,
                supports_h264: true,
                supports_h265: true,
                supports_vp9: true,
                supports_av1: true,
                supports_hdr10: true,
                max_width: 7_680,
                max_height: 4_320,
            },
            HardwareDecoderKind::WebCodecs => HardwareDecoderCapabilities {
                kind,
                zero_copy_gpu_interop: true,
                supports_h264: true,
                supports_h265: false,
                supports_vp9: true,
                supports_av1: true,
                supports_hdr10: false,
                max_width: 3_840,
                max_height: 2_160,
            },
            HardwareDecoderKind::SoftwareFallback => HardwareDecoderCapabilities {
                kind,
                zero_copy_gpu_interop: false,
                supports_h264: false,
                supports_h265: false,
                supports_vp9: false,
                supports_av1: false,
                supports_hdr10: true,
                max_width: 4_096,
                max_height: 2_160,
            },
        }
    }
}

/// Default bounded CPU frame pool constructor.
impl Default for VideoFramePool {
    /// Creates a bounded `VideoFramePool` using `VIDEO_DEFAULT_POOL_CAPACITY`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized pool.
    fn default() -> Self {
        Self::with_capacity(VIDEO_DEFAULT_POOL_CAPACITY)
    }
}

/// Bounded zero-allocation steady-state buffer acquisition and recycling for `VideoFramePool`.
impl VideoFramePool {
    /// Creates a bounded CPU video frame pool allowing at most `capacity` simultaneous buffers.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of buffers (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Bounded `VideoFramePool`.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap: usize = capacity.max(1);
        let state: VideoFramePoolState = VideoFramePoolState {
            capacity: cap,
            in_use: 0,
            next_slot_id: 0,
            free_buffers: Vec::with_capacity(cap),
            allocations: 0,
            reuse_hits: 0,
            backpressure_rejects: 0,
            recycled_count: 0,
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self {
                inner: Arc::new(RwLock::new(state)),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                inner: Rc::new(RefCell::new(state)),
            }
        }
    }

    /// Acquires a reusable RGBA8 frame buffer sized for `width x height`, returning `None` when bounded capacity is exhausted.
    /// Lock contention waits for ownership so `None` never represents a transient acquisition failure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    ///
    /// # Returns
    ///
    /// - `Option<PooledVideoFrame>` - Reusable frame buffer or `None` under bounded backpressure.
    #[must_use]
    pub fn acquire(&self, width: u32, height: u32) -> Option<PooledVideoFrame> {
        let needed: usize = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        let Self { inner } = self;
        #[cfg(not(target_arch = "wasm32"))]
        let mut guard: RwLockWriteGuard<'_, VideoFramePoolState> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        #[cfg(target_arch = "wasm32")]
        let mut pool_guard: RefMut<'_, VideoFramePoolState> = inner.try_borrow_mut().ok()?;
        #[cfg(not(target_arch = "wasm32"))]
        let guard: &mut VideoFramePoolState = &mut guard;
        #[cfg(target_arch = "wasm32")]
        let guard: &mut VideoFramePoolState = &mut pool_guard;
        Self::acquire_locked(guard, width, height, needed)
    }

    /// Internal locked buffer acquisition routine shared across native and wasm32 targets.
    ///
    /// # Arguments
    ///
    /// - `&mut VideoFramePoolState` - Mutable pool state.
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `usize` - Required byte length (`width * height * 4`).
    ///
    /// # Returns
    ///
    /// - `Option<PooledVideoFrame>` - Pooled buffer or `None` when full.
    fn acquire_locked(
        state: &mut VideoFramePoolState,
        width: u32,
        height: u32,
        needed: usize,
    ) -> Option<PooledVideoFrame> {
        if state.get_in_use() >= state.get_capacity() {
            let next_rejects: u64 = state.get_backpressure_rejects().saturating_add(1);
            state.set_backpressure_rejects(next_rejects);
            return None;
        }
        if let Some(mut recycled) = state.get_mut_free_buffers().pop() {
            let next_in_use: usize = state.get_in_use().saturating_add(1);
            state.set_in_use(next_in_use);
            let next_hits: u64 = state.get_reuse_hits().saturating_add(1);
            state.set_reuse_hits(next_hits);
            recycled.set_width(width);
            recycled.set_height(height);
            let pixels: &mut Vec<u8> = recycled.get_mut_pixels();
            if pixels.len() != needed {
                pixels.resize(needed, 0);
            }
            return Some(recycled);
        }
        let slot_id: usize = state.get_next_slot_id();
        state.set_next_slot_id(slot_id.saturating_add(1));
        let next_in_use: usize = state.get_in_use().saturating_add(1);
        state.set_in_use(next_in_use);
        let next_allocs: u64 = state.get_allocations().saturating_add(1);
        state.set_allocations(next_allocs);
        Some(PooledVideoFrame {
            slot_id,
            width,
            height,
            pixels: vec![0; needed],
        })
    }

    /// Returns a checked-out CPU video frame buffer back into the bounded pool for zero-allocation reuse.
    /// Recycling waits for pool ownership so transient contention cannot leak the checked-out slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    /// - `PooledVideoFrame` - Frame buffer to recycle.
    pub fn recycle(&self, frame: PooledVideoFrame) {
        let Self { inner } = self;
        #[cfg(not(target_arch = "wasm32"))]
        let mut guard: RwLockWriteGuard<'_, VideoFramePoolState> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        #[cfg(target_arch = "wasm32")]
        let Ok(mut pool_guard) = inner.try_borrow_mut() else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        let guard: &mut VideoFramePoolState = &mut guard;
        #[cfg(target_arch = "wasm32")]
        let guard: &mut VideoFramePoolState = &mut pool_guard;
        let next_in_use: usize = guard.get_in_use().saturating_sub(1);
        guard.set_in_use(next_in_use);
        let next_recycled: u64 = guard.get_recycled_count().saturating_add(1);
        guard.set_recycled_count(next_recycled);
        let cap: usize = guard.get_capacity();
        if guard.get_free_buffers().len() < cap {
            guard.get_mut_free_buffers().push(frame);
        }
    }

    /// Recycles the CPU pixel buffer inside a `DecodedVideoFrame` when backed by `VideoFrameBacking::CpuPooled`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    /// - `DecodedVideoFrame` - Frame whose backing should be reclaimed if CPU-pooled.
    pub fn recycle_decoded_frame(&self, frame: DecodedVideoFrame) {
        let DecodedVideoFrame { backing, .. } = frame;
        if let VideoFrameBacking::CpuPooled(pooled) = backing {
            self.recycle(pooled);
        }
    }

    /// Returns a point-in-time telemetry snapshot of pool capacity, reuse hits, and allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    ///
    /// # Returns
    ///
    /// - `VideoFramePoolStats` - Pool usage and allocation telemetry.
    #[must_use]
    pub fn stats(&self) -> VideoFramePoolStats {
        let Self { inner } = self;
        #[cfg(not(target_arch = "wasm32"))]
        let guard: Option<RwLockReadGuard<'_, VideoFramePoolState>> = safe_rwlock_read(inner);
        #[cfg(not(target_arch = "wasm32"))]
        let Some(guard): Option<RwLockReadGuard<'_, VideoFramePoolState>> = guard else {
            return VideoFramePoolStats::default();
        };
        #[cfg(target_arch = "wasm32")]
        let Ok(guard) = inner.try_borrow() else {
            return VideoFramePoolStats::default();
        };
        VideoFramePoolStats::new(
            guard.get_capacity(),
            guard.get_in_use(),
            guard.get_free_buffers().len(),
            guard.get_allocations(),
            guard.get_reuse_hits(),
            guard.get_backpressure_rejects(),
            guard.get_recycled_count(),
        )
    }
}

/// Pure-Rust ISOBMFF/MP4 box parser, random-access keyframe lookup, and packet extraction for `Mp4Demuxer`.
impl Mp4Demuxer {
    /// Parses an ISOBMFF/MP4 byte stream (`ftyp`, `moov`/`mvhd`/`trak`/`tkhd`/`mdia`/`mdhd`/`hdlr`/`minf`/`stbl`, `mdat`).
    ///
    /// # Arguments
    ///
    /// - `LabelValue` - Complete MP4 container bytes convertible into shared `Arc<[u8]>`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed demuxer with indexed video/audio sample tables or descriptive error.
    pub fn parse<LabelValue>(bytes: LabelValue) -> Result<Self, String>
    where
        LabelValue: Into<Arc<[u8]>>,
    {
        let shared_bytes: Arc<[u8]> = bytes.into();
        let raw: &[u8] = shared_bytes.as_ref();
        if raw.is_empty() {
            return Err(VIDEO_ERR_MP4_EMPTY.to_string());
        }
        let mut major_brand: String = VIDEO_DEFAULT_BRAND_STR.to_string();
        let mut compatible_brands: Vec<String> = Vec::new();
        let mut movie_timescale: u32 = 1_000;
        let mut movie_duration_us: u64 = 0;
        let mut video_track: Option<Mp4TrackInfo> = None;
        let mut audio_track: Option<Mp4TrackInfo> = None;
        let mut found_moov: bool = false;
        let mut cursor: usize = 0;
        while cursor < raw.len() {
            let (box_type, payload_start, box_end): ([u8; 4], usize, usize) =
                Self::read_box_header(raw, cursor, raw.len())?;
            if box_type == MP4_BOX_FTYP {
                Self::parse_ftyp(
                    &raw[payload_start..box_end],
                    &mut major_brand,
                    &mut compatible_brands,
                );
            } else if box_type == MP4_BOX_MOOV {
                found_moov = true;
                Self::parse_moov(
                    raw,
                    payload_start,
                    box_end,
                    &mut movie_timescale,
                    &mut movie_duration_us,
                    &mut video_track,
                    &mut audio_track,
                )?;
            }
            cursor = box_end;
        }
        if !found_moov {
            return Err(VIDEO_ERR_MP4_NO_MOOV.to_string());
        }
        let resolved_video: Mp4TrackInfo =
            video_track.ok_or_else(|| VIDEO_ERR_MP4_NO_VIDEO_TRACK.to_string())?;
        for sample in resolved_video.get_samples().iter() {
            let end_offset: u64 = sample
                .get_byte_offset()
                .saturating_add(sample.get_byte_size() as u64);
            if end_offset > (raw.len() as u64) {
                return Err(VIDEO_ERR_MP4_SAMPLE_BOUNDS.to_string());
            }
        }
        if movie_duration_us == 0 {
            movie_duration_us = resolved_video.get_duration_us();
        }
        Ok(Self {
            bytes: shared_bytes,
            major_brand,
            compatible_brands,
            movie_timescale,
            movie_duration_us,
            video_track: resolved_video,
            audio_track,
        })
    }

    /// Returns a borrowed slice over the backing MP4 container bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Backing MP4 byte slice.
    #[must_use]
    pub fn get_bytes(&self) -> &[u8] {
        self.bytes.as_ref()
    }

    /// Returns a borrowed reference to the shared `Arc<[u8]>` backing MP4 container bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    ///
    /// # Returns
    ///
    /// - `&Arc<[u8]>` - Shared atomic container byte storage.
    #[must_use]
    pub fn bytes_arc(&self) -> &Arc<[u8]> {
        let Self { bytes, .. } = self;
        bytes
    }

    /// Returns the optional parsed audio track descriptor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Mp4TrackInfo>` - Audio track reference when present.
    #[must_use]
    pub fn audio_track(&self) -> Option<&Mp4TrackInfo> {
        let Self { audio_track, .. } = self;
        audio_track.as_ref()
    }

    /// Returns the total number of indexed video samples in decode order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of video samples.
    #[must_use]
    pub fn video_sample_count(&self) -> usize {
        self.get_video_track().get_samples().len()
    }

    /// Builds a `VideoDecoderConfig` describing the primary video track's codec, resolution, and color/HDR metadata.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    ///
    /// # Returns
    ///
    /// - `VideoDecoderConfig` - Decoder configuration descriptor.
    #[must_use]
    pub fn video_decoder_config(&self) -> VideoDecoderConfig {
        let track: &Mp4TrackInfo = self.get_video_track();
        VideoDecoderConfig::new(
            track.get_video_codec(),
            track.get_width(),
            track.get_height(),
            track.get_color_info(),
        )
    }

    /// Borrows the sample metadata and zero-copy encoded byte slice for `sample_index`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    /// - `usize` - Zero-based decode-order video sample index.
    ///
    /// # Returns
    ///
    /// - `Option<(&Mp4Sample, &[u8])>` - Sample metadata and borrowed byte slice if in bounds.
    #[must_use]
    pub fn read_video_sample_slice(&self, sample_index: usize) -> Option<(&Mp4Sample, &[u8])> {
        let sample: &Mp4Sample = self.get_video_track().get_samples().get(sample_index)?;
        let start: usize = usize::try_from(sample.get_byte_offset()).ok()?;
        let len: usize = sample.get_byte_size() as usize;
        let end: usize = start.checked_add(len)?;
        let slice: &[u8] = self.get_bytes().get(start..end)?;
        Some((sample, slice))
    }

    /// Reads a zero-copy `EncodedVideoPacket` referencing `sample_index`'s byte range inside the shared MP4 buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    /// - `usize` - Zero-based decode-order video sample index.
    /// - `u64` - Active seek generation tag.
    ///
    /// # Returns
    ///
    /// - `Option<EncodedVideoPacket>` - Zero-copy packet view or `None` if `sample_index` is out of range.
    #[must_use]
    pub fn read_video_packet(
        &self,
        sample_index: usize,
        generation: u64,
    ) -> Option<EncodedVideoPacket> {
        let sample: &Mp4Sample = self.get_video_track().get_samples().get(sample_index)?;
        let start: usize = usize::try_from(sample.get_byte_offset()).ok()?;
        let len: usize = sample.get_byte_size() as usize;
        let end: usize = start.checked_add(len)?;
        if end > self.get_bytes().len() {
            return None;
        }
        Some(EncodedVideoPacket::from_shared_range(
            sample,
            generation,
            Arc::clone(self.bytes_arc()),
            start,
            end,
        ))
    }

    /// Finds the decode-order index of the closest preceding keyframe whose `pts_us <= target_pts_us`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Demuxer reference.
    /// - `i64` - Target presentation timestamp in microseconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Decode-order keyframe index (`0` if target precedes all keyframes).
    #[must_use]
    pub fn seek_keyframe_index(&self, target_pts_us: i64) -> usize {
        let samples: &[Mp4Sample] = self.get_video_track().get_samples().as_slice();
        let mut best_keyframe: usize = 0;
        let mut best_pts: i64 = i64::MIN;
        for sample in samples.iter() {
            if sample.get_is_keyframe()
                && sample.get_pts_us() <= target_pts_us
                && sample.get_pts_us() >= best_pts
            {
                best_pts = sample.get_pts_us();
                best_keyframe = sample.get_index();
            }
        }
        best_keyframe
    }

    /// Reads an ISOBMFF box header supporting 32-bit sizes, 64-bit extended sizes (`size == 1`), and to-EOF (`size == 0`).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Container byte slice.
    /// - `usize` - Starting byte offset.
    /// - `usize` - Exclusive upper bound within container.
    ///
    /// # Returns
    ///
    /// - `Result<([u8; 4], usize, usize), String>` - `(box_type, payload_start, box_end)` tuple.
    fn read_box_header(
        bytes: &[u8],
        start: usize,
        limit: usize,
    ) -> Result<([u8; 4], usize, usize), String> {
        if start.saturating_add(8) > limit {
            return Err(VIDEO_ERR_MP4_TRUNCATED_BOX.to_string());
        }
        let size32: u32 = u32::from_be_bytes([
            bytes[start],
            bytes[start + 1],
            bytes[start + 2],
            bytes[start + 3],
        ]);
        let box_type: [u8; 4] = [
            bytes[start + 4],
            bytes[start + 5],
            bytes[start + 6],
            bytes[start + 7],
        ];
        if size32 == 0 {
            return Ok((box_type, start + 8, limit));
        }
        if size32 == 1 {
            if start.saturating_add(16) > limit {
                return Err(VIDEO_ERR_MP4_TRUNCATED_BOX.to_string());
            }
            let size64: u64 = u64::from_be_bytes([
                bytes[start + 8],
                bytes[start + 9],
                bytes[start + 10],
                bytes[start + 11],
                bytes[start + 12],
                bytes[start + 13],
                bytes[start + 14],
                bytes[start + 15],
            ]);
            let total: usize =
                usize::try_from(size64).map_err(|_| VIDEO_ERR_MP4_TRUNCATED_BOX.to_string())?;
            if total < 16 || start.saturating_add(total) > limit {
                return Err(VIDEO_ERR_MP4_TRUNCATED_BOX.to_string());
            }
            return Ok((box_type, start + 16, start + total));
        }
        let total: usize = size32 as usize;
        if total < 8 || start.saturating_add(total) > limit {
            return Err(VIDEO_ERR_MP4_TRUNCATED_BOX.to_string());
        }
        Ok((box_type, start + 8, start + total))
    }

    /// Parses an `ftyp` payload into major brand and compatible brand strings.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `ftyp` payload bytes.
    /// - `&mut String` - Destination major brand string.
    /// - `&mut Vec<String>` - Destination compatible brands list.
    fn parse_ftyp(payload: &[u8], major_brand: &mut String, compatible_brands: &mut Vec<String>) {
        if payload.len() >= 4 {
            *major_brand = Self::fourcc_to_string(&payload[0..4]);
        }
        let mut offset: usize = 8;
        while offset.saturating_add(4) <= payload.len() {
            compatible_brands.push(Self::fourcc_to_string(&payload[offset..offset + 4]));
            offset += 4;
        }
    }

    /// Converts a 4-byte FourCC slice into an ASCII string.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - 4-byte FourCC slice.
    ///
    /// # Returns
    ///
    /// - `String` - UTF-8 FourCC label.
    fn fourcc_to_string(slice: &[u8]) -> String {
        from_utf8(slice)
            .map(|text_value: &str| text_value.to_string())
            .unwrap_or_else(|_| VIDEO_DEFAULT_BRAND_STR.to_string())
    }

    /// Parses a `moov` container box extracting `mvhd` and all child `trak` boxes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full container bytes.
    /// - `usize` - Payload start offset.
    /// - `usize` - Payload exclusive end offset.
    /// - `&mut u32` - Movie timescale output.
    /// - `&mut u64` - Movie duration in microseconds output.
    /// - `&mut Option<Mp4TrackInfo>` - Primary video track output.
    /// - `&mut Option<Mp4TrackInfo>` - Primary audio track output.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or parse error.
    fn parse_moov(
        bytes: &[u8],
        start: usize,
        end: usize,
        movie_timescale: &mut u32,
        movie_duration_us: &mut u64,
        video_track: &mut Option<Mp4TrackInfo>,
        audio_track: &mut Option<Mp4TrackInfo>,
    ) -> Result<(), String> {
        let mut cursor: usize = start;
        while cursor < end {
            let (box_type, payload_start, box_end): ([u8; 4], usize, usize) =
                Self::read_box_header(bytes, cursor, end)?;
            if box_type == MP4_BOX_MVHD {
                Self::parse_mvhd(
                    &bytes[payload_start..box_end],
                    movie_timescale,
                    movie_duration_us,
                );
            } else if box_type == MP4_BOX_TRAK
                && let Some(track) = Self::parse_trak(bytes, payload_start, box_end)?
            {
                if track.get_is_video() && video_track.is_none() {
                    *video_track = Some(track);
                } else if !track.get_is_video() && audio_track.is_none() {
                    *audio_track = Some(track);
                }
            }
            cursor = box_end;
        }
        Ok(())
    }

    /// Parses a version 0 or version 1 `mvhd` box for movie timescale and duration.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `mvhd` payload bytes.
    /// - `&mut u32` - Destination movie timescale.
    /// - `&mut u64` - Destination movie duration in microseconds.
    fn parse_mvhd(payload: &[u8], timescale_out: &mut u32, duration_us_out: &mut u64) {
        if payload.len() < 4 {
            return;
        }
        let version: u8 = payload[0];
        if version == 0 && payload.len() >= 20 {
            let scale: u32 =
                u32::from_be_bytes([payload[12], payload[13], payload[14], payload[15]]);
            let dur: u32 = u32::from_be_bytes([payload[16], payload[17], payload[18], payload[19]]);
            if scale > 0 {
                *timescale_out = scale;
                *duration_us_out = Self::ticks_to_us(dur as u64, scale);
            }
        } else if version == 1 && payload.len() >= 32 {
            let scale: u32 =
                u32::from_be_bytes([payload[20], payload[21], payload[22], payload[23]]);
            let dur: u64 = u64::from_be_bytes([
                payload[24],
                payload[25],
                payload[26],
                payload[27],
                payload[28],
                payload[29],
                payload[30],
                payload[31],
            ]);
            if scale > 0 {
                *timescale_out = scale;
                *duration_us_out = Self::ticks_to_us(dur, scale);
            }
        }
    }

    /// Parses a `trak` container box (`tkhd` + `mdia`) into an `Mp4TrackInfo` when `vide` or `soun`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full container bytes.
    /// - `usize` - Payload start offset.
    /// - `usize` - Payload exclusive end offset.
    ///
    /// # Returns
    ///
    /// - `Result<Option<Mp4TrackInfo>, String>` - Parsed track info or `None` for non-media tracks.
    fn parse_trak(bytes: &[u8], start: usize, end: usize) -> Result<Option<Mp4TrackInfo>, String> {
        let mut track: Mp4TrackInfo = Mp4TrackInfo::default();
        let mut handler_tag: [u8; 4] = [0; 4];
        let mut raw_stbl: Mp4SampleTableRaw = Mp4SampleTableRaw::default();
        let mut cursor: usize = start;
        while cursor < end {
            let (box_type, payload_start, box_end): ([u8; 4], usize, usize) =
                Self::read_box_header(bytes, cursor, end)?;
            if box_type == MP4_BOX_TKHD {
                Self::parse_tkhd(&bytes[payload_start..box_end], &mut track);
            } else if box_type == MP4_BOX_MDIA {
                Self::parse_mdia(
                    bytes,
                    payload_start,
                    box_end,
                    &mut track,
                    &mut handler_tag,
                    &mut raw_stbl,
                )?;
            }
            cursor = box_end;
        }
        if handler_tag != MP4_HANDLER_VIDE && handler_tag != MP4_HANDLER_SOUN {
            return Ok(None);
        }
        track.set_is_video(handler_tag == MP4_HANDLER_VIDE);
        let timescale: u32 = track.get_timescale().max(1);
        let samples: Vec<Mp4Sample> = Self::build_samples(&raw_stbl, timescale);
        if track.get_duration_us() == 0 && !samples.is_empty() {
            let mut max_end_us: u64 = 0;
            for sample in samples.iter() {
                let start_pos: u64 = sample.get_pts_us().max(0) as u64;
                let end_pos: u64 = start_pos.saturating_add(sample.get_duration_us());
                if end_pos > max_end_us {
                    max_end_us = end_pos;
                }
            }
            track.set_duration_us(max_end_us);
        }
        track.set_samples(samples);
        Ok(Some(track))
    }

    /// Parses a `tkhd` box for `track_id` and 16.16 display width/height.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `tkhd` payload bytes.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    fn parse_tkhd(payload: &[u8], track: &mut Mp4TrackInfo) {
        if payload.len() < 4 {
            return;
        }
        let version: u8 = payload[0];
        if version == 0 && payload.len() >= 84 {
            let id: u32 = u32::from_be_bytes([payload[12], payload[13], payload[14], payload[15]]);
            let width_fixed: u32 =
                u32::from_be_bytes([payload[76], payload[77], payload[78], payload[79]]);
            let height_fixed: u32 =
                u32::from_be_bytes([payload[80], payload[81], payload[82], payload[83]]);
            track.set_track_id(id);
            if track.get_width() == 0 {
                track.set_width(width_fixed >> 16);
            }
            if track.get_height() == 0 {
                track.set_height(height_fixed >> 16);
            }
        } else if version == 1 && payload.len() >= 96 {
            let id: u32 = u32::from_be_bytes([payload[20], payload[21], payload[22], payload[23]]);
            let width_fixed: u32 =
                u32::from_be_bytes([payload[88], payload[89], payload[90], payload[91]]);
            let height_fixed: u32 =
                u32::from_be_bytes([payload[92], payload[93], payload[94], payload[95]]);
            track.set_track_id(id);
            if track.get_width() == 0 {
                track.set_width(width_fixed >> 16);
            }
            if track.get_height() == 0 {
                track.set_height(height_fixed >> 16);
            }
        }
    }

    /// Parses an `mdia` container box (`mdhd`, `hdlr`, `minf`).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full container bytes.
    /// - `usize` - Payload start offset.
    /// - `usize` - Payload exclusive end offset.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    /// - `&mut [u8; 4]` - Destination handler type tag (`vide` / `soun`).
    /// - `&mut Mp4SampleTableRaw` - Destination sample table accumulator.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or parse error.
    fn parse_mdia(
        bytes: &[u8],
        start: usize,
        end: usize,
        track: &mut Mp4TrackInfo,
        handler_tag: &mut [u8; 4],
        raw_stbl: &mut Mp4SampleTableRaw,
    ) -> Result<(), String> {
        let mut cursor: usize = start;
        while cursor < end {
            let (box_type, payload_start, box_end): ([u8; 4], usize, usize) =
                Self::read_box_header(bytes, cursor, end)?;
            if box_type == MP4_BOX_MDHD {
                Self::parse_mdhd(&bytes[payload_start..box_end], track);
            } else if box_type == MP4_BOX_HDLR {
                let payload: &[u8] = &bytes[payload_start..box_end];
                if payload.len() >= 12 {
                    *handler_tag = [payload[8], payload[9], payload[10], payload[11]];
                }
            } else if box_type == MP4_BOX_MINF {
                Self::parse_minf(bytes, payload_start, box_end, track, raw_stbl)?;
            }
            cursor = box_end;
        }
        Ok(())
    }

    /// Parses an `mdhd` box for media timescale and track duration.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `mdhd` payload bytes.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    fn parse_mdhd(payload: &[u8], track: &mut Mp4TrackInfo) {
        if payload.len() < 4 {
            return;
        }
        let version: u8 = payload[0];
        if version == 0 && payload.len() >= 20 {
            let scale: u32 =
                u32::from_be_bytes([payload[12], payload[13], payload[14], payload[15]]);
            let dur: u32 = u32::from_be_bytes([payload[16], payload[17], payload[18], payload[19]]);
            if scale > 0 {
                track.set_timescale(scale);
                track.set_duration_us(Self::ticks_to_us(dur as u64, scale));
            }
        } else if version == 1 && payload.len() >= 32 {
            let scale: u32 =
                u32::from_be_bytes([payload[20], payload[21], payload[22], payload[23]]);
            let dur: u64 = u64::from_be_bytes([
                payload[24],
                payload[25],
                payload[26],
                payload[27],
                payload[28],
                payload[29],
                payload[30],
                payload[31],
            ]);
            if scale > 0 {
                track.set_timescale(scale);
                track.set_duration_us(Self::ticks_to_us(dur, scale));
            }
        }
    }

    /// Parses a `minf` box to locate and decode its `stbl` sample table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full container bytes.
    /// - `usize` - Payload start offset.
    /// - `usize` - Payload exclusive end offset.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    /// - `&mut Mp4SampleTableRaw` - Destination sample table accumulator.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or parse error.
    fn parse_minf(
        bytes: &[u8],
        start: usize,
        end: usize,
        track: &mut Mp4TrackInfo,
        raw_stbl: &mut Mp4SampleTableRaw,
    ) -> Result<(), String> {
        let mut cursor: usize = start;
        while cursor < end {
            let (box_type, payload_start, box_end): ([u8; 4], usize, usize) =
                Self::read_box_header(bytes, cursor, end)?;
            if box_type == MP4_BOX_STBL {
                Self::parse_stbl(bytes, payload_start, box_end, track, raw_stbl)?;
            }
            cursor = box_end;
        }
        Ok(())
    }

    /// Parses an `stbl` box (`stsd`, `stts`, `ctts`, `stss`, `stsc`, `stsz`, `stco`, `co64`).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full container bytes.
    /// - `usize` - Payload start offset.
    /// - `usize` - Payload exclusive end offset.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    /// - `&mut Mp4SampleTableRaw` - Destination sample table accumulator.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or parse error.
    fn parse_stbl(
        bytes: &[u8],
        start: usize,
        end: usize,
        track: &mut Mp4TrackInfo,
        raw_stbl: &mut Mp4SampleTableRaw,
    ) -> Result<(), String> {
        let mut cursor: usize = start;
        while cursor < end {
            let (box_type, payload_start, box_end): ([u8; 4], usize, usize) =
                Self::read_box_header(bytes, cursor, end)?;
            let payload: &[u8] = &bytes[payload_start..box_end];
            if box_type == MP4_BOX_STSD {
                Self::parse_stsd(bytes, payload_start, box_end, track)?;
            } else if box_type == MP4_BOX_STTS {
                Self::parse_stts(payload, raw_stbl);
            } else if box_type == MP4_BOX_CTTS {
                Self::parse_ctts(payload, raw_stbl);
            } else if box_type == MP4_BOX_STSS {
                Self::parse_stss(payload, raw_stbl);
            } else if box_type == MP4_BOX_STSC {
                Self::parse_stsc(payload, raw_stbl);
            } else if box_type == MP4_BOX_STSZ {
                Self::parse_stsz(payload, raw_stbl);
            } else if box_type == MP4_BOX_STCO {
                Self::parse_stco(payload, raw_stbl);
            } else if box_type == MP4_BOX_CO64 {
                Self::parse_co64(payload, raw_stbl);
            }
            cursor = box_end;
        }
        Ok(())
    }

    /// Parses an `stsd` sample description box including visual codec FourCC, coded dimensions, audio config, and nested `colr` `nclx` box.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full container bytes.
    /// - `usize` - Payload start offset.
    /// - `usize` - Payload exclusive end offset.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or parse error.
    fn parse_stsd(
        bytes: &[u8],
        start: usize,
        end: usize,
        track: &mut Mp4TrackInfo,
    ) -> Result<(), String> {
        if start.saturating_add(8) > end {
            return Ok(());
        }
        let entry_count: u32 = u32::from_be_bytes([
            bytes[start + 4],
            bytes[start + 5],
            bytes[start + 6],
            bytes[start + 7],
        ]);
        if entry_count == 0 {
            return Ok(());
        }
        let entry_start: usize = start + 8;
        let (codec_tag, entry_payload_start, entry_end): ([u8; 4], usize, usize) =
            Self::read_box_header(bytes, entry_start, end)?;
        track.set_codec_fourcc(Self::fourcc_to_string(&codec_tag));
        let entry_payload: &[u8] = &bytes[entry_payload_start..entry_end];
        if codec_tag == MP4_CODEC_AVC1 || codec_tag == MP4_CODEC_AVC3 {
            track.set_video_codec(VideoCodec::H264);
        } else if codec_tag == MP4_CODEC_HVC1 || codec_tag == MP4_CODEC_HEV1 {
            track.set_video_codec(VideoCodec::H265);
        } else if codec_tag == MP4_CODEC_VP09 {
            track.set_video_codec(VideoCodec::Vp9);
        } else if codec_tag == MP4_CODEC_AV01 {
            track.set_video_codec(VideoCodec::Av1);
        } else if codec_tag == MP4_CODEC_RAWV || codec_tag == MP4_CODEC_RGBA {
            track.set_video_codec(VideoCodec::RawFrames);
        } else if codec_tag == MP4_CODEC_MP4A {
            track.set_audio_codec(AudioCodec::Aac);
        } else if codec_tag == MP4_CODEC_OPUS {
            track.set_audio_codec(AudioCodec::Opus);
        }
        let is_audio_codec: bool = codec_tag == MP4_CODEC_MP4A || codec_tag == MP4_CODEC_OPUS;
        if is_audio_codec {
            if entry_payload.len() >= 28 {
                let channels: u16 = u16::from_be_bytes([entry_payload[16], entry_payload[17]]);
                let sr_fixed: u32 = u32::from_be_bytes([
                    entry_payload[24],
                    entry_payload[25],
                    entry_payload[26],
                    entry_payload[27],
                ]);
                track.set_channels(channels);
                track.set_sample_rate_hz(sr_fixed >> 16);
            }
            return Ok(());
        }
        if entry_payload.len() >= 28 {
            let coded_w: u16 = u16::from_be_bytes([entry_payload[24], entry_payload[25]]);
            let coded_h: u16 = u16::from_be_bytes([entry_payload[26], entry_payload[27]]);
            if coded_w > 0 {
                track.set_width(coded_w as u32);
            }
            if coded_h > 0 {
                track.set_height(coded_h as u32);
            }
        }
        let mut child_cursor: usize = entry_payload_start.saturating_add(78);
        while child_cursor.saturating_add(8) <= entry_end {
            let Ok((child_type, child_start, child_end)) =
                Self::read_box_header(bytes, child_cursor, entry_end)
            else {
                break;
            };
            if child_type == MP4_BOX_COLR {
                Self::parse_colr(&bytes[child_start..child_end], track);
            }
            child_cursor = child_end;
        }
        Ok(())
    }

    /// Parses a nested `colr` box supporting `nclx` CICP primaries, transfer, matrix, and full-range flag.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `colr` payload bytes.
    /// - `&mut Mp4TrackInfo` - Destination track metadata.
    fn parse_colr(payload: &[u8], track: &mut Mp4TrackInfo) {
        if payload.len() >= 11 && payload[0..4] == MP4_BOX_NCLX {
            let primaries: u16 = u16::from_be_bytes([payload[4], payload[5]]);
            let transfer: u16 = u16::from_be_bytes([payload[6], payload[7]]);
            let matrix: u16 = u16::from_be_bytes([payload[8], payload[9]]);
            let full_range: bool = (payload[10] & 0x80) != 0;
            track.set_color_info(VideoColorInfo::from_nclx(
                primaries, transfer, matrix, full_range,
            ));
        }
    }

    /// Parses an `stts` decoding time-to-sample table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `stts` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_stts(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 8 {
            return;
        }
        let count: usize =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        let max_entries: usize = (payload.len() - 8) / 8;
        let entries: usize = count.min(max_entries);
        for item_index in 0..entries {
            let off: usize = 8 + item_index * 8;
            let sample_count: u32 = u32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]);
            let sample_delta: u32 = u32::from_be_bytes([
                payload[off + 4],
                payload[off + 5],
                payload[off + 6],
                payload[off + 7],
            ]);
            raw_stbl.get_mut_stts().push((sample_count, sample_delta));
        }
    }

    /// Parses a `ctts` composition time-to-sample table (version 0 unsigned and version 1 signed).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `ctts` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_ctts(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 8 {
            return;
        }
        let version: u8 = payload[0];
        let count: usize =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        let max_entries: usize = (payload.len() - 8) / 8;
        let entries: usize = count.min(max_entries);
        for item_index in 0..entries {
            let off: usize = 8 + item_index * 8;
            let sample_count: u32 = u32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]);
            let offset_ticks: i32 = if version == 1 {
                i32::from_be_bytes([
                    payload[off + 4],
                    payload[off + 5],
                    payload[off + 6],
                    payload[off + 7],
                ])
            } else {
                u32::from_be_bytes([
                    payload[off + 4],
                    payload[off + 5],
                    payload[off + 6],
                    payload[off + 7],
                ]) as i32
            };
            raw_stbl.get_mut_ctts().push((sample_count, offset_ticks));
        }
    }

    /// Parses an `stss` sync keyframe sample index table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `stss` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_stss(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 8 {
            return;
        }
        let count: usize =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        let max_entries: usize = (payload.len() - 8) / 4;
        let entries: usize = count.min(max_entries);
        for item_index in 0..entries {
            let off: usize = 8 + item_index * 4;
            let sample_num: u32 = u32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]);
            raw_stbl.get_mut_stss().push(sample_num);
        }
    }

    /// Parses an `stsc` sample-to-chunk mapping table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `stsc` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_stsc(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 8 {
            return;
        }
        let count: usize =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        let max_entries: usize = (payload.len() - 8) / 12;
        let entries: usize = count.min(max_entries);
        for item_index in 0..entries {
            let off: usize = 8 + item_index * 12;
            let first_chunk: u32 = u32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]);
            let samples_per_chunk: u32 = u32::from_be_bytes([
                payload[off + 4],
                payload[off + 5],
                payload[off + 6],
                payload[off + 7],
            ]);
            raw_stbl
                .get_mut_stsc()
                .push((first_chunk, samples_per_chunk));
        }
    }

    /// Parses an `stsz` sample size table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `stsz` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_stsz(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 12 {
            return;
        }
        let default_size: u32 =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
        let sample_count: u32 =
            u32::from_be_bytes([payload[8], payload[9], payload[10], payload[11]]);
        raw_stbl.set_default_sample_size(default_size);
        raw_stbl.set_sample_count(sample_count);
        if default_size == 0 {
            let max_entries: usize = (payload.len() - 12) / 4;
            let entries: usize = (sample_count as usize).min(max_entries);
            for item_index in 0..entries {
                let off: usize = 12 + item_index * 4;
                let size: u32 = u32::from_be_bytes([
                    payload[off],
                    payload[off + 1],
                    payload[off + 2],
                    payload[off + 3],
                ]);
                raw_stbl.get_mut_sample_sizes().push(size);
            }
        }
    }

    /// Parses a 32-bit `stco` chunk offset table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `stco` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_stco(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 8 {
            return;
        }
        let count: usize =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        let max_entries: usize = (payload.len() - 8) / 4;
        let entries: usize = count.min(max_entries);
        for item_index in 0..entries {
            let off: usize = 8 + item_index * 4;
            let chunk_off: u32 = u32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]);
            raw_stbl.get_mut_chunk_offsets().push(chunk_off as u64);
        }
    }

    /// Parses a 64-bit `co64` chunk offset table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - `co64` payload bytes.
    /// - `&mut Mp4SampleTableRaw` - Destination raw sample table.
    fn parse_co64(payload: &[u8], raw_stbl: &mut Mp4SampleTableRaw) {
        if payload.len() < 8 {
            return;
        }
        let count: usize =
            u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        let max_entries: usize = (payload.len() - 8) / 8;
        let entries: usize = count.min(max_entries);
        for item_index in 0..entries {
            let off: usize = 8 + item_index * 8;
            let chunk_off: u64 = u64::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
                payload[off + 4],
                payload[off + 5],
                payload[off + 6],
                payload[off + 7],
            ]);
            raw_stbl.get_mut_chunk_offsets().push(chunk_off);
        }
    }

    /// Expands parsed `stts`/`ctts`/`stss`/`stsc`/`stsz`/`stco` tables into flat indexed `Mp4Sample` records.
    ///
    /// # Arguments
    ///
    /// - `&Mp4SampleTableRaw` - Raw parsed sample table arrays.
    /// - `u32` - Track media timescale in ticks per second.
    ///
    /// # Returns
    ///
    /// - `Vec<Mp4Sample>` - Ordered decode-order sample list.
    fn build_samples(raw: &Mp4SampleTableRaw, timescale: u32) -> Vec<Mp4Sample> {
        let total_samples: usize = raw.get_sample_count() as usize;
        if total_samples == 0 || raw.get_chunk_offsets().is_empty() {
            return Vec::new();
        }
        let mut durations: Vec<u32> = Vec::with_capacity(total_samples);
        for (run_count, delta) in raw.get_stts().iter().copied() {
            let take_count: usize =
                (run_count as usize).min(total_samples.saturating_sub(durations.len()));
            for _ in 0..take_count {
                durations.push(delta);
            }
            if durations.len() >= total_samples {
                break;
            }
        }
        let mut cto_ticks: Vec<i32> = Vec::with_capacity(total_samples);
        for (run_count, offset) in raw.get_ctts().iter().copied() {
            let take_count: usize =
                (run_count as usize).min(total_samples.saturating_sub(cto_ticks.len()));
            for _ in 0..take_count {
                cto_ticks.push(offset);
            }
            if cto_ticks.len() >= total_samples {
                break;
            }
        }
        let keyframe_set: HashSet<u32> = raw.get_stss().iter().copied().collect();
        let all_keyframes: bool = keyframe_set.is_empty();
        let chunk_offsets: &[u64] = raw.get_chunk_offsets().as_slice();
        let stsc: &[(u32, u32)] = raw.get_stsc().as_slice();
        let mut sample_offsets: Vec<u64> = Vec::with_capacity(total_samples);
        let mut sample_sizes: Vec<u32> = Vec::with_capacity(total_samples);
        let mut sample_cursor: usize = 0;
        let mut stsc_idx: usize = 0;
        for (chunk_zero_idx, chunk_base_offset) in chunk_offsets.iter().copied().enumerate() {
            let chunk_one_based: u32 = (chunk_zero_idx + 1) as u32;
            while stsc_idx + 1 < stsc.len() && stsc[stsc_idx + 1].0 <= chunk_one_based {
                stsc_idx += 1;
            }
            let spc: usize = stsc
                .get(stsc_idx)
                .map(|event_ref: &(u32, u32)| event_ref.1 as usize)
                .unwrap_or(1);
            let mut offset_in_chunk: u64 = chunk_base_offset;
            for _ in 0..spc {
                if sample_cursor >= total_samples {
                    break;
                }
                let size: u32 = if raw.get_default_sample_size() > 0 {
                    raw.get_default_sample_size()
                } else {
                    raw.get_sample_sizes()
                        .get(sample_cursor)
                        .copied()
                        .unwrap_or(0)
                };
                sample_offsets.push(offset_in_chunk);
                sample_sizes.push(size);
                offset_in_chunk = offset_in_chunk.saturating_add(size as u64);
                sample_cursor += 1;
            }
            if sample_cursor >= total_samples {
                break;
            }
        }
        let mut out: Vec<Mp4Sample> = Vec::with_capacity(sample_offsets.len());
        let mut dts_ticks: i64 = 0;
        for idx in 0..sample_offsets.len() {
            let dur_ticks: u32 = durations.get(idx).copied().unwrap_or(1);
            let cto: i64 = cto_ticks.get(idx).copied().unwrap_or(0) as i64;
            let dts_us: i64 = Self::signed_ticks_to_us(dts_ticks, timescale);
            let pts_us: i64 = Self::signed_ticks_to_us(dts_ticks.saturating_add(cto), timescale);
            let duration_us: u64 = Self::ticks_to_us(dur_ticks as u64, timescale);
            let one_based: u32 = (idx + 1) as u32;
            let is_keyframe: bool = all_keyframes || keyframe_set.contains(&one_based);
            out.push(Mp4Sample::new(
                idx,
                dts_us,
                pts_us,
                duration_us,
                sample_offsets[idx],
                sample_sizes[idx],
                is_keyframe,
            ));
            dts_ticks = dts_ticks.saturating_add(dur_ticks as i64);
        }
        out
    }

    /// Converts unsigned timescale ticks to microseconds with `u128` overflow protection.
    ///
    /// # Arguments
    ///
    /// - `u64` - Duration in media timescale ticks.
    /// - `u32` - Media timescale in ticks per second.
    ///
    /// # Returns
    ///
    /// - `u64` - Converted duration in microseconds.
    #[must_use]
    fn ticks_to_us(ticks: u64, timescale: u32) -> u64 {
        let scale: u128 = (timescale.max(1)) as u128;
        (((ticks as u128) * (VIDEO_MICROS_PER_SEC as u128)) / scale) as u64
    }

    /// Converts signed timescale ticks to signed microseconds.
    ///
    /// # Arguments
    ///
    /// - `i64` - Signed timestamp in media timescale ticks.
    /// - `u32` - Media timescale in ticks per second.
    ///
    /// # Returns
    ///
    /// - `i64` - Converted signed timestamp in microseconds.
    #[must_use]
    fn signed_ticks_to_us(ticks: i64, timescale: u32) -> i64 {
        let scale: i128 = (timescale.max(1)) as i128;
        (((ticks as i128) * (VIDEO_MICROS_PER_SEC as i128)) / scale) as i64
    }
}

/// Pure-Rust ISOBMFF MP4 container builder emitting valid `ftyp`, `moov`, and `mdat` boxes.
impl Mp4ContainerBuilder {
    /// Serializes a single-track video MP4 container with `ftyp`, `moov` (including `colr` `nclx` HDR metadata and optional `ctts`), and `mdat`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Coded frame width in pixels.
    /// - `u32` - Coded frame height in pixels.
    /// - `u32` - Media timescale in ticks per second (e.g. `90_000` or `60_000`).
    /// - `VideoCodec` - Video codec identifier mapped to ISOBMFF FourCC (`avc1`, `hvc1`, `vp09`, `av01`, `rawv`).
    /// - `VideoColorInfo` - Color primaries, transfer curve, matrix, and range encoded in `colr`/`nclx`.
    /// - `&[Mp4BuilderSample]` - Ordered decode-order video samples.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Complete spec-compliant MP4 byte stream.
    #[must_use]
    pub fn build_video_mp4(
        width: u32,
        height: u32,
        timescale: u32,
        codec: VideoCodec,
        color_info: VideoColorInfo,
        samples: &[Mp4BuilderSample],
    ) -> Vec<u8> {
        let safe_scale: u32 = timescale.max(1);
        let mut total_ticks: u32 = 0;
        let mut mdat_payload: Vec<u8> = Vec::new();
        for sample in samples.iter() {
            total_ticks = total_ticks.saturating_add(sample.get_duration_ticks());
            mdat_payload.extend_from_slice(sample.get_payload().as_slice());
        }
        let mut ftyp_payload: Vec<u8> = Vec::with_capacity(16);
        ftyp_payload.extend_from_slice(&MP4_BRAND_ISOM);
        ftyp_payload.extend_from_slice(&512_u32.to_be_bytes());
        ftyp_payload.extend_from_slice(&MP4_BRAND_ISOM);
        ftyp_payload.extend_from_slice(&MP4_BRAND_MP42);
        let ftyp_box: Vec<u8> = Self::wrap_box(MP4_BOX_FTYP, &ftyp_payload);
        let moov_placeholder: Vec<u8> = Self::build_moov_box(
            (width, height),
            (safe_scale, total_ticks),
            codec,
            color_info,
            samples,
            0,
        );
        let mdat_data_offset: u32 = (ftyp_box.len() + moov_placeholder.len() + 8) as u32;
        let moov_box: Vec<u8> = Self::build_moov_box(
            (width, height),
            (safe_scale, total_ticks),
            codec,
            color_info,
            samples,
            mdat_data_offset,
        );
        let mdat_box: Vec<u8> = Self::wrap_box(MP4_BOX_MDAT, &mdat_payload);
        let mut out: Vec<u8> = Vec::with_capacity(ftyp_box.len() + moov_box.len() + mdat_box.len());
        out.extend_from_slice(&ftyp_box);
        out.extend_from_slice(&moov_box);
        out.extend_from_slice(&mdat_box);
        out
    }

    /// Builds a `moov` box with `mvhd` and one video `trak` referencing `mdat_data_offset`.
    ///
    /// # Arguments
    ///
    /// - `(u32, u32)` - Frame `(width, height)` in pixels.
    /// - `(u32, u32)` - `(timescale, total_ticks)` timing parameters.
    /// - `VideoCodec` - Video codec tag.
    /// - `VideoColorInfo` - Color space metadata.
    /// - `&[Mp4BuilderSample]` - Sample descriptors.
    /// - `u32` - File byte offset of the first sample inside `mdat`.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Complete `moov` box bytes.
    #[must_use]
    fn build_moov_box(
        dims: (u32, u32),
        timing: (u32, u32),
        codec: VideoCodec,
        color_info: VideoColorInfo,
        samples: &[Mp4BuilderSample],
        mdat_data_offset: u32,
    ) -> Vec<u8> {
        let (width, height): (u32, u32) = dims;
        let (timescale, total_ticks): (u32, u32) = timing;
        let mut mvhd_payload: Vec<u8> = vec![0; 100];
        mvhd_payload[12..16].copy_from_slice(&timescale.to_be_bytes());
        mvhd_payload[16..20].copy_from_slice(&total_ticks.to_be_bytes());
        mvhd_payload[20..24].copy_from_slice(&0x0001_0000_u32.to_be_bytes());
        mvhd_payload[24..26].copy_from_slice(&0x0100_u16.to_be_bytes());
        mvhd_payload[96..100].copy_from_slice(&2_u32.to_be_bytes());
        let mvhd_box: Vec<u8> = Self::wrap_box(MP4_BOX_MVHD, &mvhd_payload);
        let mut tkhd_payload: Vec<u8> = vec![0; 84];
        tkhd_payload[3] = 3;
        tkhd_payload[12..16].copy_from_slice(&1_u32.to_be_bytes());
        tkhd_payload[20..24].copy_from_slice(&total_ticks.to_be_bytes());
        tkhd_payload[76..80].copy_from_slice(&(width << 16).to_be_bytes());
        tkhd_payload[80..84].copy_from_slice(&(height << 16).to_be_bytes());
        let tkhd_box: Vec<u8> = Self::wrap_box(MP4_BOX_TKHD, &tkhd_payload);
        let mut mdhd_payload: Vec<u8> = vec![0; 24];
        mdhd_payload[12..16].copy_from_slice(&timescale.to_be_bytes());
        mdhd_payload[16..20].copy_from_slice(&total_ticks.to_be_bytes());
        let mdhd_box: Vec<u8> = Self::wrap_box(MP4_BOX_MDHD, &mdhd_payload);
        let mut hdlr_payload: Vec<u8> = vec![0; 25];
        hdlr_payload[8..12].copy_from_slice(&MP4_HANDLER_VIDE);
        let hdlr_box: Vec<u8> = Self::wrap_box(MP4_BOX_HDLR, &hdlr_payload);
        let stbl_box: Vec<u8> =
            Self::build_stbl_box(width, height, codec, color_info, samples, mdat_data_offset);
        let minf_box: Vec<u8> = Self::wrap_box(MP4_BOX_MINF, &stbl_box);
        let mut mdia_payload: Vec<u8> = Vec::new();
        mdia_payload.extend_from_slice(&mdhd_box);
        mdia_payload.extend_from_slice(&hdlr_box);
        mdia_payload.extend_from_slice(&minf_box);
        let mdia_box: Vec<u8> = Self::wrap_box(MP4_BOX_MDIA, &mdia_payload);
        let mut trak_payload: Vec<u8> = Vec::new();
        trak_payload.extend_from_slice(&tkhd_box);
        trak_payload.extend_from_slice(&mdia_box);
        let trak_box: Vec<u8> = Self::wrap_box(MP4_BOX_TRAK, &trak_payload);
        let mut moov_payload: Vec<u8> = Vec::new();
        moov_payload.extend_from_slice(&mvhd_box);
        moov_payload.extend_from_slice(&trak_box);
        Self::wrap_box(MP4_BOX_MOOV, &moov_payload)
    }

    /// Builds an `stbl` box containing `stsd` (+ `colr`), `stts`, optional `ctts`, `stss`, `stsc`, `stsz`, and `stco`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `VideoCodec` - Video codec tag.
    /// - `VideoColorInfo` - Color space metadata.
    /// - `&[Mp4BuilderSample]` - Sample descriptors.
    /// - `u32` - File byte offset of the first sample inside `mdat`.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Complete `stbl` box bytes.
    #[must_use]
    fn build_stbl_box(
        width: u32,
        height: u32,
        codec: VideoCodec,
        color_info: VideoColorInfo,
        samples: &[Mp4BuilderSample],
        mdat_data_offset: u32,
    ) -> Vec<u8> {
        let codec_tag: [u8; 4] = match codec {
            VideoCodec::H264 => MP4_CODEC_AVC1,
            VideoCodec::H265 => MP4_CODEC_HVC1,
            VideoCodec::Vp9 => MP4_CODEC_VP09,
            VideoCodec::Av1 => MP4_CODEC_AV01,
            VideoCodec::RawFrames => MP4_CODEC_RAWV,
        };
        let (p_code, t_code, m_code, full_range): (u16, u16, u16, bool) = color_info.to_nclx();
        let mut colr_payload: Vec<u8> = Vec::with_capacity(11);
        colr_payload.extend_from_slice(&MP4_BOX_NCLX);
        colr_payload.extend_from_slice(&p_code.to_be_bytes());
        colr_payload.extend_from_slice(&t_code.to_be_bytes());
        colr_payload.extend_from_slice(&m_code.to_be_bytes());
        colr_payload.push(if full_range { 0x80 } else { 0x00 });
        let colr_box: Vec<u8> = Self::wrap_box(MP4_BOX_COLR, &colr_payload);
        let mut visual_entry_payload: Vec<u8> = vec![0; 78];
        visual_entry_payload[6..8].copy_from_slice(&1_u16.to_be_bytes());
        visual_entry_payload[24..26].copy_from_slice(&(width as u16).to_be_bytes());
        visual_entry_payload[26..28].copy_from_slice(&(height as u16).to_be_bytes());
        visual_entry_payload[28..32].copy_from_slice(&0x0048_0000_u32.to_be_bytes());
        visual_entry_payload[32..36].copy_from_slice(&0x0048_0000_u32.to_be_bytes());
        visual_entry_payload[40..42].copy_from_slice(&1_u16.to_be_bytes());
        visual_entry_payload[74..76].copy_from_slice(&24_u16.to_be_bytes());
        visual_entry_payload[76..78].copy_from_slice(&0xFFFF_u16.to_be_bytes());
        visual_entry_payload.extend_from_slice(&colr_box);
        let visual_entry_box: Vec<u8> = Self::wrap_box(codec_tag, &visual_entry_payload);
        let mut stsd_payload: Vec<u8> = Vec::with_capacity(8 + visual_entry_box.len());
        stsd_payload.extend_from_slice(&0_u32.to_be_bytes());
        stsd_payload.extend_from_slice(&1_u32.to_be_bytes());
        stsd_payload.extend_from_slice(&visual_entry_box);
        let stsd_box: Vec<u8> = Self::wrap_box(MP4_BOX_STSD, &stsd_payload);
        let mut stts_payload: Vec<u8> = Vec::with_capacity(8 + samples.len() * 8);
        stts_payload.extend_from_slice(&0_u32.to_be_bytes());
        stts_payload.extend_from_slice(&(samples.len() as u32).to_be_bytes());
        for sample in samples.iter() {
            stts_payload.extend_from_slice(&1_u32.to_be_bytes());
            stts_payload.extend_from_slice(&sample.get_duration_ticks().to_be_bytes());
        }
        let stts_box: Vec<u8> = Self::wrap_box(MP4_BOX_STTS, &stts_payload);
        let has_ctts: bool = samples
            .iter()
            .any(|source_val: &Mp4BuilderSample| source_val.get_composition_offset_ticks() != 0);
        let mut stbl_payload: Vec<u8> = Vec::new();
        stbl_payload.extend_from_slice(&stsd_box);
        stbl_payload.extend_from_slice(&stts_box);
        if has_ctts {
            let mut ctts_payload: Vec<u8> = Vec::with_capacity(8 + samples.len() * 8);
            ctts_payload.extend_from_slice(&[1, 0, 0, 0]);
            ctts_payload.extend_from_slice(&(samples.len() as u32).to_be_bytes());
            for sample in samples.iter() {
                ctts_payload.extend_from_slice(&1_u32.to_be_bytes());
                ctts_payload
                    .extend_from_slice(&sample.get_composition_offset_ticks().to_be_bytes());
            }
            let ctts_box: Vec<u8> = Self::wrap_box(MP4_BOX_CTTS, &ctts_payload);
            stbl_payload.extend_from_slice(&ctts_box);
        }
        let keyframes: Vec<u32> = samples
            .iter()
            .enumerate()
            .filter_map(|(idx, scale_val): (usize, &Mp4BuilderSample)| {
                if scale_val.get_is_keyframe() {
                    Some((idx + 1) as u32)
                } else {
                    None
                }
            })
            .collect();
        if !keyframes.is_empty() {
            let mut stss_payload: Vec<u8> = Vec::with_capacity(8 + keyframes.len() * 4);
            stss_payload.extend_from_slice(&0_u32.to_be_bytes());
            stss_payload.extend_from_slice(&(keyframes.len() as u32).to_be_bytes());
            for kf in keyframes.iter().copied() {
                stss_payload.extend_from_slice(&kf.to_be_bytes());
            }
            let stss_box: Vec<u8> = Self::wrap_box(MP4_BOX_STSS, &stss_payload);
            stbl_payload.extend_from_slice(&stss_box);
        }
        let mut stsc_payload: Vec<u8> = Vec::with_capacity(20);
        stsc_payload.extend_from_slice(&0_u32.to_be_bytes());
        stsc_payload.extend_from_slice(&1_u32.to_be_bytes());
        stsc_payload.extend_from_slice(&1_u32.to_be_bytes());
        stsc_payload.extend_from_slice(&(samples.len() as u32).to_be_bytes());
        stsc_payload.extend_from_slice(&1_u32.to_be_bytes());
        let stsc_box: Vec<u8> = Self::wrap_box(MP4_BOX_STSC, &stsc_payload);
        let mut stsz_payload: Vec<u8> = Vec::with_capacity(12 + samples.len() * 4);
        stsz_payload.extend_from_slice(&0_u32.to_be_bytes());
        stsz_payload.extend_from_slice(&0_u32.to_be_bytes());
        stsz_payload.extend_from_slice(&(samples.len() as u32).to_be_bytes());
        for sample in samples.iter() {
            stsz_payload.extend_from_slice(&(sample.get_payload().len() as u32).to_be_bytes());
        }
        let stsz_box: Vec<u8> = Self::wrap_box(MP4_BOX_STSZ, &stsz_payload);
        let mut stco_payload: Vec<u8> = Vec::with_capacity(12);
        stco_payload.extend_from_slice(&0_u32.to_be_bytes());
        stco_payload.extend_from_slice(&1_u32.to_be_bytes());
        stco_payload.extend_from_slice(&mdat_data_offset.to_be_bytes());
        let stco_box: Vec<u8> = Self::wrap_box(MP4_BOX_STCO, &stco_payload);
        stbl_payload.extend_from_slice(&stsc_box);
        stbl_payload.extend_from_slice(&stsz_box);
        stbl_payload.extend_from_slice(&stco_box);
        Self::wrap_box(MP4_BOX_STBL, &stbl_payload)
    }

    /// Wraps `payload` inside a standard 32-bit ISOBMFF box header.
    ///
    /// # Arguments
    ///
    /// - `[u8; 4]` - FourCC box type.
    /// - `&[u8]` - Box payload bytes.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Framed ISOBMFF box bytes.
    #[must_use]
    fn wrap_box(box_type: [u8; 4], payload: &[u8]) -> Vec<u8> {
        let total: u32 = (payload.len() + 8) as u32;
        let mut out: Vec<u8> = Vec::with_capacity(total as usize);
        out.extend_from_slice(&total.to_be_bytes());
        out.extend_from_slice(&box_type);
        out.extend_from_slice(payload);
        out
    }
}

/// Content-based equality for `EncodedVideoPacket` comparing metadata and active byte slice.
impl PartialEq for EncodedVideoPacket {
    /// Compares packet timing, index, generation, keyframe flag, and active encoded payload slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left-hand packet.
    /// - `&Self` - Right-hand packet.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when metadata and encoded payload bytes match.
    fn eq(&self, other: &Self) -> bool {
        self.get_sample_index() == other.get_sample_index()
            && self.get_generation() == other.get_generation()
            && self.get_dts_us() == other.get_dts_us()
            && self.get_pts_us() == other.get_pts_us()
            && self.get_duration_us() == other.get_duration_us()
            && self.get_is_keyframe() == other.get_is_keyframe()
            && self.data_slice() == other.data_slice()
    }
}

/// Reflexive equality marker for `EncodedVideoPacket`.
impl Eq for EncodedVideoPacket {}

/// Zero-copy range constructors and slice accessors for `EncodedVideoPacket`.
impl EncodedVideoPacket {
    /// Creates a zero-copy packet referencing `byte_start..byte_end` inside shared `source` bytes.
    ///
    /// # Arguments
    ///
    /// - `&Mp4Sample` - Sample metadata supplying index, timestamps, duration, and keyframe flag.
    /// - `u64` - Active seek generation tag.
    /// - `Arc<[u8]>` - Shared backing container byte buffer.
    /// - `usize` - Inclusive start byte offset inside `source`.
    /// - `usize` - Exclusive end byte offset inside `source`.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-copy packet view.
    #[must_use]
    pub fn from_shared_range(
        sample: &Mp4Sample,
        generation: u64,
        source: Arc<[u8]>,
        byte_start: usize,
        byte_end: usize,
    ) -> Self {
        let clamped_end: usize = byte_end.min(source.len());
        let clamped_start: usize = byte_start.min(clamped_end);
        Self {
            sample_index: sample.get_index(),
            generation,
            dts_us: sample.get_dts_us(),
            pts_us: sample.get_pts_us(),
            duration_us: sample.get_duration_us(),
            is_keyframe: sample.get_is_keyframe(),
            source,
            byte_start: clamped_start,
            byte_end: clamped_end,
        }
    }

    /// Creates a standalone packet wrapping `data` convertible into `Arc<[u8]>`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based sample index.
    /// - `u64` - Seek/pipeline generation tag.
    /// - `(i64, i64, u64)` - Timing tuple `(dts_us, pts_us, duration_us)`.
    /// - `bool` - Whether this packet is an intra keyframe.
    /// - `LabelValue` - Encoded payload bytes convertible into `Arc<[u8]>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `EncodedVideoPacket`.
    #[must_use]
    pub fn from_bytes<LabelValue>(
        sample_index: usize,
        generation: u64,
        timing: (i64, i64, u64),
        is_keyframe: bool,
        data: LabelValue,
    ) -> Self
    where
        LabelValue: Into<Arc<[u8]>>,
    {
        let (dts_us, pts_us, duration_us): (i64, i64, u64) = timing;
        let shared: Arc<[u8]> = data.into();
        let len: usize = shared.len();
        Self {
            sample_index,
            generation,
            dts_us,
            pts_us,
            duration_us,
            is_keyframe,
            source: shared,
            byte_start: 0,
            byte_end: len,
        }
    }

    /// Returns a zero-copy borrowed slice over this packet's encoded bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Packet reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Encoded packet payload slice.
    #[must_use]
    pub fn get_data(&self) -> &[u8] {
        let start: usize = self.get_byte_start();
        let end: usize = self.get_byte_end();
        self.source.get(start..end).unwrap_or(&[])
    }

    /// Returns a zero-copy borrowed slice over this packet's encoded bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Packet reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Encoded packet payload slice.
    #[must_use]
    pub fn data_slice(&self) -> &[u8] {
        self.get_data()
    }

    /// Returns a reference to the shared backing `Arc<[u8]>` buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Packet reference.
    ///
    /// # Returns
    ///
    /// - `&Arc<[u8]>` - Shared container or standalone byte storage.
    #[must_use]
    pub fn source_arc(&self) -> &Arc<[u8]> {
        let Self { source, .. } = self;
        source
    }
}

/// Convenience accessors for inspecting `DecodedVideoFrame` GPU handles or CPU pixel buffers.
impl DecodedVideoFrame {
    /// Returns the zero-copy GPU surface handle when this frame is GPU-backed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoded frame reference.
    ///
    /// # Returns
    ///
    /// - `Option<VideoGpuSurfaceHandle>` - GPU surface handle if backed by `GpuSurface`.
    #[must_use]
    pub fn gpu_surface(&self) -> Option<VideoGpuSurfaceHandle> {
        match self.get_backing() {
            VideoFrameBacking::GpuSurface(handle) => Some(*handle),
            VideoFrameBacking::CpuPooled(_) => None,
        }
    }

    /// Returns a reference to the pooled CPU RGBA8 pixel slice when CPU-backed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoded frame reference.
    ///
    /// # Returns
    ///
    /// - `Option<&[u8]>` - RGBA8 pixel slice if backed by `CpuPooled`.
    #[must_use]
    pub fn cpu_rgba_pixels(&self) -> Option<&[u8]> {
        match self.get_backing() {
            VideoFrameBacking::CpuPooled(pooled) => Some(pooled.get_pixels().as_slice()),
            VideoFrameBacking::GpuSurface(_) => None,
        }
    }

    /// Converts a CPU-backed frame into an `ImageBuffer` copy (returns `None` for zero-copy GPU surfaces to avoid readback).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoded frame reference.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - RGBA8 image buffer copy when CPU-backed.
    #[must_use]
    pub fn to_image_buffer(&self) -> Option<ImageBuffer> {
        let pixels: &[u8] = self.cpu_rgba_pixels()?;
        Some(ImageBuffer::new(
            self.get_width(),
            self.get_height(),
            pixels,
        ))
    }
}

/// Packet encoders and YUV-to-RGB color conversion helpers for `SoftwareVideoDecoder`.
impl SoftwareVideoDecoder {
    /// Encodes an intra-coded `EVF1` RGBA8 frame packet for pure-Rust software decoding.
    ///
    /// # Arguments
    ///
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `&[u8]` - Packed RGBA8 pixel data (`width * height * 4`).
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Encoded `EVF1` intra RGBA8 packet bytes.
    #[must_use]
    pub fn encode_intra_rgba_packet(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::with_capacity(13 + rgba.len());
        out.extend_from_slice(VIDEO_SW_FRAME_MAGIC);
        out.push(VIDEO_SW_PACKET_INTRA_RGBA);
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        out.extend_from_slice(rgba);
        out
    }

    /// Encodes an intra-coded `EVF1` tri-planar YUV420P frame packet decoded using the track's `VideoColorInfo` matrix and range.
    ///
    /// # Arguments
    ///
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `&[u8]` - Y luma plane (`width * height`).
    /// - `&[u8]` - U (Cb) chroma plane (`ceil(width / 2) * ceil(height / 2)`).
    /// - `&[u8]` - V (Cr) chroma plane (`ceil(width / 2) * ceil(height / 2)`).
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Encoded `EVF1` intra YUV420P packet bytes.
    #[must_use]
    pub fn encode_intra_yuv420p_packet(
        width: u32,
        height: u32,
        y_plane: &[u8],
        u_plane: &[u8],
        v_plane: &[u8],
    ) -> Vec<u8> {
        let mut out: Vec<u8> =
            Vec::with_capacity(13 + y_plane.len() + u_plane.len() + v_plane.len());
        out.extend_from_slice(VIDEO_SW_FRAME_MAGIC);
        out.push(VIDEO_SW_PACKET_INTRA_YUV420P);
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        out.extend_from_slice(y_plane);
        out.extend_from_slice(u_plane);
        out.extend_from_slice(v_plane);
        out
    }

    /// Encodes an inter-coded P-frame XOR delta packet relative to `prev_rgba`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `&[u8]` - Previous reference RGBA8 frame bytes.
    /// - `&[u8]` - Target RGBA8 frame bytes.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Encoded `EVF1` P-frame delta packet bytes.
    #[must_use]
    pub fn encode_delta_xor_packet(
        width: u32,
        height: u32,
        prev_rgba: &[u8],
        target_rgba: &[u8],
    ) -> Vec<u8> {
        let len: usize = prev_rgba.len().min(target_rgba.len());
        let mut out: Vec<u8> = Vec::with_capacity(13 + len);
        out.extend_from_slice(VIDEO_SW_FRAME_MAGIC);
        out.push(VIDEO_SW_PACKET_DELTA_XOR);
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        for item_index in 0..len {
            out.push(prev_rgba[item_index] ^ target_rgba[item_index]);
        }
        out
    }

    /// Resolves Q16 fixed-point `[cy, c_rv, c_gu, c_gv, c_bu]` conversion coefficients for `color_info`.
    ///
    /// # Arguments
    ///
    /// - `VideoColorInfo` - Color matrix and quantization range metadata.
    ///
    /// # Returns
    ///
    /// - `[i32; 5]` - Fixed-point Q16 conversion coefficients.
    #[must_use]
    const fn yuv_q16_coeffs(color_info: VideoColorInfo) -> [i32; 5] {
        let VideoColorInfo { matrix, range, .. } = color_info;
        let full_range: bool = matches!(range, ColorRange::Full);
        match (matrix, full_range) {
            (MatrixCoefficients::Bt601, false) => YUV_COEFFS_BT601_LIMITED,
            (MatrixCoefficients::Bt601, true) => YUV_COEFFS_BT601_FULL,
            (MatrixCoefficients::Bt2020Ncl, false) => YUV_COEFFS_BT2020_LIMITED,
            (MatrixCoefficients::Bt2020Ncl, true) => YUV_COEFFS_BT2020_FULL,
            (
                MatrixCoefficients::Bt709
                | MatrixCoefficients::Identity
                | MatrixCoefficients::Unknown(_),
                false,
            ) => YUV_COEFFS_BT709_LIMITED,
            (
                MatrixCoefficients::Bt709
                | MatrixCoefficients::Identity
                | MatrixCoefficients::Unknown(_),
                true,
            ) => YUV_COEFFS_BT709_FULL,
        }
    }

    /// Writes a single Q16 fixed-point YUV pixel into a 4-byte RGBA8 destination slice.
    ///
    /// # Arguments
    ///
    /// - `i32` - Pre-scaled Q16 luma term from the luma lookup table.
    /// - `(i32, i32, i32)` - Precomputed chroma terms `(r_uv, g_uv, b_uv)` including rounding bias.
    /// - `&mut [u8]` - 4-byte destination pixel slice.
    #[inline(always)]
    fn write_yuv_q16_pixel(y_scaled: i32, chroma_rgb: (i32, i32, i32), dst: &mut [u8]) {
        let (r_uv, g_uv, b_uv): (i32, i32, i32) = chroma_rgb;
        let red_val: u8 = ((y_scaled + r_uv) >> YUV_Q16_SHIFT).clamp(0, 255) as u8;
        let green_val: u8 = ((y_scaled + g_uv) >> YUV_Q16_SHIFT).clamp(0, 255) as u8;
        let blue_val: u8 = ((y_scaled + b_uv) >> YUV_Q16_SHIFT).clamp(0, 255) as u8;
        dst[0] = red_val;
        dst[1] = green_val;
        dst[2] = blue_val;
        dst[3] = 255;
    }

    /// Converts tri-planar 8-bit YUV420P samples into packed RGBA8 using Q16 fixed-point integer math honoring `VideoColorInfo`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `&[u8]` - Concatenated `Y + U + V` planes.
    /// - `VideoColorInfo` - Color matrix and range metadata.
    /// - `&mut [u8]` - Destination RGBA8 buffer (`width * height * 4`).
    fn convert_yuv420p_to_rgba(
        width: u32,
        height: u32,
        yuv: &[u8],
        color_info: VideoColorInfo,
        dst_rgba: &mut [u8],
    ) {
        let width_val: usize = width as usize;
        let height_val: usize = height as usize;
        if width_val == 0 || height_val == 0 {
            return;
        }
        let cw: usize = width_val.div_ceil(2);
        let ch: usize = height_val.div_ceil(2);
        let y_len: usize = width_val * height_val;
        let uv_len: usize = cw * ch;
        let y_plane: &[u8] = &yuv[0..y_len];
        let u_plane: &[u8] = &yuv[y_len..(y_len + uv_len)];
        let v_plane: &[u8] = &yuv[(y_len + uv_len)..(y_len + uv_len * 2)];
        let coeffs: [i32; 5] = Self::yuv_q16_coeffs(color_info);
        let cy: i32 = coeffs[0];
        let c_rv: i32 = coeffs[1];
        let c_gu: i32 = coeffs[2];
        let c_gv: i32 = coeffs[3];
        let c_bu: i32 = coeffs[4];
        let full_range: bool = color_info.get_range() == ColorRange::Full;
        let mut y_lut: [i32; 256] = [0; 256];
        for (idx, slot) in y_lut.iter_mut().enumerate() {
            let y_val: i32 = idx as i32;
            let y_eff: i32 = if full_range {
                y_val
            } else {
                y_val.clamp(YUV_LIMITED_Y_MIN, YUV_LIMITED_Y_MAX) - YUV_LIMITED_Y_MIN
            };
            *slot = y_eff * cy;
        }
        let pairs_x: usize = width_val / 2;
        let pairs_y: usize = height_val / 2;
        let has_odd_x: bool = (width_val & 1) != 0;
        let row_rgba_bytes: usize = width_val * 4;
        for py in 0..pairs_y {
            let row0: usize = py * 2;
            let row1: usize = row0 + 1;
            let y_row0: &[u8] = &y_plane[(row0 * width_val)..((row0 + 1) * width_val)];
            let y_row1: &[u8] = &y_plane[(row1 * width_val)..((row1 + 1) * width_val)];
            let u_row: &[u8] = &u_plane[(py * cw)..((py + 1) * cw)];
            let v_row: &[u8] = &v_plane[(py * cw)..((py + 1) * cw)];
            let dst_pair: &mut [u8] =
                &mut dst_rgba[(row0 * row_rgba_bytes)..((row1 + 1) * row_rgba_bytes)];
            let (dst_row0, dst_row1): (&mut [u8], &mut [u8]) =
                dst_pair.split_at_mut(row_rgba_bytes);
            for px in 0..pairs_x {
                let du: i32 = (u_row[px] as i32) - YUV_CHROMA_BIAS;
                let dv: i32 = (v_row[px] as i32) - YUV_CHROMA_BIAS;
                let chroma: (i32, i32, i32) = (
                    c_rv * dv + YUV_Q16_HALF,
                    c_gu * du + c_gv * dv + YUV_Q16_HALF,
                    c_bu * du + YUV_Q16_HALF,
                );
                let col0: usize = px * 2;
                let dst0: usize = col0 * 4;
                Self::write_yuv_q16_pixel(
                    y_lut[y_row0[col0] as usize],
                    chroma,
                    &mut dst_row0[dst0..(dst0 + 4)],
                );
                Self::write_yuv_q16_pixel(
                    y_lut[y_row0[col0 + 1] as usize],
                    chroma,
                    &mut dst_row0[(dst0 + 4)..(dst0 + 8)],
                );
                Self::write_yuv_q16_pixel(
                    y_lut[y_row1[col0] as usize],
                    chroma,
                    &mut dst_row1[dst0..(dst0 + 4)],
                );
                Self::write_yuv_q16_pixel(
                    y_lut[y_row1[col0 + 1] as usize],
                    chroma,
                    &mut dst_row1[(dst0 + 4)..(dst0 + 8)],
                );
            }
            if has_odd_x {
                let last_col: usize = width_val - 1;
                let du: i32 = (u_row[pairs_x] as i32) - YUV_CHROMA_BIAS;
                let dv: i32 = (v_row[pairs_x] as i32) - YUV_CHROMA_BIAS;
                let chroma: (i32, i32, i32) = (
                    c_rv * dv + YUV_Q16_HALF,
                    c_gu * du + c_gv * dv + YUV_Q16_HALF,
                    c_bu * du + YUV_Q16_HALF,
                );
                let dst_last: usize = last_col * 4;
                Self::write_yuv_q16_pixel(
                    y_lut[y_row0[last_col] as usize],
                    chroma,
                    &mut dst_row0[dst_last..(dst_last + 4)],
                );
                Self::write_yuv_q16_pixel(
                    y_lut[y_row1[last_col] as usize],
                    chroma,
                    &mut dst_row1[dst_last..(dst_last + 4)],
                );
            }
        }
        if (height_val & 1) != 0 {
            let last_row: usize = height_val - 1;
            let crow: usize = pairs_y;
            let y_row: &[u8] = &y_plane[(last_row * width_val)..((last_row + 1) * width_val)];
            let u_row: &[u8] = &u_plane[(crow * cw)..((crow + 1) * cw)];
            let v_row: &[u8] = &v_plane[(crow * cw)..((crow + 1) * cw)];
            let dst_row: &mut [u8] =
                &mut dst_rgba[(last_row * row_rgba_bytes)..((last_row + 1) * row_rgba_bytes)];
            for px in 0..pairs_x {
                let du: i32 = (u_row[px] as i32) - YUV_CHROMA_BIAS;
                let dv: i32 = (v_row[px] as i32) - YUV_CHROMA_BIAS;
                let chroma: (i32, i32, i32) = (
                    c_rv * dv + YUV_Q16_HALF,
                    c_gu * du + c_gv * dv + YUV_Q16_HALF,
                    c_bu * du + YUV_Q16_HALF,
                );
                let col0: usize = px * 2;
                let dst0: usize = col0 * 4;
                Self::write_yuv_q16_pixel(
                    y_lut[y_row[col0] as usize],
                    chroma,
                    &mut dst_row[dst0..(dst0 + 4)],
                );
                Self::write_yuv_q16_pixel(
                    y_lut[y_row[col0 + 1] as usize],
                    chroma,
                    &mut dst_row[(dst0 + 4)..(dst0 + 8)],
                );
            }
            if has_odd_x {
                let last_col: usize = width_val - 1;
                let du: i32 = (u_row[pairs_x] as i32) - YUV_CHROMA_BIAS;
                let dv: i32 = (v_row[pairs_x] as i32) - YUV_CHROMA_BIAS;
                let chroma: (i32, i32, i32) = (
                    c_rv * dv + YUV_Q16_HALF,
                    c_gu * du + c_gv * dv + YUV_Q16_HALF,
                    c_bu * du + YUV_Q16_HALF,
                );
                let dst_last: usize = last_col * 4;
                Self::write_yuv_q16_pixel(
                    y_lut[y_row[last_col] as usize],
                    chroma,
                    &mut dst_row[dst_last..(dst_last + 4)],
                );
            }
        }
    }
}

/// Pure-Rust software fallback `VideoDecoderBackend` implementation for `SoftwareVideoDecoder`.
impl VideoDecoderBackend for SoftwareVideoDecoder {
    /// Returns `HardwareDecoderKind::SoftwareFallback`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoder reference.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderKind` - Always `SoftwareFallback`.
    fn backend_kind(&self) -> HardwareDecoderKind {
        HardwareDecoderKind::SoftwareFallback
    }

    /// Returns software fallback capabilities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoder reference.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderCapabilities` - Software capability profile.
    fn capabilities(&self) -> HardwareDecoderCapabilities {
        HardwareDecoderProbe::capabilities_for(HardwareDecoderKind::SoftwareFallback)
    }

    /// Configures the software decoder for the track's dimensions and color metadata.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software decoder.
    /// - `&VideoDecoderConfig` - Video track configuration.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when dimensions are valid.
    fn configure(&mut self, config: &VideoDecoderConfig) -> Result<(), String> {
        if config.get_width() == 0 || config.get_height() == 0 {
            return Err(VIDEO_ERR_UNSUPPORTED_DIMENSIONS.to_string());
        }
        self.set_config(*config);
        self.flush();
        Ok(())
    }

    /// Decodes an `EVF1` intra/YUV420P/delta packet or raw RGBA8 frame into a pooled CPU `DecodedVideoFrame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software decoder.
    /// - `&EncodedVideoPacket` - Encoded packet with DTS/PTS and seek generation.
    /// - `&VideoFramePool` - Bounded CPU pixel pool.
    ///
    /// # Returns
    ///
    /// - `Result<Option<DecodedVideoFrame>, String>` - Decoded CPU pooled frame or error.
    fn decode_packet(
        &mut self,
        packet: &EncodedVideoPacket,
        pool: &VideoFramePool,
    ) -> Result<Option<DecodedVideoFrame>, String> {
        let data: &[u8] = packet.data_slice();
        let config: VideoDecoderConfig = self.get_config();
        let (width, height, kind, payload): (u32, u32, u8, &[u8]) =
            if data.len() >= 13 && &data[0..4] == VIDEO_SW_FRAME_MAGIC {
                let pkt_kind: u8 = data[4];
                let width_val: u32 = u32::from_le_bytes([data[5], data[6], data[7], data[8]]);
                let height_val: u32 = u32::from_le_bytes([data[9], data[10], data[11], data[12]]);
                (width_val, height_val, pkt_kind, &data[13..])
            } else if config.get_codec() == VideoCodec::RawFrames {
                (
                    config.get_width(),
                    config.get_height(),
                    VIDEO_SW_PACKET_INTRA_RGBA,
                    data,
                )
            } else {
                return Err(VIDEO_ERR_UNSUPPORTED_CODEC.to_string());
            };
        if width == 0 || height == 0 {
            return Err(VIDEO_ERR_UNSUPPORTED_DIMENSIONS.to_string());
        }
        let rgba_len: usize = (width as usize)
            .checked_mul(height as usize)
            .and_then(|item_val: usize| item_val.checked_mul(4))
            .ok_or_else(|| VIDEO_ERR_UNSUPPORTED_DIMENSIONS.to_string())?;
        let mut pooled: PooledVideoFrame = pool
            .acquire(width, height)
            .ok_or_else(|| VIDEO_ERR_POOL_EXHAUSTED.to_string())?;
        match kind {
            VIDEO_SW_PACKET_INTRA_RGBA => {
                if payload.len() != rgba_len {
                    pool.recycle(pooled);
                    return Err(VIDEO_ERR_SW_PACKET_SIZE.to_string());
                }
                pooled.get_mut_pixels().copy_from_slice(payload);
            }
            VIDEO_SW_PACKET_INTRA_YUV420P => {
                let y_len: usize = (width as usize) * (height as usize);
                let uv_len: usize = (width as usize).div_ceil(2) * (height as usize).div_ceil(2);
                if payload.len() != y_len + uv_len * 2 {
                    pool.recycle(pooled);
                    return Err(VIDEO_ERR_SW_PACKET_SIZE.to_string());
                }
                Self::convert_yuv420p_to_rgba(
                    width,
                    height,
                    payload,
                    config.get_color_info(),
                    pooled.get_mut_pixels().as_mut_slice(),
                );
            }
            VIDEO_SW_PACKET_DELTA_XOR => {
                let has_ref: bool = self.get_has_reference();
                let Self { reference_rgba, .. } = self;
                if !has_ref || reference_rgba.len() != rgba_len {
                    pool.recycle(pooled);
                    return Err(VIDEO_ERR_SW_DELTA_NO_REF.to_string());
                }
                if payload.len() != rgba_len {
                    pool.recycle(pooled);
                    return Err(VIDEO_ERR_SW_PACKET_SIZE.to_string());
                }
                let dst: &mut [u8] = pooled.get_mut_pixels().as_mut_slice();
                for item_index in 0..rgba_len {
                    dst[item_index] = reference_rgba[item_index] ^ payload[item_index];
                }
            }
            _ => {
                pool.recycle(pooled);
                return Err(VIDEO_ERR_SW_PACKET_INVALID.to_string());
            }
        }
        {
            let Self { reference_rgba, .. } = self;
            if reference_rgba.len() != rgba_len {
                reference_rgba.resize(rgba_len, 0);
            }
            reference_rgba.copy_from_slice(pooled.get_pixels().as_slice());
        }
        self.set_has_reference(true);
        let next_decoded: u64 = self.get_decoded_frames().saturating_add(1);
        self.set_decoded_frames(next_decoded);
        Ok(Some(DecodedVideoFrame {
            sample_index: packet.get_sample_index(),
            generation: packet.get_generation(),
            dts_us: packet.get_dts_us(),
            pts_us: packet.get_pts_us(),
            duration_us: packet.get_duration_us(),
            width,
            height,
            color_info: config.get_color_info(),
            backing: VideoFrameBacking::CpuPooled(pooled),
        }))
    }

    /// Clears the retained reference frame upon seek or discontinuity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software decoder.
    fn flush(&mut self) {
        self.set_has_reference(false);
        let Self { reference_rgba, .. } = self;
        reference_rgba.clear();
    }
}

/// Constructors for `HardwareZeroCopyDecoder`.
impl HardwareZeroCopyDecoder {
    /// Creates a zero-copy GPU interop hardware decoder adapter bound to `kind` and `device_id`.
    ///
    /// # Arguments
    ///
    /// - `HardwareDecoderKind` - Target hardware backend (`VideoToolbox`, `MediaCodec`, `Vaapi`, `Dxva`, `WebCodecs`).
    /// - `u64` - Target GPU device identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized zero-copy GPU hardware decoder adapter.
    #[must_use]
    pub fn for_backend(kind: HardwareDecoderKind, device_id: u64) -> Self {
        Self {
            kind,
            device_id,
            pixel_format: VideoPixelFormat::Nv12,
            config: VideoDecoderConfig::default(),
            next_surface_id: 1,
            next_fence_value: 1,
        }
    }
}

/// Zero-copy GPU surface `VideoDecoderBackend` implementation for `HardwareZeroCopyDecoder`.
impl VideoDecoderBackend for HardwareZeroCopyDecoder {
    /// Returns the configured hardware backend kind.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hardware decoder reference.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderKind` - Active hardware backend kind.
    fn backend_kind(&self) -> HardwareDecoderKind {
        self.get_kind()
    }

    /// Returns hardware capabilities for the configured platform backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hardware decoder reference.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderCapabilities` - Hardware capability descriptor.
    fn capabilities(&self) -> HardwareDecoderCapabilities {
        HardwareDecoderProbe::capabilities_for(self.get_kind())
    }

    /// Configures surface format (`P010` for HDR10/10-bit streams, `Nv12` for SDR) and track geometry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware decoder.
    /// - `&VideoDecoderConfig` - Video track metadata.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when dimensions are valid.
    fn configure(&mut self, config: &VideoDecoderConfig) -> Result<(), String> {
        if config.get_width() == 0 || config.get_height() == 0 {
            return Err(VIDEO_ERR_UNSUPPORTED_DIMENSIONS.to_string());
        }
        self.set_config(*config);
        let fmt: VideoPixelFormat =
            if config.get_color_info().is_hdr() || config.get_color_info().get_bit_depth() >= 10 {
                VideoPixelFormat::P010
            } else {
                VideoPixelFormat::Nv12
            };
        self.set_pixel_format(fmt);
        Ok(())
    }

    /// Emits a zero-copy `VideoGpuSurfaceHandle` backed frame without touching the CPU frame pool.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware decoder.
    /// - `&EncodedVideoPacket` - Demuxed video packet.
    /// - `&VideoFramePool` - Unused CPU pool (zero CPU allocation on hardware zero-copy path).
    ///
    /// # Returns
    ///
    /// - `Result<Option<DecodedVideoFrame>, String>` - GPU-surface-backed decoded frame.
    fn decode_packet(
        &mut self,
        packet: &EncodedVideoPacket,
        _pool: &VideoFramePool,
    ) -> Result<Option<DecodedVideoFrame>, String> {
        let config: VideoDecoderConfig = self.get_config();
        let surface_id: u64 = self.get_next_surface_id();
        self.set_next_surface_id(surface_id.saturating_add(1));
        let fence_value: u64 = self.get_next_fence_value();
        self.set_next_fence_value(fence_value.saturating_add(1));
        let handle: VideoGpuSurfaceHandle = VideoGpuSurfaceHandle {
            surface_id,
            device_id: self.get_device_id(),
            generation: packet.get_generation(),
            width: config.get_width(),
            height: config.get_height(),
            pixel_format: self.get_pixel_format(),
            color_info: config.get_color_info(),
            fence_value,
            zero_copy: true,
            backend: self.get_kind(),
        };
        Ok(Some(DecodedVideoFrame {
            sample_index: packet.get_sample_index(),
            generation: packet.get_generation(),
            dts_us: packet.get_dts_us(),
            pts_us: packet.get_pts_us(),
            duration_us: packet.get_duration_us(),
            width: config.get_width(),
            height: config.get_height(),
            color_info: config.get_color_info(),
            backing: VideoFrameBacking::GpuSurface(handle),
        }))
    }

    /// Resets hardware decoder reorder state on seek.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware decoder.
    fn flush(&mut self) {}
}

/// Bounded PTS-ordered insertion, seek-generation draining, and due-frame retrieval for `PtsFrameQueue`.
impl PtsFrameQueue {
    /// Creates a bounded `PtsFrameQueue` retaining at most `capacity` decoded frames.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum queued frame count (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Empty bounded queue.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap: usize = capacity.max(1);
        Self {
            capacity: cap,
            frames: VecDeque::with_capacity(cap),
            stale_generation_drops: 0,
        }
    }

    /// Returns `true` when the queue is at its bounded capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `len() >= capacity`.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.get_frames().len() >= self.get_capacity()
    }

    /// Returns the number of frames currently buffered in the queue.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Queued frame count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_frames().len()
    }

    /// Returns `true` when no frames are queued.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_frames().is_empty()
    }

    /// Inserts `frame` in ascending `pts_us` order (reordering B-frames automatically), returning `Some(frame)` if the bounded queue is full.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable PTS queue.
    /// - `DecodedVideoFrame` - Frame to insert.
    ///
    /// # Returns
    ///
    /// - `Option<DecodedVideoFrame>` - `None` when inserted, or `Some(frame)` when queue is at bounded capacity.
    pub fn push_ordered(&mut self, frame: DecodedVideoFrame) -> Option<DecodedVideoFrame> {
        if self.is_full() {
            return Some(frame);
        }
        let target_pts: i64 = frame.get_pts_us();
        let frames: &mut VecDeque<DecodedVideoFrame> = self.get_mut_frames();
        if frames
            .back()
            .is_none_or(|last: &DecodedVideoFrame| last.get_pts_us() <= target_pts)
        {
            frames.push_back(frame);
            return None;
        }
        let mut lo: usize = 0;
        let mut hi: usize = frames.len();
        while lo < hi {
            let mid: usize = lo + ((hi - lo) >> 1);
            if frames[mid].get_pts_us() <= target_pts {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        frames.insert(lo, frame);
        None
    }

    /// Peeks the earliest presentation timestamp currently waiting at the front of the queue.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `Option<i64>` - Front frame PTS in microseconds, if any.
    #[must_use]
    pub fn peek_front_pts_us(&self) -> Option<i64> {
        self.get_frames()
            .front()
            .map(|factor_val: &DecodedVideoFrame| factor_val.get_pts_us())
    }

    /// Returns `true` when at least one buffered frame has a generation different from `active_generation`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    /// - `u64` - Active seek generation.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when stale-generation frames are present.
    #[must_use]
    pub fn has_stale_generation(&self, active_generation: u64) -> bool {
        self.get_frames()
            .iter()
            .any(|frame: &DecodedVideoFrame| frame.get_generation() != active_generation)
    }

    /// Removes and recycles every queued frame whose `generation != active_generation` in place with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable PTS queue.
    /// - `u64` - Active seek generation.
    /// - `&VideoFramePool` - Pool receiving recycled CPU buffers.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stale frames drained.
    pub fn drain_stale_generations(
        &mut self,
        active_generation: u64,
        pool: &VideoFramePool,
    ) -> usize {
        if !self.has_stale_generation(active_generation) {
            return 0;
        }
        let mut drained: usize = 0;
        self.get_mut_frames()
            .retain_mut(|frame: &mut DecodedVideoFrame| {
                if frame.get_generation() == active_generation {
                    return true;
                }
                let DecodedVideoFrame { backing, .. } = frame;
                if let VideoFrameBacking::CpuPooled(pooled) = backing {
                    let recycled: PooledVideoFrame = take(pooled);
                    pool.recycle(recycled);
                }
                drained += 1;
                false
            });
        let next_drops: u64 = self
            .get_stale_generation_drops()
            .saturating_add(drained as u64);
        self.set_stale_generation_drops(next_drops);
        drained
    }

    /// Drains all queued frames and recycles any CPU-pooled buffers back into `pool` while preserving queue capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable PTS queue.
    /// - `&VideoFramePool` - Pool receiving recycled CPU buffers.
    pub fn clear_and_recycle(&mut self, pool: &VideoFramePool) {
        let frames: &mut VecDeque<DecodedVideoFrame> = self.get_mut_frames();
        while let Some(frame) = frames.pop_front() {
            pool.recycle_decoded_frame(frame);
        }
    }
}

/// Audio-master / monotonic clock A/V synchronization and cadence-preserving frame selection for `AvSyncScheduler`.
impl AvSyncScheduler {
    /// Creates an initialized `AvSyncScheduler` starting at `0 us` with `1.0x` playback rate.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready scheduler.
    #[must_use]
    pub fn new_default() -> Self {
        Self {
            clock_source: AvSyncClockSource::MonotonicFallback,
            clock_pts_us: 0,
            playback_rate: 1.0,
            max_late_us: VIDEO_DEFAULT_MAX_LATE_US,
            last_presented_pts_us: None,
            frames_presented: 0,
            frames_held_vsync: 0,
            frames_dropped_late: 0,
        }
    }

    /// Returns the PTS in microseconds of the most recently presented frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler reference.
    ///
    /// # Returns
    ///
    /// - `Option<i64>` - Last presented PTS or `None`.
    #[must_use]
    pub const fn last_presented_pts_us(&self) -> Option<i64> {
        let Self {
            last_presented_pts_us,
            ..
        } = *self;
        last_presented_pts_us
    }

    /// Switches to `AudioMaster` synchronization and updates the active clock position from hardware audio playback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `i64` - Current hardware audio playback timestamp in microseconds.
    pub fn update_audio_clock_us(&mut self, audio_pts_us: i64) {
        self.set_clock_source(AvSyncClockSource::AudioMaster);
        self.set_clock_pts_us(audio_pts_us.max(0));
    }

    /// Advances the fallback monotonic clock by `delta_us * playback_rate` when audio master is inactive or muted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `u64` - Elapsed wall display delta in microseconds.
    pub fn advance_monotonic_us(&mut self, delta_us: u64) {
        self.set_clock_source(AvSyncClockSource::MonotonicFallback);
        let rate: f64 = (self.get_playback_rate().clamp(0.25, 4.0)) as f64;
        let scaled: i64 = ((delta_us as f64) * rate).round() as i64;
        let next_clock: i64 = self.get_clock_pts_us().saturating_add(scaled.max(0));
        self.set_clock_pts_us(next_clock);
    }

    /// Resets the scheduler clock directly to `target_pts_us` after a seek discontinuity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `i64` - New target playback timestamp in microseconds.
    pub fn reset_for_seek(&mut self, target_pts_us: i64) {
        self.set_clock_pts_us(target_pts_us.max(0));
        let Self {
            last_presented_pts_us,
            ..
        } = self;
        *last_presented_pts_us = None;
    }

    /// Selects the frame due for presentation on the current VSync tick without ever forging new frames when display Hz exceeds video FPS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `&mut PtsFrameQueue` - Bounded PTS-ordered decoded frame queue.
    /// - `&VideoFramePool` - Pool receiving any dropped late CPU frames.
    /// - `bool` - Whether the decoder has reached end-of-stream.
    /// - `bool` - Whether a frame is already currently displayed on screen.
    ///
    /// # Returns
    ///
    /// - `VideoPresentDecision` - `PresentNewFrame`, `HoldCurrentFrame`, `Buffering`, or `Ended`.
    pub fn select_frame_for_vsync(
        &mut self,
        queue: &mut PtsFrameQueue,
        pool: &VideoFramePool,
        reached_eos: bool,
        has_displayed_frame: bool,
    ) -> VideoPresentDecision {
        let clock_us: i64 = self.get_clock_pts_us();
        let Some(front_pts) = queue.peek_front_pts_us() else {
            if reached_eos {
                return VideoPresentDecision::Ended;
            }
            if has_displayed_frame {
                let next_held: u64 = self.get_frames_held_vsync().saturating_add(1);
                self.set_frames_held_vsync(next_held);
                return VideoPresentDecision::HoldCurrentFrame;
            }
            return VideoPresentDecision::Buffering;
        };
        if front_pts > clock_us.saturating_add(VIDEO_PRESENT_TOLERANCE_US) {
            let next_held: u64 = self.get_frames_held_vsync().saturating_add(1);
            self.set_frames_held_vsync(next_held);
            return VideoPresentDecision::HoldCurrentFrame;
        }
        let mut due_count: usize = 0;
        for frame in queue.get_frames().iter() {
            if frame.get_pts_us() <= clock_us.saturating_add(VIDEO_PRESENT_TOLERANCE_US) {
                due_count += 1;
            } else {
                break;
            }
        }
        let max_late: i64 = self.get_max_late_us().max(0);
        let mut chosen: Option<DecodedVideoFrame> = None;
        let mut dropped: u64 = 0;
        for idx in 0..due_count {
            let Some(frame) = queue.get_mut_frames().pop_front() else {
                break;
            };
            let is_last_due: bool = idx + 1 == due_count;
            let lateness: i64 = clock_us.saturating_sub(frame.get_pts_us());
            if !is_last_due {
                let _: bool = lateness > max_late;
                pool.recycle_decoded_frame(frame);
                dropped = dropped.saturating_add(1);
            } else {
                chosen = Some(frame);
            }
        }
        if dropped > 0 {
            let next_dropped: u64 = self.get_frames_dropped_late().saturating_add(dropped);
            self.set_frames_dropped_late(next_dropped);
        }
        if let Some(frame) = chosen {
            let pts: i64 = frame.get_pts_us();
            let Self {
                last_presented_pts_us,
                ..
            } = self;
            *last_presented_pts_us = Some(pts);
            let next_presented: u64 = self.get_frames_presented().saturating_add(1);
            self.set_frames_presented(next_presented);
            VideoPresentDecision::PresentNewFrame(frame)
        } else if reached_eos {
            VideoPresentDecision::Ended
        } else {
            VideoPresentDecision::HoldCurrentFrame
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Epoch-based native worker parking with a bounded timeout safety net.
impl VideoWorkerWake {
    /// Publishes a state transition to the worker without acquiring the coordination lock.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wake epoch shared with the native worker.
    #[cfg(not(target_arch = "wasm32"))]
    fn signal(&self) {
        let Self { epoch, .. } = self;
        epoch.fetch_add(1, Ordering::Release);
    }

    /// Waits for an epoch change, rechecking after bounded parks to avoid lost wakeups.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wake epoch shared with producer threads.
    /// - `u64` - Epoch observed while holding the worker coordination lock.
    #[cfg(not(target_arch = "wasm32"))]
    fn wait(&self, observed_epoch: u64) {
        let Self {
            epoch,
            parks,
            wakes,
        } = self;
        if epoch.load(Ordering::Acquire) != observed_epoch {
            wakes.fetch_add(1, Ordering::Relaxed);
            return;
        }
        parks.fetch_add(1, Ordering::Relaxed);
        loop {
            park_timeout(Duration::from_secs(VIDEO_WORKER_PARK_TIMEOUT_SECONDS));
            if epoch.load(Ordering::Acquire) != observed_epoch {
                wakes.fetch_add(1, Ordering::Relaxed);
                return;
            }
            parks.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Multi-threaded (native) / deterministic pumpable (wasm32) structured video playback pipeline implementation.
impl VideoPlaybackPipeline {
    /// Opens an MP4 byte stream using the pure-Rust `SoftwareVideoDecoder` fallback and bounded queue/pool capacities.
    ///
    /// # Arguments
    ///
    /// - `LabelValue` - Complete MP4 container bytes convertible into `Arc<[u8]>`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Initialized video playback pipeline or parse/config error.
    pub fn from_mp4_bytes<LabelValue>(bytes: LabelValue) -> Result<Self, String>
    where
        LabelValue: Into<Arc<[u8]>>,
    {
        Self::from_mp4_with_backend(
            bytes,
            Box::new(SoftwareVideoDecoder::default()),
            VIDEO_DEFAULT_QUEUE_CAPACITY,
            VIDEO_DEFAULT_POOL_CAPACITY,
        )
    }

    /// Opens an MP4 byte stream using a custom hardware or software `VideoDecoderBackend`.
    ///
    /// # Arguments
    ///
    /// - `LabelValue` - Complete MP4 container bytes convertible into `Arc<[u8]>`.
    /// - `Box<dyn VideoDecoderBackend>` - Hardware zero-copy or software decoder backend.
    /// - `usize` - Bounded PTS frame queue capacity.
    /// - `usize` - Bounded CPU RGBA8 frame pool capacity.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Initialized video playback pipeline or error.
    pub fn from_mp4_with_backend<LabelValue>(
        bytes: LabelValue,
        mut decoder: Box<dyn VideoDecoderBackend>,
        queue_capacity: usize,
        pool_capacity: usize,
    ) -> Result<Self, String>
    where
        LabelValue: Into<Arc<[u8]>>,
    {
        let demuxer: Arc<Mp4Demuxer> = Arc::new(Mp4Demuxer::parse(bytes)?);
        let config: VideoDecoderConfig = demuxer.video_decoder_config();
        decoder.configure(&config)?;
        let backend_kind: HardwareDecoderKind = decoder.backend_kind();
        let color_info: VideoColorInfo = config.get_color_info();
        let pool: VideoFramePool = VideoFramePool::with_capacity(pool_capacity);
        let scheduler: AvSyncScheduler = AvSyncScheduler::new_default();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let initial_eos: bool = demuxer.video_sample_count() == 0;
            let shared_state: VideoWorkerShared = VideoWorkerShared {
                queue: PtsFrameQueue::with_capacity(queue_capacity),
                active_generation: 1,
                next_sample_index: 0,
                seek_preroll_target_us: 0,
                pending_seek: None,
                playing: true,
                reached_eos: initial_eos,
                shutdown: false,
                packets_decoded: 0,
                seek_preroll_frames_discarded: 0,
                last_error: None,
            };
            let initial_hint: u64 = if initial_eos {
                VIDEO_FAST_HOLD_NONE
            } else {
                VIDEO_FAST_HOLD_COVERED
            };
            let worker_shared: VideoWorkerSharedHandle = Arc::new((
                RwLock::new(shared_state),
                AtomicU64::new(initial_hint),
                VideoWorkerWake::default(),
            ));
            let worker_shared_clone: VideoWorkerSharedHandle = Arc::clone(&worker_shared);
            let worker_demuxer: Arc<Mp4Demuxer> = Arc::clone(&demuxer);
            let worker_pool: VideoFramePool = pool.clone();
            let handle_opt: Option<JoinHandle<()>> = Builder::new()
                .name(VIDEO_WORKER_THREAD_NAME.to_string())
                .spawn(move || {
                    Self::worker_loop(worker_demuxer, decoder, worker_pool, worker_shared_clone);
                })
                .ok();
            Ok(Self {
                demuxer,
                pool,
                scheduler,
                backend_kind,
                color_info,
                state: PlaybackState::Playing,
                current_frame: None,
                active_generation: 1,
                worker_shared,
                worker_handle: handle_opt,
            })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let reached_eos: bool = demuxer.video_sample_count() == 0;
            Ok(Self {
                demuxer,
                pool,
                scheduler,
                backend_kind,
                color_info,
                state: PlaybackState::Playing,
                current_frame: None,
                active_generation: 1,
                wasm_decoder: decoder,
                wasm_queue: PtsFrameQueue::with_capacity(queue_capacity),
                wasm_next_sample: 0,
                wasm_preroll_target_us: 0,
                wasm_eos: reached_eos,
                wasm_packets_decoded: 0,
                wasm_preroll_discarded: 0,
                wasm_last_error: None,
            })
        }
    }

    /// Publishes an atomic fast-hold hint summarizing the queue's front PTS, pending seek state, and EOS status.
    ///
    /// # Arguments
    ///
    /// - `&VideoWorkerShared` - Locked worker coordination state.
    /// - `&AtomicU64` - Atomic fast-hold hint updated with `Release` ordering.
    #[cfg(not(target_arch = "wasm32"))]
    fn sync_fast_hold_hint(guard: &VideoWorkerShared, hint: &AtomicU64) {
        let VideoWorkerShared { pending_seek, .. } = guard;
        let active_gen: u64 = guard.get_active_generation();
        let queue: &PtsFrameQueue = guard.get_queue();
        let next_hint: u64 = if pending_seek.is_some() || queue.has_stale_generation(active_gen) {
            VIDEO_FAST_HOLD_NONE
        } else if let Some(front_pts) = queue.peek_front_pts_us() {
            if front_pts >= 0 && (front_pts as u64) < VIDEO_FAST_HOLD_COVERED {
                front_pts as u64
            } else {
                VIDEO_FAST_HOLD_NONE
            }
        } else if guard.get_reached_eos() {
            VIDEO_FAST_HOLD_NONE
        } else {
            VIDEO_FAST_HOLD_COVERED
        };
        hint.store(next_hint, Ordering::Release);
    }

    /// Advances the wake epoch and unparks the persistent native worker after a state transition.
    ///
    /// # Arguments
    ///
    /// - `&VideoWorkerSharedHandle` - Shared worker state and wake epoch.
    /// - `Option<&JoinHandle<()>>` - Persistent worker handle when thread creation succeeded.
    #[cfg(not(target_arch = "wasm32"))]
    fn wake_worker(shared: &VideoWorkerSharedHandle, handle: Option<&JoinHandle<()>>) {
        shared.2.signal();
        if let Some(worker) = handle {
            worker.thread().unpark();
        }
    }

    /// Background decode thread loop draining MP4 packets into the bounded PTS-ordered queue.
    ///
    /// # Arguments
    ///
    /// - `Arc<Mp4Demuxer>` - Shared zero-copy container demuxer.
    /// - `Box<dyn VideoDecoderBackend>` - Owned hardware or software decoder.
    /// - `VideoFramePool` - Shared bounded CPU frame pool.
    /// - `VideoWorkerSharedHandle` - Shared queue, fast-hold hint, and wake epoch.
    #[cfg(not(target_arch = "wasm32"))]
    fn worker_loop(
        demuxer: Arc<Mp4Demuxer>,
        mut decoder: Box<dyn VideoDecoderBackend>,
        pool: VideoFramePool,
        shared: VideoWorkerSharedHandle,
    ) {
        let total_samples: usize = demuxer.video_sample_count();
        loop {
            let (work_item, observed_epoch): (Option<(usize, u64, i64)>, u64) = {
                let Some(mut guard): Option<RwLockWriteGuard<'_, VideoWorkerShared>> =
                    safe_rwlock_write(&shared.0)
                else {
                    return;
                };
                if guard.get_shutdown() {
                    return;
                }
                let pending_seek: Option<(u64, usize, i64)> = {
                    let VideoWorkerShared { pending_seek, .. } = &mut *guard;
                    pending_seek.take()
                };
                if let Some((new_gen, kf_idx, target_pts)) = pending_seek {
                    drop(guard);
                    decoder.flush();
                    let Some(mut guard): Option<RwLockWriteGuard<'_, VideoWorkerShared>> =
                        safe_rwlock_write(&shared.0)
                    else {
                        return;
                    };
                    if guard.get_shutdown() {
                        return;
                    }
                    if guard.get_active_generation() == new_gen {
                        let _: usize = guard
                            .get_mut_queue()
                            .drain_stale_generations(new_gen, &pool);
                        guard.set_active_generation(new_gen);
                        guard.set_next_sample_index(kf_idx);
                        guard.set_seek_preroll_target_us(target_pts);
                        guard.set_reached_eos(kf_idx >= total_samples);
                        let VideoWorkerShared { last_error, .. } = &mut *guard;
                        *last_error = None;
                        Self::sync_fast_hold_hint(&guard, &shared.1);
                    }
                    continue;
                }
                let can_decode: bool = guard.get_playing()
                    && !guard.get_reached_eos()
                    && !guard.get_queue().is_full()
                    && guard.get_next_sample_index() < total_samples;
                let observed_epoch: u64 = shared.2.epoch.load(Ordering::Acquire);
                if can_decode {
                    let idx: usize = guard.get_next_sample_index();
                    let gen_id: u64 = guard.get_active_generation();
                    let target_pts: i64 = guard.get_seek_preroll_target_us();
                    guard.set_next_sample_index(idx.saturating_add(1));
                    (Some((idx, gen_id, target_pts)), observed_epoch)
                } else {
                    (None, observed_epoch)
                }
            };
            let Some((sample_idx, packet_gen, preroll_target_us)) = work_item else {
                shared.2.wait(observed_epoch);
                continue;
            };
            let Some(packet) = demuxer.read_video_packet(sample_idx, packet_gen) else {
                let Some(mut guard): Option<RwLockWriteGuard<'_, VideoWorkerShared>> =
                    safe_rwlock_write(&shared.0)
                else {
                    return;
                };
                if !guard.get_shutdown() && guard.get_active_generation() == packet_gen {
                    guard.set_reached_eos(true);
                    Self::sync_fast_hold_hint(&guard, &shared.1);
                }
                continue;
            };
            let decode_res: Result<Option<DecodedVideoFrame>, String> =
                decoder.decode_packet(&packet, &pool);
            let Some(mut guard): Option<RwLockWriteGuard<'_, VideoWorkerShared>> =
                safe_rwlock_write(&shared.0)
            else {
                if let Ok(Some(stale)) = decode_res {
                    pool.recycle_decoded_frame(stale);
                }
                return;
            };
            if guard.get_active_generation() != packet_gen || guard.get_shutdown() {
                let shutdown: bool = guard.get_shutdown();
                if !shutdown {
                    Self::sync_fast_hold_hint(&guard, &shared.1);
                }
                drop(guard);
                if let Ok(Some(stale)) = decode_res {
                    pool.recycle_decoded_frame(stale);
                }
                if shutdown {
                    return;
                }
                continue;
            }
            let mut rejected_frame: Option<DecodedVideoFrame> = None;
            match decode_res {
                Ok(Some(frame)) => {
                    let next_decoded: u64 = guard.get_packets_decoded().saturating_add(1);
                    guard.set_packets_decoded(next_decoded);
                    if frame.get_pts_us() < preroll_target_us && sample_idx + 1 < total_samples {
                        rejected_frame = Some(frame);
                        let next_disc: u64 =
                            guard.get_seek_preroll_frames_discarded().saturating_add(1);
                        guard.set_seek_preroll_frames_discarded(next_disc);
                    } else {
                        rejected_frame = guard.get_mut_queue().push_ordered(frame);
                    }
                }
                Ok(None) => {}
                Err(msg) => {
                    let VideoWorkerShared { last_error, .. } = &mut *guard;
                    *last_error = Some(msg);
                    guard.set_reached_eos(true);
                }
            }
            if sample_idx + 1 >= total_samples {
                guard.set_reached_eos(true);
            }
            Self::sync_fast_hold_hint(&guard, &shared.1);
            drop(guard);
            if let Some(frame) = rejected_frame {
                pool.recycle_decoded_frame(frame);
            }
        }
    }

    /// Returns a reference to the parsed MP4 demuxer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `&Mp4Demuxer` - Demuxer reference.
    #[must_use]
    pub fn demuxer(&self) -> &Mp4Demuxer {
        let Self { demuxer, .. } = self;
        demuxer.as_ref()
    }

    /// Returns a reference to the bounded CPU video frame pool.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `&VideoFramePool` - Frame pool reference.
    #[must_use]
    pub fn frame_pool(&self) -> &VideoFramePool {
        let Self { pool, .. } = self;
        pool
    }

    /// Returns a reference to the active A/V synchronization scheduler.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `&AvSyncScheduler` - Scheduler reference.
    #[must_use]
    pub fn scheduler(&self) -> &AvSyncScheduler {
        let Self { scheduler, .. } = self;
        scheduler
    }

    /// Returns a mutable reference to the A/V synchronization scheduler.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    ///
    /// # Returns
    ///
    /// - `&mut AvSyncScheduler` - Mutable scheduler reference.
    pub fn scheduler_mut(&mut self) -> &mut AvSyncScheduler {
        let Self { scheduler, .. } = self;
        scheduler
    }

    /// Returns the active decoder backend kind (`VideoToolbox`, `MediaCodec`, `Vaapi`, `Dxva`, `WebCodecs`, or `SoftwareFallback`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `HardwareDecoderKind` - Active backend kind.
    #[must_use]
    pub const fn backend_kind(&self) -> HardwareDecoderKind {
        let Self { backend_kind, .. } = *self;
        backend_kind
    }

    /// Returns preserved color primaries, transfer curve, matrix, range, and HDR metadata.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `VideoColorInfo` - Track color and HDR metadata.
    #[must_use]
    pub const fn color_info(&self) -> VideoColorInfo {
        let Self { color_info, .. } = *self;
        color_info
    }

    /// Returns the active transport playback state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `PlaybackState` - Current playback state.
    #[must_use]
    pub const fn playback_state(&self) -> PlaybackState {
        let Self { state, .. } = *self;
        state
    }

    /// Returns the currently displayed decoded frame, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `Option<&DecodedVideoFrame>` - Active frame reference.
    #[must_use]
    pub fn current_frame(&self) -> Option<&DecodedVideoFrame> {
        let Self { current_frame, .. } = self;
        current_frame.as_ref()
    }

    /// Returns the active seek generation counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Active generation counter.
    #[must_use]
    pub const fn active_generation(&self) -> u64 {
        let Self {
            active_generation, ..
        } = *self;
        active_generation
    }

    /// Resumes background decoding and playback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    pub fn play(&mut self) {
        let Self { state, .. } = self;
        *state = PlaybackState::Playing;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                worker_shared,
                worker_handle,
                ..
            } = self;
            if let Some(mut guard) = safe_rwlock_write(&worker_shared.0) {
                guard.set_playing(true);
            }
            Self::wake_worker(worker_shared, worker_handle.as_ref());
        }
    }

    /// Pauses playback and suspends background worker decoding until resumed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    pub fn pause(&mut self) {
        let Self { state, .. } = self;
        *state = PlaybackState::Paused;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                worker_shared,
                worker_handle,
                ..
            } = self;
            if let Some(mut guard) = safe_rwlock_write(&worker_shared.0) {
                guard.set_playing(false);
            }
            Self::wake_worker(worker_shared, worker_handle.as_ref());
        }
    }

    /// Executes a generation-tagged seek: drains stale frames, rewinds demuxer to the preceding keyframe, flushes decoder, and prerolls to `target_pts_us`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    /// - `i64` - Target presentation timestamp in microseconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly incremented generation identifier.
    pub fn seek_us(&mut self, target_pts_us: i64) -> u64 {
        let clamped_target: i64 = target_pts_us.max(0);
        let keyframe_idx: usize = self.demuxer().seek_keyframe_index(clamped_target);
        let next_gen: u64 = {
            let Self {
                active_generation,
                scheduler,
                current_frame,
                pool,
                state,
                ..
            } = self;
            *active_generation = active_generation.saturating_add(1);
            scheduler.reset_for_seek(clamped_target);
            if let Some(old_frame) = current_frame.take() {
                pool.recycle_decoded_frame(old_frame);
            }
            if *state == PlaybackState::Ended {
                *state = PlaybackState::Playing;
            }
            *active_generation
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                worker_shared,
                worker_handle,
                pool,
                ..
            } = self;
            if let Some(mut guard) = safe_rwlock_write(&worker_shared.0) {
                let _: usize = guard
                    .get_mut_queue()
                    .drain_stale_generations(next_gen, pool);
                guard.set_active_generation(next_gen);
                guard.set_reached_eos(false);
                let VideoWorkerShared { pending_seek, .. } = &mut *guard;
                *pending_seek = Some((next_gen, keyframe_idx, clamped_target));
                Self::sync_fast_hold_hint(&guard, &worker_shared.1);
            }
            Self::wake_worker(worker_shared, worker_handle.as_ref());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                wasm_decoder,
                wasm_queue,
                wasm_next_sample,
                wasm_preroll_target_us,
                wasm_eos,
                wasm_last_error,
                pool,
                demuxer,
                ..
            } = self;
            wasm_decoder.flush();
            let _: usize = wasm_queue.drain_stale_generations(next_gen, pool);
            *wasm_next_sample = keyframe_idx;
            *wasm_preroll_target_us = clamped_target;
            *wasm_eos = keyframe_idx >= demuxer.video_sample_count();
            *wasm_last_error = None;
        }
        next_gen
    }

    /// Waits on native targets (or pumps on wasm32) until at least `min_frames` frames of the active generation are queued or EOS/timeout occurs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    /// - `usize` - Minimum queued frames desired.
    /// - `u64` - Maximum wait timeout in milliseconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of queued frames currently ready.
    pub fn wait_until_queued(&mut self, min_frames: usize, timeout_ms: u64) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                worker_shared,
                active_generation,
                ..
            } = self;
            let active_gen: u64 = *active_generation;
            let deadline: Option<Instant> =
                Instant::now().checked_add(Duration::from_millis(timeout_ms));
            loop {
                let Some(guard): Option<RwLockReadGuard<'_, VideoWorkerShared>> =
                    safe_rwlock_read(&worker_shared.0)
                else {
                    break 0;
                };
                let waiting: bool = (guard.get_queue().len() < min_frames || {
                    let VideoWorkerShared { pending_seek, .. } = &*guard;
                    pending_seek.is_some()
                }) && !guard.get_reached_eos()
                    && guard.get_active_generation() == active_gen;
                if !waiting {
                    break guard.get_queue().len();
                }
                let poll_step: Duration = Duration::from_micros(VIDEO_WORKER_WAIT_POLL_INTERVAL_US);
                let sleep_dur: Duration = if let Some(limit) = deadline {
                    let now: Instant = Instant::now();
                    if now >= limit {
                        break guard.get_queue().len();
                    }
                    limit.saturating_duration_since(now).min(poll_step)
                } else {
                    poll_step
                };
                drop(guard);
                yield_now();
                sleep(sleep_dur);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: u64 = timeout_ms;
            let mut iterations: usize = 0;
            while self.queued_frame_count() < min_frames && !self.reached_eos() && iterations < 512
            {
                let _: bool = self.pump_decode_once();
                iterations += 1;
            }
            self.queued_frame_count()
        }
    }

    /// Synchronously pumps one decode step on WebAssembly targets (returns `false` on native where the background thread runs continuously).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a packet was decoded on this pump call.
    pub fn pump_decode_once(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            false
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                demuxer,
                pool,
                active_generation,
                wasm_decoder,
                wasm_queue,
                wasm_next_sample,
                wasm_preroll_target_us,
                wasm_eos,
                wasm_packets_decoded,
                wasm_preroll_discarded,
                wasm_last_error,
                ..
            } = self;
            let total: usize = demuxer.video_sample_count();
            if *wasm_eos || wasm_queue.is_full() || *wasm_next_sample >= total {
                if *wasm_next_sample >= total {
                    *wasm_eos = true;
                }
                return false;
            }
            let sample_idx: usize = *wasm_next_sample;
            *wasm_next_sample = sample_idx.saturating_add(1);
            let Some(packet) = demuxer.read_video_packet(sample_idx, *active_generation) else {
                *wasm_eos = true;
                return false;
            };
            match wasm_decoder.decode_packet(&packet, pool) {
                Ok(Some(frame)) => {
                    *wasm_packets_decoded = wasm_packets_decoded.saturating_add(1);
                    if frame.get_pts_us() < *wasm_preroll_target_us && sample_idx + 1 < total {
                        pool.recycle_decoded_frame(frame);
                        *wasm_preroll_discarded = wasm_preroll_discarded.saturating_add(1);
                    } else if let Some(rejected) = wasm_queue.push_ordered(frame) {
                        pool.recycle_decoded_frame(rejected);
                    }
                }
                Ok(None) => {}
                Err(msg) => {
                    *wasm_last_error = Some(msg);
                    *wasm_eos = true;
                }
            }
            if sample_idx + 1 >= total {
                *wasm_eos = true;
            }
            true
        }
    }

    /// Evaluates one display VSync tick against the A/V sync scheduler, moving a due frame into `current_frame()` with zero pixel copies and recycling the previous CPU frame.
    /// Native queue contention returns `VideoPresentOutcome::Buffering` without blocking the display thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline.
    /// - `Option<i64>` - Optional hardware audio master timestamp in microseconds (`None` uses monotonic `vsync_dt_us`).
    /// - `u64` - Elapsed display VSync interval in microseconds (`e.g. 6_944` at 144Hz or `16_667` at 60Hz).
    ///
    /// # Returns
    ///
    /// - `VideoPresentOutcome` - Whether a new frame replaced `current_frame()`, held current frame, buffered, or ended.
    pub fn present_vsync(
        &mut self,
        audio_master_pts_us: Option<i64>,
        vsync_dt_us: u64,
    ) -> VideoPresentOutcome {
        if self.playback_state() != PlaybackState::Playing {
            return VideoPresentOutcome::HoldCurrentFrame;
        }
        if let Some(audio_us) = audio_master_pts_us {
            self.scheduler_mut().update_audio_clock_us(audio_us);
        } else {
            self.scheduler_mut().advance_monotonic_us(vsync_dt_us);
        }
        let active_gen: u64 = self.active_generation();
        let due_deadline: i64 = self
            .scheduler()
            .get_clock_pts_us()
            .saturating_add(VIDEO_PRESENT_TOLERANCE_US);
        let fast_hold: bool = if let Some(cur) = self.current_frame()
            && cur.get_generation() == active_gen
        {
            let cur_dur: u64 = cur.get_duration_us();
            let cur_end_us: i64 = cur
                .get_pts_us()
                .saturating_add(i64::try_from(cur_dur).unwrap_or(i64::MAX));
            let covered_by_active: bool = cur_dur == 0 || due_deadline < cur_end_us;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Self { worker_shared, .. } = self;
                let hint: u64 = worker_shared.1.load(Ordering::Acquire);
                if hint == VIDEO_FAST_HOLD_NONE {
                    false
                } else if hint == VIDEO_FAST_HOLD_COVERED {
                    cur_dur > 0 && due_deadline < cur_end_us
                } else {
                    covered_by_active && due_deadline < (hint as i64)
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let Self {
                    wasm_queue,
                    wasm_eos,
                    ..
                } = self;
                if wasm_queue.has_stale_generation(active_gen) {
                    false
                } else if let Some(front_pts) = wasm_queue.peek_front_pts_us() {
                    covered_by_active && due_deadline < front_pts
                } else {
                    !*wasm_eos && cur_dur > 0 && due_deadline < cur_end_us
                }
            }
        } else {
            false
        };
        if fast_hold {
            let next_held: u64 = self.scheduler().get_frames_held_vsync().saturating_add(1);
            self.scheduler_mut().set_frames_held_vsync(next_held);
            return VideoPresentOutcome::HoldCurrentFrame;
        }
        let has_displayed: bool = self.current_frame().is_some();
        #[cfg(not(target_arch = "wasm32"))]
        let (decision, wake_after_present): (VideoPresentDecision, bool) = {
            let Self {
                worker_shared,
                scheduler,
                pool,
                ..
            } = self;
            let Some(mut guard) = safe_rwlock_write(&worker_shared.0) else {
                return VideoPresentOutcome::Buffering;
            };
            let queued_before: usize = guard.get_queue().len();
            let _: usize = guard
                .get_mut_queue()
                .drain_stale_generations(active_gen, pool);
            let pending_seek_active: bool = {
                let VideoWorkerShared { pending_seek, .. } = &*guard;
                pending_seek.is_some()
            };
            let eos: bool = !pending_seek_active && guard.get_reached_eos();
            let picked: VideoPresentDecision =
                scheduler.select_frame_for_vsync(guard.get_mut_queue(), pool, eos, has_displayed);
            let queued_after: usize = guard.get_queue().len();
            Self::sync_fast_hold_hint(&guard, &worker_shared.1);
            (picked, queued_after < queued_before)
        };
        #[cfg(target_arch = "wasm32")]
        let decision: VideoPresentDecision = {
            let Self {
                wasm_queue,
                wasm_eos,
                scheduler,
                pool,
                ..
            } = self;
            let _: usize = wasm_queue.drain_stale_generations(active_gen, pool);
            scheduler.select_frame_for_vsync(wasm_queue, pool, *wasm_eos, has_displayed)
        };
        let outcome: VideoPresentOutcome = match decision {
            VideoPresentDecision::PresentNewFrame(next_frame) => {
                let pts_us: i64 = next_frame.get_pts_us();
                let sample_index: usize = next_frame.get_sample_index();
                let generation: u64 = next_frame.get_generation();
                let zero_copy_gpu: bool = next_frame.gpu_surface().is_some();
                let Self {
                    current_frame,
                    pool,
                    ..
                } = self;
                if let Some(previous) = current_frame.replace(next_frame) {
                    pool.recycle_decoded_frame(previous);
                }
                VideoPresentOutcome::Presented {
                    pts_us,
                    sample_index,
                    generation,
                    zero_copy_gpu,
                }
            }
            VideoPresentDecision::HoldCurrentFrame => VideoPresentOutcome::HoldCurrentFrame,
            VideoPresentDecision::Buffering => VideoPresentOutcome::Buffering,
            VideoPresentDecision::Ended => {
                let Self { state, .. } = self;
                *state = PlaybackState::Ended;
                VideoPresentOutcome::Ended
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        if wake_after_present {
            let Self {
                worker_shared,
                worker_handle,
                ..
            } = self;
            Self::wake_worker(worker_shared, worker_handle.as_ref());
        }
        outcome
    }

    /// Returns the number of decoded frames currently buffered in the PTS queue.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Queued frame count.
    #[must_use]
    pub fn queued_frame_count(&self) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { worker_shared, .. } = self;
            safe_rwlock_read(&worker_shared.0)
                .map_or(0, |guard: RwLockReadGuard<'_, VideoWorkerShared>| {
                    guard.get_queue().len()
                })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { wasm_queue, .. } = self;
            wasm_queue.len()
        }
    }

    /// Returns `true` when the decoder worker has reached end-of-stream for the active generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when end-of-stream has been reached.
    #[must_use]
    pub fn reached_eos(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { worker_shared, .. } = self;
            safe_rwlock_read(&worker_shared.0).is_some_and(
                |guard: RwLockReadGuard<'_, VideoWorkerShared>| guard.get_reached_eos(),
            )
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { wasm_eos, .. } = self;
            *wasm_eos
        }
    }

    /// Returns total packets decoded by the pipeline worker across playback and seeks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Total packets decoded.
    #[must_use]
    pub fn packets_decoded(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { worker_shared, .. } = self;
            safe_rwlock_read(&worker_shared.0)
                .map_or(0, |guard: RwLockReadGuard<'_, VideoWorkerShared>| {
                    guard.get_packets_decoded()
                })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                wasm_packets_decoded,
                ..
            } = self;
            *wasm_packets_decoded
        }
    }

    /// Returns cumulative native worker park waits and epoch-driven wakes (`(0, 0)` on WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - `(park_waits, epoch_wakes)` for idle and resume regression measurements.
    #[must_use]
    pub fn worker_wake_stats(&self) -> (u64, u64) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { worker_shared, .. } = self;
            (
                worker_shared.2.parks.load(Ordering::Relaxed),
                worker_shared.2.wakes.load(Ordering::Relaxed),
            )
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Self = self;
            (0, 0)
        }
    }

    /// Returns total preroll frames decoded and discarded while advancing from a keyframe to a seek target PTS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Preroll frames discarded during seek catch-up.
    #[must_use]
    pub fn seek_preroll_frames_discarded(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { worker_shared, .. } = self;
            safe_rwlock_read(&worker_shared.0).map_or(
                0,
                |guard: RwLockReadGuard<'_, VideoWorkerShared>| {
                    guard.get_seek_preroll_frames_discarded()
                },
            )
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                wasm_preroll_discarded,
                ..
            } = self;
            *wasm_preroll_discarded
        }
    }

    /// Returns the last worker decode error, if any occurred.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pipeline reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Error message when present.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { worker_shared, .. } = self;
            safe_rwlock_read(&worker_shared.0).and_then(
                |guard: RwLockReadGuard<'_, VideoWorkerShared>| {
                    let VideoWorkerShared { last_error, .. } = &*guard;
                    last_error.clone()
                },
            )
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                wasm_last_error, ..
            } = self;
            wasm_last_error.clone()
        }
    }
}

/// Clean shutdown and background thread join on `Drop` for `VideoPlaybackPipeline`.
impl Drop for VideoPlaybackPipeline {
    /// Signals the background decode worker to exit, recycles buffered CPU frames, and joins the worker thread cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pipeline being dropped.
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                worker_shared,
                worker_handle,
                current_frame,
                pool,
                ..
            } = self;
            {
                let mut guard: RwLockWriteGuard<'_, VideoWorkerShared> = loop {
                    match safe_rwlock_write(&worker_shared.0) {
                        Some(acquired) => break acquired,
                        None => sleep(Duration::from_micros(VIDEO_WORKER_WAIT_POLL_INTERVAL_US)),
                    }
                };
                guard.set_shutdown(true);
                guard.get_mut_queue().clear_and_recycle(pool);
                worker_shared
                    .1
                    .store(VIDEO_FAST_HOLD_NONE, Ordering::Release);
            }
            Self::wake_worker(worker_shared, worker_handle.as_ref());
            if let Some(handle) = worker_handle.take() {
                let _: Result<(), Box<dyn Any + Send>> = handle.join();
            }
            if let Some(frame) = current_frame.take() {
                pool.recycle_decoded_frame(frame);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                wasm_queue,
                current_frame,
                pool,
                ..
            } = self;
            wasm_queue.clear_and_recycle(pool);
            if let Some(frame) = current_frame.take() {
                pool.recycle_decoded_frame(frame);
            }
        }
    }
}
