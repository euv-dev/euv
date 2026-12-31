use super::*;

thread_local! {
    /// Active browser `SpeechRecognition` session retained while continuous STT is running.
    pub(crate) static WEB_SPEECH_SESSION: RefCell<Option<WebSpeechSession>> =
        const { RefCell::new(None) };
}
