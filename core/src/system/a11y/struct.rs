use super::*;

/// Declarative accessibility metadata attached to any retained `SceneNode`.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct A11yProps {
    /// Semantic assistive role.
    #[get(type(copy))]
    pub(crate) role: A11yRole,
    /// Primary accessible name spoken by screen readers.
    pub(crate) label: String,
    /// Supplemental usage hint or description.
    #[new(skip)]
    pub(crate) hint: String,
    /// Current human-readable value (e.g. input text or slider percentage).
    #[new(skip)]
    pub(crate) value: String,
    /// Checked or toggled state for checkboxes, switches, and toggle buttons.
    #[new(skip)]
    #[get(skip)]
    pub(crate) checked: Option<bool>,
    /// Whether the control is currently disabled.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Whether the subtree is hidden from assistive technology.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) hidden: bool,
    /// Live region announcement policy.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) live_region: A11yLiveRegion,
    /// Heading level (`1..=6`) when `role == A11yRole::Heading`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) heading_level: u8,
    /// Optional expanded/collapsed state for disclosures, accordions, comboboxes, and tree items.
    #[new(skip)]
    #[get(skip)]
    pub(crate) expanded: Option<bool>,
    /// Optional selected state for tabs, options, list items, and tree items.
    #[new(skip)]
    #[get(skip)]
    pub(crate) selected: Option<bool>,
    /// Whether this dialog or overlay traps keyboard focus as a modal surface.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) modal: bool,
    /// Whether this region is currently updating asynchronously (`aria-busy`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) busy: bool,
    /// Whether this input or control is read-only (`aria-readonly`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) readonly: bool,
    /// Whether this form field is required before submission (`aria-required`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) required: bool,
    /// Whether this form field currently holds an invalid value (`aria-invalid`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) invalid: bool,
    /// Optional minimum numeric value for range controls (`Slider`, `ProgressBar`, `SpinButton`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) value_min: Option<f32>,
    /// Optional maximum numeric value for range controls (`Slider`, `ProgressBar`, `SpinButton`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) value_max: Option<f32>,
    /// Optional current numeric value for range controls (`Slider`, `ProgressBar`, `SpinButton`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) value_now: Option<f32>,
    /// Optional 1-based position within a sibling set (`aria-posinset`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) pos_in_set: Option<u32>,
    /// Optional total count of items in a sibling set (`aria-setsize`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) set_size: Option<u32>,
    /// Optional target node controlled by this widget (`aria-controls`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) controls: Option<NodeId>,
    /// Optional target node providing extended description (`aria-describedby`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) described_by: Option<NodeId>,
}

/// Compiled snapshot node in the cross-platform `A11yTree`.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct A11yNode {
    /// Corresponding scene node identifier.
    #[get(type(copy))]
    pub(crate) id: NodeId,
    /// Resolved semantic accessibility properties.
    pub(crate) props: A11yProps,
    /// Laid-out screen bounds in logical coordinates.
    #[get(type(copy))]
    pub(crate) bounds: Rect,
    /// Whether this node currently holds keyboard focus.
    #[get(type(copy))]
    pub(crate) focused: bool,
    /// Ordered accessible child node handles.
    pub(crate) children: Vec<NodeId>,
}

/// Compiled semantic accessibility tree bridging `SceneTree` to OS screen readers.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct A11yTree {
    /// Root accessible node handle.
    #[get(type(copy))]
    pub(crate) root: NodeId,
    /// Flat preorder list of exposed accessible nodes.
    pub(crate) nodes: Vec<A11yNode>,
    /// Currently focused accessible node handle, if any.
    #[get(skip)]
    pub(crate) focused_id: Option<NodeId>,
}

/// Live accessibility announcement queued for VoiceOver, TalkBack, Narrator, Orca, or ARIA live regions.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct A11yAnnouncement {
    /// Spoken message text.
    pub(crate) message: String,
    /// Announcement priority level.
    #[get(type(copy))]
    pub(crate) politeness: A11yLiveRegion,
}

