/// Uniform VS Code Explorer row height in logical pixels (`22px`).
pub const VSCODE_EXPLORER_ROW_HEIGHT: f32 = 22.0;

/// Base left padding for depth-0 rows in logical pixels (`8px`).
pub const VSCODE_EXPLORER_BASE_PAD_LEFT: f32 = 8.0;

/// Indentation step per nesting depth level in logical pixels (`12px`).
pub const VSCODE_EXPLORER_INDENT_STEP: f32 = 12.0;

/// Maximum indentation depth levels rendered before clamping horizontal drift.
pub const VSCODE_EXPLORER_MAX_INDENT_DEPTH: usize = 8;

/// Disclosure chevron and file/folder SVG icon square size in logical pixels (`16px`).
pub const VSCODE_EXPLORER_ICON_SIZE: f32 = 16.0;

/// Default HD physical pixel dimension used when rasterizing standalone VS Code SVG icons (`64px` 4x Retina HD).
pub const VSCODE_EXPLORER_ICON_RASTER_PX: u32 = 64;

/// Minimum physical pixel dimension used when rasterizing DPI-matched VS Code Explorer SVG icons (`16px`).
pub const VSCODE_EXPLORER_ICON_MIN_RASTER_PX: u32 = 16;

/// Maximum physical pixel dimension used when rasterizing DPI-matched VS Code Explorer SVG icons (`128px`).
pub const VSCODE_EXPLORER_ICON_MAX_RASTER_PX: u32 = 128;

/// VS Code Explorer label font size in logical pixels (`13px`).
pub const VSCODE_EXPLORER_FONT_SIZE: f32 = 13.0;

/// VS Code Explorer section header font size in logical pixels (`11px`).
pub const VSCODE_EXPLORER_HEADER_FONT_SIZE: f32 = 11.0;

/// Right-aligned Git badge letter font size in logical pixels (`11px`).
pub const VSCODE_EXPLORER_BADGE_FONT_SIZE: f32 = 11.0;

/// Diameter of the propagated Git modification dot on directory rows in logical pixels (`6px`).
pub const VSCODE_EXPLORER_DOT_SIZE: f32 = 6.0;

/// Opacity multiplier applied to icons of `.gitignore`-d files and directories (`0.55`).
pub const VSCODE_EXPLORER_IGNORED_ICON_ALPHA: f32 = 0.55;

/// Alpha byte applied to propagated directory Git dots for VS Code's soft appearance (`145`).
pub const VSCODE_EXPLORER_DOT_ALPHA: u8 = 145;

/// Corner radius of Explorer selection and hover row bars in logical pixels (`4px`).
pub const VSCODE_EXPLORER_ROW_RADIUS: f32 = 4.0;

/// Horizontal inset around each Explorer row highlight bar in logical pixels (`4px`).
pub const VSCODE_EXPLORER_ROW_INSET_X: f32 = 4.0;

/// Gap between disclosure chevron and file/folder SVG icon in logical pixels (`2px`).
pub const VSCODE_EXPLORER_CHEVRON_GAP: f32 = 2.0;

/// Gap between SVG icon and entry label in logical pixels (`6px`).
pub const VSCODE_EXPLORER_ICON_GAP: f32 = 6.0;

/// Reserved trailing width for the right-aligned Git badge letter or folder dot (`18px`).
pub const VSCODE_EXPLORER_BADGE_SLOT_W: f32 = 18.0;

/// Default VS Code icon theme identifier (`vscode-icons`).
pub const VSCODE_DEFAULT_ICON_THEME_ID: &str = "vscode-icons";

/// Default VS Code Light color theme display name (`Eva Light Bold`).
pub const VSCODE_DEFAULT_LIGHT_THEME_NAME: &str = "Eva Light Bold";

/// Default VS Code Dark color theme display name (`Eva Dark Bold`).
pub const VSCODE_DEFAULT_DARK_THEME_NAME: &str = "Eva Dark Bold";

/// Eva Light Bold `sideBar.background` (`#E1E4EB`).
pub const VSCODE_EVA_LIGHT_SIDEBAR_BG: u32 = 0xE1E4EB;

