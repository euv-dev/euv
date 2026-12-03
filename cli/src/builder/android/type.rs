use super::*;

/// Callback signature writing a square PNG application icon at the requested pixel dimension.
pub type MobileIconWriter<'a> = dyn Fn(&Path, u32) -> io::Result<()> + 'a;
