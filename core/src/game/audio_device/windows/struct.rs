use super::*;

/// Win32 `WAVEFORMATEX` layout for interleaved integer PCM.
#[repr(C)]
pub(crate) struct WaveFormatEx {
    pub(crate) format_tag: u16,
    pub(crate) channels: u16,
    pub(crate) samples_per_sec: u32,
    pub(crate) avg_bytes_per_sec: u32,
    pub(crate) block_align: u16,
    pub(crate) bits_per_sample: u16,
    pub(crate) size: u16,
}

/// Win32 `WAVEHDR` layout whose address remains stable until unprepared.
#[repr(C)]
pub(crate) struct WaveHeader {
    pub(crate) data: *mut c_void,
    pub(crate) buffer_length: u32,
    pub(crate) bytes_recorded: u32,
    pub(crate) user: usize,
    pub(crate) flags: u32,
    pub(crate) loops: u32,
    pub(crate) next: *mut WaveHeader,
    pub(crate) reserved: usize,
}

/// Owns one heap-stable PCM buffer and its prepared Win32 header.
pub(crate) struct WaveOutBuffer {
    pub(crate) data: Box<[u8; BUFFER_BYTES]>,
    pub(crate) header: Box<UnsafeCell<WaveHeader>>,
    pub(crate) prepared: bool,
}

/// Owns a nonblocking Windows WaveOut device and four stable submission buffers.
#[derive(Data)]
pub(crate) struct NativePcmSink {
    /// Opaque Win32 WaveOut handle.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) handle: *mut c_void,
    /// Heap-stable headers and PCM allocations.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) buffers: Vec<WaveOutBuffer>,
}
