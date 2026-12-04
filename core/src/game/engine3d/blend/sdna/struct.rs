use super::*;

/// Parsed Blender `DNA1` SDNA schema table mapping struct indices and field names to byte offsets.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct BlendSdnaTable {
    /// Pointer width in bytes (`4` or `8`) for the source `.blend` archive.
    #[get(type(copy))]
    pub(crate) pointer_size_bytes: u8,
    /// True when the source `.blend` archive encodes numbers in little-endian order.
    #[get(type(copy))]
    pub(crate) is_little_endian: bool,
    /// Total number of SDNA struct definitions indexed in this table.
    #[get(type(copy))]
    pub(crate) struct_count: usize,
}
