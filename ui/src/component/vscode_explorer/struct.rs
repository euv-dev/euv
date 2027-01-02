use super::*;

/// Resolved VS Code Explorer color palette loaded from the user's active VS Code color theme (defaulting to Eva Light Bold / Eva Dark Bold).
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct VscodeExplorerPalette {
    /// Sidebar background (`sideBar.background`).
    #[get(type(copy))]
    pub(crate) sidebar_bg: Color,
    /// Section header background (`sideBarSectionHeader.background`).
    #[get(type(copy))]
    pub(crate) section_bg: Color,
    /// Hairline border and indent guide stroke (`tree.indentGuidesStroke`).
    #[get(type(copy))]
    pub(crate) border: Color,
    /// Default file/folder label foreground (`sideBar.foreground`).
    #[get(type(copy))]
    pub(crate) row_fg: Color,
    /// Section header foreground (`sideBarSectionHeader.foreground`).
    #[get(type(copy))]
    pub(crate) section_fg: Color,
    /// Secondary muted parent path foreground.
    #[get(type(copy))]
    pub(crate) muted_fg: Color,
    /// Disclosure chevron stroke color (`icon.foreground`).
    #[get(type(copy))]
    pub(crate) chevron_fg: Color,
    /// Row hover highlight wash (`list.hoverBackground` pre-blended over `sidebar_bg`).
    #[get(type(copy))]
    pub(crate) hover_bg: Color,
    /// Active selected row background (`list.activeSelectionBackground` pre-blended).
    #[get(type(copy))]
    pub(crate) active_bg: Color,
    /// Active selected row foreground (`list.activeSelectionForeground`).
    #[get(type(copy))]
    pub(crate) active_fg: Color,
    /// Selected inactive rounded bar fill (`list.inactiveSelectionBackground`).
    #[get(type(copy))]
    pub(crate) inactive_sel_bg: Color,
    /// Vertical 1px tree indentation guide color (`tree.indentGuidesStroke`).
    #[get(type(copy))]
    pub(crate) indent_guide: Color,
    /// Git added file color (`gitDecoration.addedResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_added: Color,
    /// Git untracked file color (`gitDecoration.untrackedResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_untracked: Color,
    /// Git unstaged modified color (`gitDecoration.modifiedResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_modified: Color,
    /// Git staged modified color (`gitDecoration.stageModifiedResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_stage_modified: Color,
    /// Git deleted color (`gitDecoration.deletedResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_deleted: Color,
    /// Git renamed color (`gitDecoration.renamedResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_renamed: Color,
    /// Git conflicting color (`gitDecoration.conflictingResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_conflicting: Color,
    /// Git ignored dimmed color (`gitDecoration.ignoredResourceForeground`).
    #[get(type(copy))]
    pub(crate) git_ignored: Color,
}

/// One theme tier (Dark root or `light` override) parsed from a VS Code `*-icon-theme.json` manifest.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct VscodeIconManifestTier {
    /// Default file icon definition ID.
    pub(crate) file: Option<String>,
    /// Default collapsed folder icon definition ID.
    pub(crate) folder: Option<String>,
    /// Default expanded folder icon definition ID.
    pub(crate) folder_expanded: Option<String>,
    /// Default collapsed workspace root folder icon definition ID.
    pub(crate) root_folder: Option<String>,
    /// Default expanded workspace root folder icon definition ID.
    pub(crate) root_folder_expanded: Option<String>,
    /// Lowercased folder name to collapsed icon definition ID map.
    pub(crate) folder_names: HashMap<String, String>,
    /// Lowercased folder name to expanded icon definition ID map.
    pub(crate) folder_names_expanded: HashMap<String, String>,
    /// Lowercased file extension (including compound extensions like `d.ts`) to icon ID map.
    pub(crate) file_extensions: HashMap<String, String>,
    /// Lowercased exact filename to icon definition ID map.
    pub(crate) file_names: HashMap<String, String>,
    /// Lowercased VS Code language ID to icon definition ID map.
    pub(crate) language_ids: HashMap<String, String>,
}

/// Loaded VS Code file icon theme (e.g. `vscode-icons-team.vscode-icons`) supporting full extension resolution and SVG icon paths.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct VscodeIconTheme {
    /// Active VS Code icon theme identifier (e.g. `"vscode-icons"`).
    pub(crate) theme_id: String,
    /// Map from manifest `iconDefinitions` key to resolved absolute `.svg` file path.
    pub(crate) icon_definitions: HashMap<String, PathBuf>,
    /// Root (Dark) icon mapping tier.
    pub(crate) dark: VscodeIconManifestTier,
    /// Optional `light` icon mapping override tier.
    pub(crate) light: Option<VscodeIconManifestTier>,
    /// Lowercased file extension to VS Code `languageId` lookup table.
    pub(crate) ext_to_language_id: HashMap<String, String>,
    /// Lowercased exact filename to VS Code `languageId` lookup table.
    pub(crate) filename_to_language_id: HashMap<String, String>,
    /// Optional in-memory SVG payload table keyed by normalized path or SVG basename for zero-disk rendering across native, Web, and `guest-wasm`.
    pub(crate) inline_svgs: HashMap<String, Arc<Vec<u8>>>,
}