/// Eva Light Bold `sideBarSectionHeader.background` (`#EBEEF5`).
pub const VSCODE_EVA_LIGHT_SECTION_BG: u32 = 0xEBEEF5;

/// Eva Light Bold subtle border / indent guide (`#CED1D7`).
pub const VSCODE_EVA_LIGHT_BORDER: u32 = 0xCED1D7;

/// Eva Light Bold `sideBar.foreground` (`#5D5D5F`).
pub const VSCODE_EVA_LIGHT_FG: u32 = 0x5D5D5F;

/// Eva Light Bold muted foreground (`#626264`).
pub const VSCODE_EVA_LIGHT_MUTED: u32 = 0x626264;

/// Eva Light Bold `icon.foreground` (`#424242`).
pub const VSCODE_EVA_LIGHT_CHEVRON: u32 = 0x424242;

/// Eva Light Bold `list.hoverBackground` / `list.activeSelectionBackground` (`#0065FF` @ 20% alpha).
pub const VSCODE_EVA_LIGHT_HOVER_RGB: u32 = 0x0065FF;

/// Eva Light Bold `list.hoverBackground` alpha byte (`0x33`).
pub const VSCODE_EVA_LIGHT_HOVER_ALPHA: u8 = 0x33;

/// Eva Light Bold `list.inactiveSelectionBackground` (`#EDF0F7`).
pub const VSCODE_EVA_LIGHT_INACTIVE_SEL_BG: u32 = 0xEDF0F7;

/// Eva Light Bold `gitDecoration.addedResourceForeground` (`#83C654`).
pub const VSCODE_EVA_LIGHT_GIT_ADDED: u32 = 0x83C654;

/// Eva Light Bold `gitDecoration.untrackedResourceForeground` (`#3EC141`).
pub const VSCODE_EVA_LIGHT_GIT_UNTRACKED: u32 = 0x3EC141;

/// Eva Light Bold `gitDecoration.modifiedResourceForeground` (`#7C4DFF`).
pub const VSCODE_EVA_LIGHT_GIT_MODIFIED: u32 = 0x7C4DFF;

/// Eva Light Bold `gitDecoration.stageModifiedResourceForeground` (`#D73BD5`).
pub const VSCODE_EVA_LIGHT_GIT_STAGE_MODIFIED: u32 = 0xD73BD5;

/// Eva Light Bold `gitDecoration.deletedResourceForeground` (`#F14C4C`).
pub const VSCODE_EVA_LIGHT_GIT_DELETED: u32 = 0xF14C4C;

/// Eva Light Bold `gitDecoration.renamedResourceForeground` (`#00BEC4`).
pub const VSCODE_EVA_LIGHT_GIT_RENAMED: u32 = 0x00BEC4;

/// Eva Light Bold `gitDecoration.conflictingResourceForeground` (`#EC0000`).
pub const VSCODE_EVA_LIGHT_GIT_CONFLICTING: u32 = 0xEC0000;

/// Eva Light Bold `gitDecoration.ignoredResourceForeground` (`#A9A9AA`).
pub const VSCODE_EVA_LIGHT_GIT_IGNORED: u32 = 0xA9A9AA;

/// Eva Dark Bold `sideBar.background` (`#21252B`).
pub const VSCODE_EVA_DARK_SIDEBAR_BG: u32 = 0x21252B;

/// Eva Dark Bold `sideBarSectionHeader.background` (`#282C34`).
pub const VSCODE_EVA_DARK_SECTION_BG: u32 = 0x282C34;

/// Eva Dark Bold `tree.indentGuidesStroke` (`#454963`).
pub const VSCODE_EVA_DARK_BORDER: u32 = 0x454963;

/// Eva Dark Bold `sideBar.foreground` (`#8E99B1`).
pub const VSCODE_EVA_DARK_FG: u32 = 0x8E99B1;

/// Eva Dark Bold `list.activeSelectionForeground` (`#D7DAE0`).
pub const VSCODE_EVA_DARK_ACTIVE_FG: u32 = 0xD7DAE0;

