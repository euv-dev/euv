use super::*;

/// Official OHAudio renderer write-data callback function pointer ABI.
pub(crate) type OhAudioWriteDataCallback = unsafe extern "C" fn(
    renderer: *mut OhAudioRenderer,
    user_data: *mut c_void,
    audio_data: *mut c_void,
    audio_data_size: i32,
) -> OhAudioDataCallbackResult;
