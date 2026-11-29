#[cfg(target_arch = "x86_64")]
use super::*;

/// Process-wide cached runtime x86_64 CPUID and XCR0 probe verifying AVX2 and FMA support.
#[cfg(target_arch = "x86_64")]
pub(crate) static X86_AVX2_FMA_AVAILABLE: OnceLock<bool> = OnceLock::new();