/// Eva Dark Bold `sideBarSectionHeader.foreground` (`#9DA5B3`).
pub const VSCODE_EVA_DARK_SECTION_FG: u32 = 0x9DA5B3;

/// Eva Dark Bold `icon.foreground` (`#C5C5C5`).
pub const VSCODE_EVA_DARK_CHEVRON: u32 = 0xC5C5C5;

/// Eva Dark Bold `list.hoverBackground` / `list.activeSelectionBackground` (`#598DEF` @ 40% alpha).
pub const VSCODE_EVA_DARK_HOVER_RGB: u32 = 0x598DEF;

/// Eva Dark Bold `list.hoverBackground` alpha byte (`0x66`).
pub const VSCODE_EVA_DARK_HOVER_ALPHA: u8 = 0x66;

/// Eva Dark Bold `list.inactiveSelectionBackground` (`#30333D`).
pub const VSCODE_EVA_DARK_INACTIVE_SEL_BG: u32 = 0x30333D;

/// Eva Dark Bold `gitDecoration.addedResourceForeground` (`#98C379`).
pub const VSCODE_EVA_DARK_GIT_ADDED: u32 = 0x98C379;

/// Eva Dark Bold `gitDecoration.untrackedResourceForeground` (`#3EC141`).
pub const VSCODE_EVA_DARK_GIT_UNTRACKED: u32 = 0x3EC141;

/// Eva Dark Bold `gitDecoration.modifiedResourceForeground` (`#A78CFA`).
pub const VSCODE_EVA_DARK_GIT_MODIFIED: u32 = 0xA78CFA;

/// Eva Dark Bold `gitDecoration.stageModifiedResourceForeground` (`#D365E5`).
pub const VSCODE_EVA_DARK_GIT_STAGE_MODIFIED: u32 = 0xD365E5;

/// Eva Dark Bold `gitDecoration.deletedResourceForeground` (`#F14C4C`).
pub const VSCODE_EVA_DARK_GIT_DELETED: u32 = 0xF14C4C;

/// Eva Dark Bold `gitDecoration.renamedResourceForeground` (`#56B7C3`).
pub const VSCODE_EVA_DARK_GIT_RENAMED: u32 = 0x56B7C3;

/// Eva Dark Bold `gitDecoration.conflictingResourceForeground` (`#E51400`).
pub const VSCODE_EVA_DARK_GIT_CONFLICTING: u32 = 0xE51400;

/// Eva Dark Bold `gitDecoration.ignoredResourceForeground` (`#676E95`).
pub const VSCODE_EVA_DARK_GIT_IGNORED: u32 = 0x676E95;

/// Git badge letter for Modified and StagedModified files.
pub const VSCODE_GIT_BADGE_M: &str = "M";

/// Git badge letter for Added files.
pub const VSCODE_GIT_BADGE_A: &str = "A";

/// Git badge letter for Untracked files.
pub const VSCODE_GIT_BADGE_U: &str = "U";

/// Git badge letter for Deleted files.
pub const VSCODE_GIT_BADGE_D: &str = "D";

/// Git badge letter for Renamed files.
pub const VSCODE_GIT_BADGE_R: &str = "R";

/// Git badge letter for Conflicting files.
pub const VSCODE_GIT_BADGE_CONFLICT: &str = "!";

/// Compiled-in zlib-compressed complete official `vscode-icons` 13.0.0 bundle (`vsicons-icon-theme.json`, VS Code language mappings, and all 1,664 `.svg` icons).
pub const VSCODE_ICONS_BUNDLE_BYTES: &[u8] =
    include_bytes!("../../../assets/vscode_icons_bundle.bin");

/// Expected 4-byte magic header prefix (`"EVIC"`) of the embedded `vscode-icons` binary bundle.
pub const VSCODE_ICONS_BUNDLE_MAGIC: [u8; 4] = *b"EVIC";

/// Binary format version of the embedded `vscode-icons` bundle.
pub const VSCODE_ICONS_BUNDLE_VERSION: u32 = 1;