/// Cached straight-RGBA8 rasterized SVG icon ready for zero-copy `DrawCommand::SharedImage` blitting.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct VscodeRasterIcon {
    /// Physical pixel width.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Physical pixel height.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Shared straight-RGBA8 pixel buffer (`width * height * 4`).
    pub(crate) pixels: Arc<Vec<u8>>,
}

/// Flattened visible row rendered by `EuvVscodeExplorer` matching VS Code's Explorer tree structure.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct EuvVscodeExplorerRow {
    /// Workspace-relative POSIX path used as unique click and selection key.
    pub(crate) rel_path: String,
    /// Clean file or folder basename displayed on the row.
    pub(crate) display_name: String,
    /// Optional muted parent directory path displayed under matched files during filtering.
    pub(crate) parent_dir: String,
    /// Zero-based visual indentation depth.
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Whether this row represents a directory.
    #[get(type(copy))]
    pub(crate) is_dir: bool,
    /// Whether this directory row is currently expanded.
    #[get(type(copy))]
    pub(crate) is_expanded: bool,
    /// Active or propagated Git decoration status for this entry.
    #[get(type(copy))]
    pub(crate) git_status: VscodeGitStatus,
}

/// Decoded embedded official `vscode-icons` bundle holding the parsed theme, raw manifest JSON, and zero-copy byte ranges for all 1,664 SVG payloads.
#[derive(Clone, Data, Debug)]
pub struct EmbeddedVscodeIconsBundle {
    /// Parsed `VscodeIconTheme` containing all `iconDefinitions`, `light` overrides, and VS Code language mappings.
    pub(crate) theme: Arc<VscodeIconTheme>,
    /// Raw UTF-8 `vsicons-icon-theme.json` manifest extracted from the compiled-in bundle.
    pub(crate) manifest_json: String,
    /// Shared decompressed `EVIC` payload buffer backing zero-copy SVG slice lookups.
    pub(crate) raw_payload: Arc<Vec<u8>>,
    /// Map from SVG basename (e.g. `"file_type_rust.svg"`) to `(start, end)` byte offsets inside `raw_payload`.
    pub(crate) svg_by_name: HashMap<String, (usize, usize)>,
    /// Virtual icons directory root anchoring manifest relative paths (`<root>/icons`).
    pub(crate) icons_dir: PathBuf,
}

/// Typed streaming JSON deserialization record for one `iconDefinitions` entry in a VS Code icon manifest.
#[derive(Default, Deserialize)]
pub(crate) struct RawVscodeIconDef {
    /// Relative `.svg` icon path within the icon theme extension.
    #[serde(default, rename = "iconPath")]
    pub(crate) icon_path: Option<String>,
}

/// Typed streaming JSON deserialization record for the optional `light` override tier of a VS Code icon manifest.
#[derive(Default, Deserialize)]
pub(crate) struct RawVscodeIconTier {
    /// Default file icon definition ID.
    #[serde(default)]
    pub(crate) file: Option<String>,
    /// Default collapsed folder icon definition ID.
    #[serde(default)]
    pub(crate) folder: Option<String>,
    /// Default expanded folder icon definition ID.
    #[serde(default, rename = "folderExpanded")]
    pub(crate) folder_expanded: Option<String>,
    /// Default collapsed workspace root folder icon definition ID.
    #[serde(default, rename = "rootFolder")]
    pub(crate) root_folder: Option<String>,
    /// Default expanded workspace root folder icon definition ID.
    #[serde(default, rename = "rootFolderExpanded")]
    pub(crate) root_folder_expanded: Option<String>,
    /// Folder name to collapsed icon definition ID map.
    #[serde(default, rename = "folderNames")]
    pub(crate) folder_names: HashMap<String, String>,
    /// Folder name to expanded icon definition ID map.
    #[serde(default, rename = "folderNamesExpanded")]
    pub(crate) folder_names_expanded: HashMap<String, String>,
    /// File extension to icon definition ID map.
    #[serde(default, rename = "fileExtensions")]
    pub(crate) file_extensions: HashMap<String, String>,
    /// Exact filename to icon definition ID map.
    #[serde(default, rename = "fileNames")]
    pub(crate) file_names: HashMap<String, String>,
    /// VS Code language ID to icon definition ID map.
    #[serde(default, rename = "languageIds")]
    pub(crate) language_ids: HashMap<String, String>,
}

