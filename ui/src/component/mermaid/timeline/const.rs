/// Font size used for Gantt and Timeline titles.
pub(crate) const TL_TITLE_FONT: f32 = 13.5;
/// Font size used for Gantt section headings and Timeline period headers.
pub(crate) const TL_SECTION_FONT: f32 = 11.5;
/// Font size used for Gantt task labels and Timeline event cards.
pub(crate) const TL_ITEM_FONT: f32 = 11.0;
/// Font size used for Gantt axis ticks, bar tags, and GitGraph commit identifiers.
pub(crate) const TL_SMALL_FONT: f32 = 10.0;
/// Font size used for GitGraph commit tag badges.
pub(crate) const GIT_TAG_FONT: f32 = 9.5;
/// Font size used for GitGraph branch name pills.
pub(crate) const GIT_BRANCH_FONT: f32 = 11.0;
/// Maximum wrap width for Gantt task labels in the left gutter.
pub(crate) const GANTT_LABEL_WRAP_W: f32 = 240.0;
/// Minimum width of the Gantt bar timeline track in logical pixels.
pub(crate) const GANTT_TRACK_MIN_W: f32 = 380.0;
/// Minimum horizontal clearance between adjacent Gantt timeline header ticks.
pub(crate) const GANTT_TICK_MIN_GAP: f32 = 20.0;
/// Maximum wrap width for Timeline period headings and event cards.
pub(crate) const TIMELINE_COL_WRAP_W: f32 = 184.0;
/// Horizontal gap between adjacent Timeline columns.
pub(crate) const TIMELINE_COL_GAP: f32 = 22.0;
/// Vertical gap between stacked Timeline event cards.
pub(crate) const TIMELINE_ITEM_GAP: f32 = 10.0;
/// Horizontal corridor gap between consecutive Mindmap tree depth columns.
pub(crate) const MINDMAP_COL_GAP: f32 = 56.0;
/// Vertical gap between sibling Mindmap subtrees.
pub(crate) const MINDMAP_ROW_GAP: f32 = 14.0;
/// Minimum horizontal spacing between consecutive GitGraph commits.
pub(crate) const GIT_MIN_COMMIT_STEP: f32 = 68.0;
/// Default commit dot radius in GitGraph diagrams.
pub(crate) const GIT_COMMIT_RADIUS: f32 = 7.5;
/// Highlighted commit dot radius in GitGraph diagrams.
pub(crate) const GIT_COMMIT_HL_RADIUS: f32 = 9.5;
/// Label suffix rendered next to Gantt milestones.
pub(crate) const GANTT_MILESTONE_TAG: &str = "Milestone";