/// Total number of official `.svg` icon files packed into `VSCODE_ICONS_BUNDLE_BYTES`.
pub const VSCODE_ICONS_EXPECTED_SVG_COUNT: usize = 1664;

/// Default uppercase header title for `EuvFileExplorer`.
pub const VSCODE_EXPLORER_HEADER_TITLE: &str = "EXPLORER";

/// Default placeholder text for the `EuvFileExplorer` live filter input.
pub const VSCODE_EXPLORER_FILTER_PLACEHOLDER: &str = "Filter files...";

/// Empty-state text displayed when a filter query matches zero tree entries.
pub const VSCODE_EXPLORER_NO_MATCHES_LABEL: &str = "No matching files";

/// Toolbar button label expanding every directory node in `EuvFileExplorer`.
pub const VSCODE_EXPLORER_EXPAND_ALL_LABEL: &str = "Expand All";

/// Toolbar button label collapsing every directory node in `EuvFileExplorer`.
pub const VSCODE_EXPLORER_COLLAPSE_ALL_LABEL: &str = "Collapse All";

/// Default scrollable viewport height of `EuvFileExplorer` in logical pixels (`360px`).
pub const VSCODE_EXPLORER_DEFAULT_MAX_HEIGHT: f32 = 360.0;

/// Word `"Light"` used to locate paired Light/Dark color themes in a VS Code theme extension.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_WORD_LIGHT: &str = "Light";

/// Word `"Dark"` used to locate paired Light/Dark color themes in a VS Code theme extension.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_WORD_DARK: &str = "Dark";

/// Git porcelain rename arrow separator (`" -> "`).
pub(crate) const VSCODE_GIT_RENAME_ARROW: &str = " -> ";

/// Linux VS Code bundled built-in extensions path for language ID contributions.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_LINUX_BUILTIN_EXT_DIR: &str = "/usr/share/code/resources/app/extensions";

/// Environment variable storing the POSIX user home directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ENV_HOME: &str = "HOME";

/// Environment variable storing the Windows user home directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ENV_USERPROFILE: &str = "USERPROFILE";

/// Environment variable storing Windows roaming AppData directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ENV_APPDATA: &str = "APPDATA";

/// macOS VS Code user settings relative path under `$HOME`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_MAC_SETTINGS_REL: &str =
    "Library/Application Support/Code/User/settings.json";

/// Linux VS Code user settings relative path under `$HOME`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_LINUX_SETTINGS_REL: &str = ".config/Code/User/settings.json";

/// Windows VS Code user settings relative path under `%APPDATA%`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_WIN_SETTINGS_REL: &str = "Code/User/settings.json";

/// User VS Code extensions directory relative path under `$HOME`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_EXTENSIONS_DIR_REL: &str = ".vscode/extensions";

/// macOS VS Code bundled built-in extensions path for language ID contributions.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_MAC_BUILTIN_EXT_DIR: &str =
    "/Applications/Visual Studio Code.app/Contents/Resources/app/extensions";

/// Extension manifest filename (`package.json`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_PKG_JSON: &str = "package.json";

/// Settings key selecting the active VS Code file icon theme.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_ICON_THEME: &str = "workbench.iconTheme";

/// Settings key selecting the active VS Code workbench color theme.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_COLOR_THEME: &str = "workbench.colorTheme";

/// JSON key `contributes`.
pub(crate) const VSCODE_KEY_CONTRIBUTES: &str = "contributes";

/// JSON key `iconThemes`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_ICON_THEMES: &str = "iconThemes";

/// JSON key `themes`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_THEMES: &str = "themes";

/// JSON key `languages`.
pub(crate) const VSCODE_KEY_LANGUAGES: &str = "languages";

/// JSON key `extensions`.
pub(crate) const VSCODE_KEY_EXTENSIONS: &str = "extensions";

/// JSON key `filenames`.
pub(crate) const VSCODE_KEY_FILENAMES: &str = "filenames";

/// JSON key `id`.
pub(crate) const VSCODE_KEY_ID: &str = "id";

/// JSON key `label`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_LABEL: &str = "label";

