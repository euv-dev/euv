/// Page title for `/kit-gallery`.
pub(crate) const KIT_TITLE: &str = "Enterprise UI Kit Gallery";
/// Page subtitle for `/kit-gallery`.
pub(crate) const KIT_SUBTITLE: &str = "Zero-boilerplate declarative page assembled 100% from euv-ui v0.58.0 forms_kit, layout_kit, and data_kit primitives across all 34 themes.";
/// Eyebrow badge text for `/kit-gallery`.
pub(crate) const KIT_EYEBROW: &str = "ENTERPRISE COMPONENT KITS";
/// Version/theme badge text for `/kit-gallery`.
pub(crate) const KIT_BADGE: &str = "25 New Widgets";
/// Section 1 title (Forms & Pickers).
pub(crate) const KIT_SEC_FORMS_TITLE: &str = "Validated Forms & Pickers";
/// Section 1 subtitle.
pub(crate) const KIT_SEC_FORMS_SUB: &str = "Multi-field EuvFormValidator + EuvFormField, dual-endpoint EuvDateRangePicker, EuvRangeSlider, and queued EuvFileUpload.";
/// Section 2 title (Selectors & Inputs).
pub(crate) const KIT_SEC_SELECTORS_TITLE: &str = "Enterprise Selectors & Smart Inputs";
/// Section 2 subtitle.
pub(crate) const KIT_SEC_SELECTORS_SUB: &str = "EuvMultiSelect, EuvRichSelect, hierarchical EuvCascader, dual-pane EuvTransfer, EuvAutocomplete, EuvSearchBar, and EuvMentionInput.";
/// Section 3 title (Layout & Watermark).
pub(crate) const KIT_SEC_LAYOUT_TITLE: &str = "Adaptive Layout & Watermark";
/// Section 3 subtitle.
pub(crate) const KIT_SEC_LAYOUT_SUB: &str = "Draggable EuvSplitPane, multi-lane EuvMasonry, and non-interactive diagonal EuvWatermark overlay.";
/// Section 4 title (Data Grid, Kanban & Inspector).
pub(crate) const KIT_SEC_DATA_TITLE: &str = "Data Grid, Kanban Board & Property Inspector";
/// Section 4 subtitle.
pub(crate) const KIT_SEC_DATA_SUB: &str = "Sortable/filterable/selectable EuvDataGrid, WIP-tracked EuvKanbanBoard, and typed EuvPropertyInspector.";
/// Section 5 title (Feedback, Notifications & Guided Tour).
pub(crate) const KIT_SEC_FEEDBACK_TITLE: &str =
    "Descriptions, Results, Empty States, Notifications & Tour";
