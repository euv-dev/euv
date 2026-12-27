use super::*;

/// Transcript formatting style requested from [`LocalSttModel`].
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum SttTranscriptStyle {
    /// Clean punctuated output with filler disfluencies removed (default).
    #[default]
    Clean,
    /// Verbatim transcription preserving spoken phrasing and disfluencies.
    Verbatim,
}