/// JSON key `uiTheme`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_UI_THEME: &str = "uiTheme";

/// JSON key `path`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_KEY_PATH: &str = "path";

/// JSON key `colors`.
pub(crate) const VSCODE_KEY_COLORS: &str = "colors";

/// JSON key `iconDefinitions`.
pub(crate) const VSCODE_KEY_ICON_DEFS: &str = "iconDefinitions";

/// JSON key `iconPath`.
pub(crate) const VSCODE_KEY_ICON_PATH: &str = "iconPath";

/// JSON key `file`.
pub(crate) const VSCODE_KEY_FILE: &str = "file";

/// JSON key `folder`.
pub(crate) const VSCODE_KEY_FOLDER: &str = "folder";

/// JSON key `folderExpanded`.
pub(crate) const VSCODE_KEY_FOLDER_EXPANDED: &str = "folderExpanded";

/// JSON key `rootFolder`.
pub(crate) const VSCODE_KEY_ROOT_FOLDER: &str = "rootFolder";

/// JSON key `rootFolderExpanded`.
pub(crate) const VSCODE_KEY_ROOT_FOLDER_EXPANDED: &str = "rootFolderExpanded";

/// JSON key `folderNames`.
pub(crate) const VSCODE_KEY_FOLDER_NAMES: &str = "folderNames";

/// JSON key `folderNamesExpanded`.
pub(crate) const VSCODE_KEY_FOLDER_NAMES_EXPANDED: &str = "folderNamesExpanded";

/// JSON key `fileExtensions`.
pub(crate) const VSCODE_KEY_FILE_EXTENSIONS: &str = "fileExtensions";

/// JSON key `fileNames`.
pub(crate) const VSCODE_KEY_FILE_NAMES: &str = "fileNames";

/// JSON key `languageIds`.
pub(crate) const VSCODE_KEY_LANGUAGE_IDS: &str = "languageIds";

/// JSON key `light`.
pub(crate) const VSCODE_KEY_LIGHT: &str = "light";

/// VS Code `uiTheme` identifier for light themes (`vs`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_UI_THEME_LIGHT: &str = "vs";

/// Color key `sideBar.background`.
pub(crate) const VSCODE_COL_SIDEBAR_BG: &str = "sideBar.background";

/// Color key `sideBarSectionHeader.background`.
pub(crate) const VSCODE_COL_SECTION_BG: &str = "sideBarSectionHeader.background";

/// Color key `sideBar.foreground`.
pub(crate) const VSCODE_COL_SIDEBAR_FG: &str = "sideBar.foreground";

/// Color key `sideBarSectionHeader.foreground`.
pub(crate) const VSCODE_COL_SECTION_FG: &str = "sideBarSectionHeader.foreground";

/// Color key `icon.foreground`.
pub(crate) const VSCODE_COL_ICON_FG: &str = "icon.foreground";

/// Color key `list.hoverBackground`.
pub(crate) const VSCODE_COL_LIST_HOVER_BG: &str = "list.hoverBackground";

/// Color key `list.activeSelectionBackground`.
pub(crate) const VSCODE_COL_LIST_ACTIVE_BG: &str = "list.activeSelectionBackground";

/// Color key `list.activeSelectionForeground`.
pub(crate) const VSCODE_COL_LIST_ACTIVE_FG: &str = "list.activeSelectionForeground";

/// Color key `list.inactiveSelectionBackground`.
pub(crate) const VSCODE_COL_LIST_INACTIVE_BG: &str = "list.inactiveSelectionBackground";

/// Color key `tree.indentGuidesStroke`.
pub(crate) const VSCODE_COL_INDENT_GUIDE: &str = "tree.indentGuidesStroke";

/// Color key `gitDecoration.addedResourceForeground`.
pub(crate) const VSCODE_COL_GIT_ADDED: &str = "gitDecoration.addedResourceForeground";

/// Color key `gitDecoration.untrackedResourceForeground`.
pub(crate) const VSCODE_COL_GIT_UNTRACKED: &str = "gitDecoration.untrackedResourceForeground";

