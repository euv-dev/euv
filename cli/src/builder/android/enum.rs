use super::*;

/// Android device form factor supported by the native APK builder.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum AndroidTargetKind {
    /// Standard Android smartphone or tablet native host (`EuvShowcase.apk`).
    #[default]
    Phone,
    /// Android Wear OS standalone smartwatch host (`EuvShowcaseWearOS.apk`).
    WearOs,
}

/// Android native CPU ABI supported by the NDK compilation pipeline.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum AndroidAbi {
    /// 64-bit ARM (`arm64-v8a` / `aarch64-linux-android`).
    #[default]
    Arm64V8a,
    /// 32-bit ARMv7-A (`armeabi-v7a` / `armv7-linux-androideabi`).
    ArmeabiV7a,
    /// 64-bit x86 (`x86_64` / `x86_64-linux-android`).
    X86_64,
}
