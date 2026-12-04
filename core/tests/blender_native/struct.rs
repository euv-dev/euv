use super::*;

pub(super) struct SyntheticSdnaFieldSpec {
    pub(super) type_name: &'static str,
    pub(super) raw_name: &'static str,
}

pub(super) struct SyntheticSdnaStructSpec {
    pub(super) name: &'static str,
    pub(super) fields: Vec<SyntheticSdnaFieldSpec>,
}

pub(super) struct SyntheticBlendBlock {
    pub(super) code: [u8; 4],
    pub(super) addr: u64,
    pub(super) sdna_idx: u32,
    pub(super) count: usize,
    pub(super) payload: Vec<u8>,
}

pub(super) struct SyntheticBlendBuilder {
    pub(super) is_v5_large: bool,
    pub(super) version_tag: [u8; 3],
    pub(super) names: Vec<String>,
    pub(super) types: Vec<String>,
    pub(super) tlens: Vec<u16>,
    pub(super) structs: Vec<(u16, Vec<(u16, u16)>)>,
    pub(super) struct_idx_by_name: HashMap<String, u32>,
    pub(super) blocks: Vec<SyntheticBlendBlock>,
    pub(super) next_addr: u64,
}