/// Color key `gitDecoration.modifiedResourceForeground`.
pub(crate) const VSCODE_COL_GIT_MODIFIED: &str = "gitDecoration.modifiedResourceForeground";

/// Color key `gitDecoration.stageModifiedResourceForeground`.
pub(crate) const VSCODE_COL_GIT_STAGE_MODIFIED: &str =
    "gitDecoration.stageModifiedResourceForeground";

/// Color key `gitDecoration.deletedResourceForeground`.
pub(crate) const VSCODE_COL_GIT_DELETED: &str = "gitDecoration.deletedResourceForeground";

/// Color key `gitDecoration.renamedResourceForeground`.
pub(crate) const VSCODE_COL_GIT_RENAMED: &str = "gitDecoration.renamedResourceForeground";

/// Color key `gitDecoration.conflictingResourceForeground`.
pub(crate) const VSCODE_COL_GIT_CONFLICTING: &str = "gitDecoration.conflictingResourceForeground";

/// Color key `gitDecoration.ignoredResourceForeground`.
pub(crate) const VSCODE_COL_GIT_IGNORED: &str = "gitDecoration.ignoredResourceForeground";

/// Fallback built-in extension-to-VS-Code-languageId mappings aligned with `vscode-icons` 13.0.0 when VS Code app bundle is absent.
pub(crate) const VSCODE_BUILTIN_EXT_LANG_PAIRS: [(&str, &str); 92] = [
    ("rs", "rust"),
    ("py", "python"),
    ("pyw", "python"),
    ("pyi", "python"),
    ("sh", "shellscript"),
    ("bash", "shellscript"),
    ("zsh", "shellscript"),
    ("fish", "shellscript"),
    ("ps1", "powershell"),
    ("bat", "bat"),
    ("cmd", "bat"),
    ("md", "markdown"),
    ("markdown", "markdown"),
    ("toml", "toml"),
    ("json", "json"),
    ("jsonc", "jsonc"),
    ("json5", "json5"),
    ("yaml", "yaml"),
    ("yml", "yaml"),
    ("ts", "typescript"),
    ("mts", "typescript"),
    ("cts", "typescript"),
    ("tsx", "typescriptreact"),
    ("js", "javascript"),
    ("mjs", "javascript"),
    ("cjs", "javascript"),
    ("jsx", "javascriptreact"),
    ("html", "html"),
    ("htm", "html"),
    ("css", "css"),
    ("scss", "scss"),
    ("sass", "sass"),
    ("less", "less"),
    ("vue", "vue"),
    ("svelte", "svelte"),
    ("go", "go"),
    ("c", "c"),
    ("h", "c"),
    ("cpp", "cpp"),
    ("cc", "cpp"),
    ("cxx", "cpp"),
    ("hpp", "cpp"),
    ("cs", "csharp"),
    ("fs", "fsharp"),
    ("ml", "ocaml"),
    ("m", "objective-c"),
    ("mm", "objective-cpp"),
    ("java", "java"),
    ("kt", "kotlin"),
    ("kts", "kotlin"),
    ("swift", "swift"),
    ("dart", "dart"),
    ("php", "php"),
    ("rb", "ruby"),
    ("scala", "scala"),
    ("ex", "elixir"),
    ("exs", "elixir"),
    ("erl", "erlang"),
    ("hs", "haskell"),
    ("pl", "perl"),
    ("r", "r"),
    ("jl", "julia"),
    ("clj", "clojure"),
    ("groovy", "groovy"),
    ("sql", "sql"),
    ("graphql", "graphql"),
    ("gql", "graphql"),
    ("xml", "xml"),
    ("svg", "svg"),
    ("lua", "lua"),
    ("zig", "zig"),
    ("ini", "ini"),
    ("cfg", "ini"),
    ("conf", "ini"),
    ("env", "dotenv"),
    ("diff", "diff"),
    ("patch", "diff"),
    ("csv", "csv"),
    ("log", "log"),
    ("txt", "plaintext"),
    ("tf", "terraform"),
    ("tfvars", "terraform"),
    ("nix", "nix"),
    ("prisma", "prisma"),
    ("proto", "proto3"),
    ("wgsl", "wgsl"),
    ("glsl", "glsl"),
    ("hlsl", "hlsl"),
    ("metal", "metal"),
    ("wat", "wat"),
    ("tex", "tex"),
    ("cmake", "cmake"),
];

