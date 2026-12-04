/// Safety cap on Blender `ListBase` traversal steps to prevent cyclic pointer loops.
pub(crate) const SDNA_LISTBASE_MAX_NODES: usize = 262_144;

/// Safety cap on `NAME`/`TYPE`/`STRC` table entries parsed from a `DNA1` schema block.
pub(crate) const SDNA_MAX_TABLE_ENTRIES: usize = 262_144;

/// SDNA field name for the head pointer of a Blender `ListBase`.
pub(crate) const SDNA_FIELD_FIRST: &str = "first";

/// SDNA field name for the next pointer of a Blender `Link` / `ID` node.
pub(crate) const SDNA_FIELD_NEXT: &str = "next";

/// SDNA field name for the embedded `ID` header inside Blender data-blocks.
pub(crate) const SDNA_FIELD_ID: &str = "id";

/// SDNA field name for the `name` string inside Blender `ID` / named structs.
pub(crate) const SDNA_FIELD_NAME: &str = "name";

/// SDNA C type name representing an untyped `void` pointer target.
pub(crate) const SDNA_TYPE_VOID: &str = "void";

/// SDNA C type name representing a generic Blender `Link` list node.
pub(crate) const SDNA_TYPE_LINK: &str = "Link";

/// Error returned when a `.blend` archive does not contain a `DNA1` schema block.
pub(crate) const ERR_SDNA_MISSING: &str = "blend: DNA1 SDNA schema block missing";

/// Error returned when a `DNA1` schema payload is truncated or structurally invalid.
pub(crate) const ERR_SDNA_MALFORMED: &str = "blend: malformed DNA1 SDNA schema block";