/// Section 5 subtitle.
pub(crate) const KIT_SEC_FEEDBACK_SUB: &str = "Structured EuvDescriptions, EuvResult, EuvEmptyState, interactive EuvNotificationCenter, and Escape-dismissible EuvTour.";
/// Button label validating form fields.
pub(crate) const KIT_BTN_VALIDATE: &str = "Validate Form";
/// Button label launching the interactive guided tour.
pub(crate) const KIT_BTN_START_TOUR: &str = "Start Guided Tour";
/// Button label on empty-state CTA.
pub(crate) const KIT_BTN_CREATE_ITEM: &str = "Create First Asset";
/// Button label on result primary action.
pub(crate) const KIT_BTN_VIEW_REPORT: &str = "Open Audit Summary";
/// Field key for validated email.
pub(crate) const KIT_FIELD_EMAIL_KEY: &str = "workspace_email";
/// Field label for validated email.
pub(crate) const KIT_FIELD_EMAIL_LABEL: &str = "Release Contact Email";
/// Field hint for validated email.
pub(crate) const KIT_FIELD_EMAIL_HINT: &str = "Validated with EuvValidationRule::Required + Email";
/// Initial valid email value.
pub(crate) const KIT_FIELD_EMAIL_INIT: &str = "release@euv.dev";
/// Field key for validated project slug.
pub(crate) const KIT_FIELD_SLUG_KEY: &str = "project_slug";
/// Field label for validated project slug.
pub(crate) const KIT_FIELD_SLUG_LABEL: &str = "Workspace Slug";
/// Field hint for validated project slug.
pub(crate) const KIT_FIELD_SLUG_HINT: &str = "Minimum 4 characters with euv- prefix";
/// Initial valid slug value.
pub(crate) const KIT_FIELD_SLUG_INIT: &str = "euv-studio";
/// Pattern prefix for workspace slug validation.
pub(crate) const KIT_SLUG_PREFIX: &str = "euv-";
/// Pattern error message for workspace slug validation.
pub(crate) const KIT_SLUG_PATTERN_ERR: &str = "Slug must start with euv-";
/// Card title for DateRangePicker + RangeSlider.
pub(crate) const KIT_CARD_PICKERS_TITLE: &str = "Date & Range Pickers";
/// Card title for FileUpload.
pub(crate) const KIT_CARD_UPLOAD_TITLE: &str = "Queued File Upload";
/// Upload dropzone prompt text.
pub(crate) const KIT_UPLOAD_PROMPT: &str = "Drop .glb, .rs, or .png release assets here";
/// Upload item 1 ID.
pub(crate) const KIT_FILE_1_ID: &str = "asset-1";
/// Upload item 1 name.
pub(crate) const KIT_FILE_1_NAME: &str = "city_scene.euvpak";
/// Upload item 2 ID.
pub(crate) const KIT_FILE_2_ID: &str = "asset-2";
/// Upload item 2 name.
pub(crate) const KIT_FILE_2_NAME: &str = "ocean_lut.bin";
/// Multi-select placeholder.
pub(crate) const KIT_MULTI_PLACEHOLDER: &str = "Choose target platforms";
/// Rich select placeholder.
pub(crate) const KIT_RICH_PLACEHOLDER: &str = "Select render backend";
/// Cascader placeholder.
pub(crate) const KIT_CASCADER_PLACEHOLDER: &str = "Select deployment cluster";
/// Autocomplete placeholder.
pub(crate) const KIT_AUTO_PLACEHOLDER: &str = "Filter euv-ui components...";
/// Search bar placeholder.
pub(crate) const KIT_SEARCH_PLACEHOLDER: &str = "Quick search kits...";
/// Search bar shortcut keycap.
pub(crate) const KIT_SEARCH_SHORTCUT: &str = "Cmd+K";
/// Mention input placeholder.
pub(crate) const KIT_MENTION_PLACEHOLDER: &str = "Type @ to mention a reviewer...";
/// Initial mention input text.
pub(crate) const KIT_MENTION_INIT: &str = "Ready for review by @alice ";
/// Transfer left pane title.
pub(crate) const KIT_TRANSFER_SRC: &str = "Available Kits";
/// Transfer right pane title.
pub(crate) const KIT_TRANSFER_DST: &str = "Enabled in App";
/// Watermark tiled label.
pub(crate) const KIT_WATERMARK_TEXT: &str = "EUV 0.56 PREVIEW";
/// Watermark preview card title.
pub(crate) const KIT_WATERMARK_CARD_TITLE: &str = "Protected Preview Surface";
/// Watermark preview card body.
pub(crate) const KIT_WATERMARK_CARD_SUB: &str =
    "Diagonal EuvWatermark renders with PointerEvents::None and WCAG-safe alpha.";
/// Split pane left card title.
pub(crate) const KIT_SPLIT_LEFT_TITLE: &str = "Primary Pane (Drag Gutter)";
/// Split pane left card subtitle.
pub(crate) const KIT_SPLIT_LEFT_SUB: &str =
    "Supports pointer drag, arrow nudging, and double-click 50% reset.";
/// Split pane right card title.
pub(crate) const KIT_SPLIT_RIGHT_TITLE: &str = "Secondary Inspector Pane";
/// Split pane right card subtitle.
pub(crate) const KIT_SPLIT_RIGHT_SUB: &str =
    "Clamps cleanly between 20% and 80% with zero overflow.";
/// Masonry card 1 title.
pub(crate) const KIT_MASONRY_1_TITLE: &str = "Zero-CSS Styling";
/// Masonry card 1 subtitle.
pub(crate) const KIT_MASONRY_1_SUB: &str = "Typed Rust style! tokens compiled ahead of time.";
/// Masonry card 2 title.
pub(crate) const KIT_MASONRY_2_TITLE: &str = "34 Theme Parity";
/// Masonry card 2 subtitle.
pub(crate) const KIT_MASONRY_2_SUB: &str =
    "17 schemes x Light/Dark with automatic WCAG AA >= 4.5:1 foreground resolution.";
/// Masonry card 3 title.
pub(crate) const KIT_MASONRY_3_TITLE: &str = "Direct OS Rendering";
/// Masonry card 3 subtitle.
pub(crate) const KIT_MASONRY_3_SUB: &str =
    "Metal, Vulkan, DirectX 12, WebGPU, Software, and Terminal.";
/// Result headline text.
pub(crate) const KIT_RESULT_TITLE: &str = "v0.58.0 Assembly Verified";
/// Result subtitle text.
pub(crate) const KIT_RESULT_SUB: &str =
    "All 8 Wave-1 kits and scene studio components passed clippy and WCAG contrast audits.";
/// Empty state headline text.
pub(crate) const KIT_EMPTY_TITLE: &str = "No Archived Releases";
/// Empty state description text.
pub(crate) const KIT_EMPTY_DESC: &str =
    "Archived OTA bundles appear here once promoted from canary.";