/// Fallback built-in filename-to-VS-Code-languageId mappings aligned with `vscode-icons` 13.0.0.
pub(crate) const VSCODE_BUILTIN_FILE_LANG_PAIRS: [(&str, &str); 10] = [
    ("dockerfile", "dockerfile"),
    ("makefile", "makefile"),
    ("cmakelists.txt", "cmake"),
    ("cargo.toml", "toml"),
    ("cargo.lock", "toml"),
    (".env", "dotenv"),
    (".env.local", "dotenv"),
    (".env.development", "dotenv"),
    (".env.production", "dotenv"),
    (".env.test", "dotenv"),
];

/// Maximum supersampled SVG rasterization size (`256px`) used for 2x2 linear-light downsampling.
pub(crate) const VSCODE_EXPLORER_ICON_SSAA_MAX_PX: u32 = 256;

/// Filename of the neutral `vscode-icons` default file outline SVG whose Light override is empty in the manifest.
pub(crate) const VSCODE_DEFAULT_FILE_SVG_NAME: &str = "default_file.svg";

/// Original bright gray stroke/fill hex embedded inside `default_file.svg` for Dark Explorer backgrounds.
pub(crate) const VSCODE_DEFAULT_FILE_LIGHT_HEX_SRC: &str = "#c5c5c5";

/// High-contrast neutral slate hex replacing `#c5c5c5` in `default_file.svg` when rendering on Light themes.
pub(crate) const VSCODE_DEFAULT_FILE_LIGHT_HEX_DST: &str = "#5d6673";

/// Dotfile prefix matching `.env.*` environment configuration files.
pub(crate) const VSCODE_DOTENV_PREFIX: &str = ".env.";

/// VS Code `languageIds` key for `.env` / `.env.*` files.
pub(crate) const VSCODE_LANG_DOTENV: &str = "dotenv";

/// Fixed header byte length of the embedded `vscode-icons` binary bundle (4-byte magic + 4-byte LE version).
pub(crate) const VSCODE_ICONS_BUNDLE_HEADER_LEN: usize = 8;

/// Virtual root directory anchoring relative paths inside the compiled-in `vscode-icons` manifest.
pub(crate) const VSCODE_ICONS_VIRTUAL_ROOT_DIR: &str = "vscode-icons-embedded";

/// Relative `dist` subdirectory used by `vsicons-icon-theme.json` manifest layout.
pub(crate) const VSCODE_ICONS_MANIFEST_DIST_DIR: &str = "dist";

/// Relative `src` subdirectory used by `vsicons-icon-theme.json` manifest layout.
pub(crate) const VSCODE_ICONS_MANIFEST_SRC_DIR: &str = "src";

/// Relative `icons` subdirectory referenced by `../../icons/<name>.svg` manifest links.
pub(crate) const VSCODE_ICONS_SUBDIR_NAME: &str = "icons";
pub(crate) const JSONC_QUOTE: u8 = b'"';
pub(crate) const JSONC_SLASH: u8 = b'/';
pub(crate) const JSONC_STAR: u8 = b'*';
pub(crate) const JSONC_COMMA: u8 = b',';
pub(crate) const JSONC_OBJECT_END: u8 = b'}';
pub(crate) const JSONC_ARRAY_END: u8 = b']';
pub(crate) const PORCELAIN_IGNORED: u8 = b'!';
pub(crate) const PORCELAIN_UNTRACKED: u8 = b'?';
pub(crate) const PORCELAIN_UNMERGED: u8 = b'U';
pub(crate) const PORCELAIN_ADDED: u8 = b'A';
pub(crate) const PORCELAIN_DELETED: u8 = b'D';
pub(crate) const PORCELAIN_RENAMED: u8 = b'R';
pub(crate) const PORCELAIN_MODIFIED: u8 = b'M';