/// Typed streaming JSON deserialization record for a complete VS Code `*-icon-theme.json` manifest.
#[derive(Default, Deserialize)]
pub(crate) struct RawVscodeIconManifest {
    /// Map from icon definition ID to relative `iconPath` descriptor.
    #[serde(default, rename = "iconDefinitions")]
    pub(crate) icon_definitions: HashMap<String, RawVscodeIconDef>,
    /// Root dark default file icon definition ID.
    #[serde(default)]
    pub(crate) file: Option<String>,
    /// Root dark default collapsed folder icon definition ID.
    #[serde(default)]
    pub(crate) folder: Option<String>,
    /// Root dark default expanded folder icon definition ID.
    #[serde(default, rename = "folderExpanded")]
    pub(crate) folder_expanded: Option<String>,
    /// Root dark default collapsed root folder icon definition ID.
    #[serde(default, rename = "rootFolder")]
    pub(crate) root_folder: Option<String>,
    /// Root dark default expanded root folder icon definition ID.
    #[serde(default, rename = "rootFolderExpanded")]
    pub(crate) root_folder_expanded: Option<String>,
    /// Root dark folder names map.
    #[serde(default, rename = "folderNames")]
    pub(crate) folder_names: HashMap<String, String>,
    /// Root dark expanded folder names map.
    #[serde(default, rename = "folderNamesExpanded")]
    pub(crate) folder_names_expanded: HashMap<String, String>,
    /// Root dark file extensions map.
    #[serde(default, rename = "fileExtensions")]
    pub(crate) file_extensions: HashMap<String, String>,
    /// Root dark exact file names map.
    #[serde(default, rename = "fileNames")]
    pub(crate) file_names: HashMap<String, String>,
    /// Root dark language IDs map.
    #[serde(default, rename = "languageIds")]
    pub(crate) language_ids: HashMap<String, String>,
    /// Optional light-theme override tier.
    #[serde(default)]
    pub(crate) light: Option<RawVscodeIconTier>,
}

/// Typed streaming JSON deserialization record for one `contributes.languages` entry in `package.json`.
#[derive(Default, Deserialize)]
pub(crate) struct RawVscodeLangEntry {
    /// Canonical VS Code language identifier.
    #[serde(default)]
    pub(crate) id: Option<String>,
    /// File extensions mapped to this language identifier.
    #[serde(default)]
    pub(crate) extensions: Vec<String>,
    /// Exact filenames mapped to this language identifier.
    #[serde(default)]
    pub(crate) filenames: Vec<String>,
}

/// Typed streaming JSON deserialization record for `contributes` in `package.json`.
#[derive(Default, Deserialize)]
pub(crate) struct RawVscodeContributes {
    /// Contributed VS Code language entries.
    #[serde(default)]
    pub(crate) languages: Vec<RawVscodeLangEntry>,
}

/// Typed streaming JSON deserialization record for a VS Code extension `package.json`.
#[derive(Default, Deserialize)]
pub(crate) struct RawVscodePackageJson {
    /// Extension contribution table.
    #[serde(default)]
    pub(crate) contributes: Option<RawVscodeContributes>,
}

/// Hierarchical file or directory tree node consumed by `EuvFileExplorer`.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct EuvFileTreeNode {
    /// Workspace-relative POSIX path uniquely identifying this file or folder.
    pub(crate) path: String,
    /// Display file or folder basename shown on the tree row.
    pub(crate) name: String,
    /// Whether this node represents a directory containing child entries.
    #[get(type(copy))]
    pub(crate) is_dir: bool,
    /// Git decoration status attached to this node (`Clean`, `Modified`, `Untracked`, `Added`, `Deleted`, `Renamed`, `Ignored`, etc.).
    #[get(type(copy))]
    pub(crate) git_status: VscodeGitStatus,
    /// Nested child file and directory nodes (empty for regular files).
    pub(crate) children: Vec<Self>,
}

/// Interactive VS Code-style File Explorer component with embedded 1,664-icon SVG rasterization, reactive expand/collapse, live filtering, Git badges, indent guides, and full Light/Dark theme token reactivity.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvFileExplorer {
    /// Root hierarchical file and folder nodes displayed in the Explorer tree.
    pub(crate) nodes: Vec<EuvFileTreeNode>,
    /// Active theme tokens driving 100% of container, toolbar, border, hover, selection, and Git badge colors.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional uppercase section header title displayed above the tree (defaults to `"EXPLORER"` when toolbar is shown).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) title: String,
    /// Optional controlled set of expanded directory paths (defaults to expanding top-level directories).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) expanded_dirs: Option<Signal<BTreeSet<String>>>,
    /// Optional controlled active selected file or folder path signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) selected_path: Option<Signal<String>>,
    /// Optional controlled live filename filter query signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) filter_query: Option<Signal<String>>,
    /// Optional placeholder string shown inside the live filter input.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) filter_placeholder: String,
    /// Whether to display the integrated live search/filter input bar.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) show_filter: bool,
    /// Whether to display the header toolbar with Expand All and Collapse All controls.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) show_toolbar: bool,
    /// Maximum scrollable tree viewport height in logical pixels (defaults to `360px` when `<= 0.0`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) max_height: f32,
    /// Optional outer container style overrides (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional callback invoked with the clicked node's relative path when selection changes.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_select: Option<EuvFileExplorerCallback>,
    /// Optional callback invoked with `(rel_path, now_expanded)` when a directory is toggled.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_dir: Option<EuvFileExplorerToggleCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