/// Notifications panel title.
pub(crate) const KIT_NOTIF_TITLE: &str = "Release Activity Center";
/// Inspector panel title.
pub(crate) const KIT_INSPECTOR_TITLE: &str = "Component Inspector";
/// Descriptions panel title.
pub(crate) const KIT_DESC_TITLE: &str = "Kit Coverage Metadata";
/// Card label for selectors column 1.
pub(crate) const KIT_CARD_SELECTORS_1: &str = "MultiSelect & RichSelect";
/// Card label for selectors column 2.
pub(crate) const KIT_CARD_SELECTORS_2: &str = "Cascader & Smart Inputs";
/// Card label for transfer pane.
pub(crate) const KIT_CARD_TRANSFER_TITLE: &str = "Feature Transfer Shuttle";
/// Platform option labels for `EuvMultiSelect`.
pub(crate) const KIT_PLATFORMS: [&str; 5] = ["macOS", "Web WASM", "iOS", "Android", "Linux"];
/// Autocomplete suggestion catalog.
pub(crate) const KIT_SUGGESTIONS: [&str; 6] = [
    "EuvDataGrid",
    "EuvKanbanBoard",
    "EuvStreamingMarkdown",
    "EuvRaytraceViewport",
    "EuvFluidViewport",
    "EuvPropertyInspector",
];
/// Tour step 1 title.
pub(crate) const KIT_TOUR_1_TITLE: &str = "1. Validated Form Kits";
/// Tour step 1 description.
pub(crate) const KIT_TOUR_1_DESC: &str =
    "Bind EuvFormValidator to multiple EuvFormField inputs for instant rule-based feedback.";
/// Tour step 1 target badge.
pub(crate) const KIT_TOUR_1_TARGET: &str = "Forms & Pickers";
/// Tour step 2 title.
pub(crate) const KIT_TOUR_2_TITLE: &str = "2. Enterprise Data & Boards";
/// Tour step 2 description.
pub(crate) const KIT_TOUR_2_DESC: &str =
    "Sort, filter, paginate EuvDataGrid rows and move cards across EuvKanbanBoard WIP columns.";
/// Tour step 2 target badge.
pub(crate) const KIT_TOUR_2_TARGET: &str = "Data & Kanban";
/// Tour step 3 title.
pub(crate) const KIT_TOUR_3_TITLE: &str = "3. Real-Time 3D & Fluid Engines";
/// Tour step 3 description.
pub(crate) const KIT_TOUR_3_DESC: &str = "Jump to /game3d, /blender, or /water to test live 3D PBR, streaming assets, and fluid physics.";
/// Tour step 3 target badge.
pub(crate) const KIT_TOUR_3_TARGET: &str = "3D & Blender";
/// Cascader key for Americas region.
pub(crate) const KIT_CASC_AMERICAS: &str = "americas";
/// Cascader key for US West cluster.
pub(crate) const KIT_CASC_US_WEST: &str = "us-west";
/// Cascader key for SFO Metal-A node.
pub(crate) const KIT_CASC_SFO_A: &str = "sfo-a";
/// Shared Verified status label across Kanban and DataGrid.
pub(crate) const KIT_STATUS_VERIFIED: &str = "Verified";
/// Module key and label for forms_kit.
pub(crate) const KIT_MOD_FORMS: &str = "forms_kit";
/// Module key and label for data_kit.
pub(crate) const KIT_MOD_DATA: &str = "data_kit";
/// Module key and label for raytrace.
pub(crate) const KIT_MOD_RAYTRACE: &str = "raytrace";
/// Rich select backend key for Metal.
pub(crate) const KIT_BACKEND_METAL: &str = "metal";
/// Transfer item key for forms kit.
pub(crate) const KIT_XFER_FORMS: &str = "forms";
/// Mention candidate identifier for Alice Chen.
pub(crate) const KIT_MENTION_ALICE_ID: &str = "alice";
/// Mention candidate display name for Alice Chen.
pub(crate) const KIT_MENTION_ALICE_NAME: &str = "Alice Chen";
/// Mention candidate role for Alice Chen.
pub(crate) const KIT_MENTION_ALICE_ROLE: &str = "Graphics Lead";
/// Mention candidate avatar initials for Alice Chen.
pub(crate) const KIT_MENTION_ALICE_AVATAR: &str = "AC";
/// Mention candidate identifier for Bob Lin.
pub(crate) const KIT_MENTION_BOB_ID: &str = "bob";
/// Mention candidate display name for Bob Lin.
pub(crate) const KIT_MENTION_BOB_NAME: &str = "Bob Lin";
/// Mention candidate role for Bob Lin.
pub(crate) const KIT_MENTION_BOB_ROLE: &str = "UI Architecture";
/// Mention candidate avatar initials for Bob Lin.
pub(crate) const KIT_MENTION_BOB_AVATAR: &str = "BL";
/// Mention candidate identifier for Euv CI bot.
pub(crate) const KIT_MENTION_BOT_ID: &str = "euv-bot";
/// Mention candidate display name for Euv CI bot.
pub(crate) const KIT_MENTION_BOT_NAME: &str = "Euv CI";
/// Mention candidate role for Euv CI bot.
pub(crate) const KIT_MENTION_BOT_ROLE: &str = "Release Auditor";
/// Mention candidate avatar initials for Euv CI bot.
pub(crate) const KIT_MENTION_BOT_AVATAR: &str = "CI";
