#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
mod linux;
#[cfg(target_env = "ohos")]
mod ohos;
mod output_worker;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(any(test, target_os = "android"))]
mod android;

#[cfg(target_os = "android")]
pub(crate) use android::NativePcmSink;
#[cfg(test)]
pub(crate) use android::aaudio_write_result;
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) use linux::NativePcmSink;
#[cfg(all(test, target_os = "linux", not(target_env = "ohos")))]
pub(crate) use linux::{
    ALSA_EAGAIN, ALSA_EINVAL, ALSA_EIO, AlsaPcmApi, resolve_symbol, sanitize_sample,
};
#[cfg(target_env = "ohos")]
pub(crate) use ohos::NativePcmSink;
pub(crate) use output_worker::PcmOutputWorker;
#[cfg(target_os = "windows")]
pub(crate) use windows::NativePcmSink;

use super::*;