/// Host operating-system and browser accessibility preferences detected at runtime.
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct A11yPreferences {
    /// Whether the user enabled Reduce Motion at the OS or browser level.
    #[get(type(copy))]
    pub(crate) reduced_motion: bool,
    /// Whether the user enabled Increased Contrast / High Contrast mode.
    #[get(type(copy))]
    pub(crate) high_contrast: bool,
    /// Whether an assistive screen reader (VoiceOver, TalkBack, NVDA, Orca, Narrator) is active.
    #[get(type(copy))]
    pub(crate) screen_reader_active: bool,
    /// Preferred OS text scaling factor (`1.0` default, clamped to `0.5..=3.0`).
    #[get(type(copy))]
    pub(crate) font_scale: f32,
}

/// Incremental accessibility tree delta emitted between consecutive `A11yTree` snapshots.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct A11yTreeDiff {
    /// Newly exposed accessibility nodes.
    pub(crate) added: Vec<A11yNode>,
    /// Existing accessibility nodes whose properties, bounds, focus, or children changed.
    pub(crate) updated: Vec<A11yNode>,
    /// Scene node identifiers removed or hidden from the accessibility tree.
    pub(crate) removed: Vec<NodeId>,
    /// Present when keyboard/assistive focus moved to a new target (`Some(None)` on blur).
    #[get(skip)]
    pub(crate) focus_changed: Option<Option<NodeId>>,
    /// Automatic live-region announcements synthesized from new or updated `Polite`/`Assertive` nodes.
    pub(crate) live_announcements: Vec<A11yAnnouncement>,
}

/// Inbound assistive-technology action targeted at a specific scene node.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct A11yActionRequest {
    /// Target scene node identifier.
    #[get(type(copy))]
    pub(crate) target: NodeId,
    /// Semantic assistive action to perform on `target`.
    pub(crate) action: A11yAction,
}

/// Stateful incremental accessibility bridge emitter avoiding full-tree serialization on unchanged or minimally mutated frames.
#[derive(Clone, Debug, Default, Getter)]
pub struct A11yBridgeSync {
    /// Previously synchronized accessibility tree snapshot (`None` before first sync).
    #[get(skip)]
    pub(crate) snapshot: Option<A11yTree>,
    /// Number of initial full-tree bridge snapshots emitted.
    #[get(type(copy))]
    pub(crate) full_sync_count: u64,
    /// Number of O(delta) incremental JSON patch payloads emitted.
    #[get(type(copy))]
    pub(crate) incremental_patch_count: u64,
    /// Number of steady frames skipped with zero bridge serialization because no accessibility state changed.
    #[get(type(copy))]
    pub(crate) skipped_noop_frames: u64,
    /// Cumulative JSON byte savings compared against emitting full `to_bridge_json` payloads on incremental/no-op frames.
    #[get(type(copy))]
    pub(crate) bytes_saved_vs_full: u64,
}

/// Incremental DOM reconciliation plan emitted by `A11yTree::plan_dom_reconcile` for `#euv-a11y-root`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[derive(Clone, Debug, Default, Eq, Getter, PartialEq)]
pub(crate) struct A11yDomReconcilePlan {
    /// Node identifiers whose DOM mirror elements must be detached and removed from the mounted cache.
    #[get(pub(crate))]
    pub(crate) remove: Vec<NodeId>,
    /// Node identifiers requiring a newly created DOM mirror element (new nodes or tag-changed replacements).
    #[get(pub(crate))]
    pub(crate) create: Vec<NodeId>,
    /// Mounted node identifiers whose existing DOM mirror elements are patched in place without detaching focus.
    #[get(pub(crate))]
    pub(crate) patch_in_place: Vec<NodeId>,
    /// Container parents (`None` for `#euv-a11y-root`, `Some(id)` for mounted containers) requiring child-order reconciliation.
    #[get(pub(crate))]
    pub(crate) reorder_parents: Vec<Option<NodeId>>,
}
