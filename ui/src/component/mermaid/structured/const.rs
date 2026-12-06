/// Minimum horizontal gap between sibling class or ER boxes in the same layer.
pub(crate) const STRUCT_CROSS_GAP: f32 = 52.0;
/// Baseline vertical inter-layer gap between class or ER diagram rows.
pub(crate) const STRUCT_MAIN_GAP: f32 = 88.0;
/// Minimum port spacing on a class or ER box face so UML/crow's-foot markers never touch.
pub(crate) const STRUCT_PORT_MIN_SPACING: f32 = 24.0;
/// Maximum single-line wrap width for class members and ER attributes.
pub(crate) const STRUCT_MEMBER_WRAP_W: f32 = 260.0;
/// Maximum single-line wrap width for relationship labels.
pub(crate) const STRUCT_REL_LABEL_WRAP_W: f32 = 160.0;
/// Length of a UML hollow triangle marker in logical pixels.
pub(crate) const STRUCT_UML_TRI_LEN: f32 = 11.0;
/// Length of a UML composition/aggregation diamond marker in logical pixels.
pub(crate) const STRUCT_UML_DIAMOND_LEN: f32 = 13.0;
/// Total depth of an ER crow's-foot cardinality marker outside the entity perimeter.
pub(crate) const STRUCT_ER_MARKER_DEPTH: f32 = 16.0;
/// Token identifying primary-key ER attributes.
pub(crate) const STRUCT_ER_PK_TOKEN: &str = " PK";
/// Token identifying foreign-key ER attributes.
pub(crate) const STRUCT_ER_FK_TOKEN: &str = " FK";
/// Font size used for class and ER header titles.
pub(crate) const STRUCT_HEADER_FONT: f32 = 12.0;
/// Font size used for UML stereotypes.
pub(crate) const STRUCT_STEREO_FONT: f32 = 10.0;
/// Font size used for class members and ER attributes.
pub(crate) const STRUCT_MEMBER_FONT: f32 = 11.0;
/// Font size used for class and ER relationship pill labels.
pub(crate) const STRUCT_REL_FONT: f32 = 10.5;
/// ASCII vertical bar byte marking single-cardinality ticks in ER diagrams.
pub(crate) const STRUCT_ER_BYTE_BAR: u8 = b'|';
