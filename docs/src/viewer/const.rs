use super::*;

/// Default window title for the interactive documentation viewer.
pub const DOCS_WINDOW_TITLE: &str = "Euv Documentation Viewer";
/// Default logical window width for the docs viewer.
pub const DOCS_WINDOW_WIDTH: u32 = 1200;
/// Default logical window height for the docs viewer.
pub const DOCS_WINDOW_HEIGHT: u32 = 800;
/// CLI flag enabling headless verification mode.
pub const DOCS_FLAG_HEADLESS: &str = "--headless";
/// CLI flag triggering static HTML/JSON site generation.
pub const DOCS_FLAG_GENERATE: &str = "--generate";
/// CLI flag keeping the native documentation viewer open in an interactive event loop.
pub const DOCS_FLAG_INTERACTIVE: &str = "--interactive";
/// Virtual route sentinel dispatched by the mobile bottom-nav Catalog button to toggle the catalog drawer.
pub const DOCS_BNAV_CATALOG_ROUTE: &str = "/__euv_docs_catalog__";
/// Dedicated route displaying the complete multi-project documentation directory without a sidebar.
pub const DOCS_DIRECTORY_ROUTE: &str = "/directory";
/// Accessibility label for the topbar full-directory navigation button.
pub const BTN_DIRECTORY_A11Y: &str = "Open full documentation directory";
/// Localized bottom navigation Home tab label (English).
pub const DOCS_BNAV_HOME_EN: &str = "Home";
/// Localized bottom navigation Home tab label (Chinese).
pub const DOCS_BNAV_HOME_ZH: &str = "首页";
/// Localized bottom navigation Home tab label (Japanese).
pub const DOCS_BNAV_HOME_JA: &str = "ホーム";
/// Localized bottom navigation Home tab label (Korean).
pub const DOCS_BNAV_HOME_KO: &str = "홈";
/// Localized bottom navigation Catalog tab label (English).
pub const DOCS_BNAV_CATALOG_EN: &str = "Catalog";
/// Localized bottom navigation Catalog tab label (Chinese).
pub const DOCS_BNAV_CATALOG_ZH: &str = "目录";
/// Localized bottom navigation Catalog tab label (Japanese).
pub const DOCS_BNAV_CATALOG_JA: &str = "目次";
/// Localized bottom navigation Catalog tab label (Korean).
pub const DOCS_BNAV_CATALOG_KO: &str = "목차";
/// Browser `localStorage` key persisting unlocked password-protected documentation secrets across reloads.
pub const DOCS_UNLOCKED_STORAGE_KEY: &str = "euv_docs_unlocked_v1";
/// Browser `sessionStorage` key persisting the active documentation page scroll offset and TOC heading slug across refreshes.
pub const DOCS_SCROLL_STORAGE_KEY: &str = "euv_docs_scroll_v1";
/// Cross-platform persistent KV storage key saving the documentation viewer's design scheme and System/Light/Dark appearance preference across launches.
pub const DOCS_THEME_PREFS_STORAGE_KEY: &str = "euv.docs.prefs.v1";

pub(crate) const CMD_MODAL_TITLE: &str = "Quick Search";
pub(crate) const CMD_PLACEHOLDER: &str = "Jump to a documentation page...";
pub(crate) const CMD_ACTION_TOGGLE_MODE: &str = "Theme: Toggle Light / Dark Mode";
pub(crate) const CMD_ACTION_NEXT_SCHEME: &str = "Theme: Next Design Scheme";
pub(crate) const EMPTY_PAGE_TITLE: &str = "Welcome to euv";
pub(crate) const EMPTY_PAGE_MSG: &str = "Select a page from the sidebar to begin reading.";
pub(crate) const BTN_LOCALE_A11Y: &str = "Switch language";
pub(crate) const BTN_SEARCH_A11Y: &str = "Search documentation";
pub(crate) const BTN_SCHEME_A11Y: &str = "Switch design scheme";
pub(crate) const BTN_MODE_A11Y: &str = "Toggle light or dark mode";
pub(crate) const DOCS_TOPBAR_ICON_SIZE: f32 = 17.0;
pub(crate) const DOCS_LOCALE_MENU_WIDTH: f32 = 180.0;
pub(crate) const DOCS_SCHEME_MENU_WIDTH: f32 = 224.0;
pub(crate) const DOCS_DROPDOWN_ITEM_HEIGHT: f32 = 32.0;
pub(crate) const DOCS_DROPDOWN_MAX_HEIGHT: f32 = 340.0;
pub(crate) const DOCS_DROPDOWN_EDGE_MARGIN: f32 = 8.0;
pub(crate) const DOCS_DROPDOWN_Z_INDEX: i32 = Z_INDEX_DRAWER + 50;
pub(crate) const DOCS_LOCALE_OVERLAY_NAME: &str = "DocsLocaleDropdown";
pub(crate) const DOCS_SCHEME_OVERLAY_NAME: &str = "DocsSchemeDropdown";
/// Large compact card title font size in logical pixels for viewer summaries and directory headers.
pub(crate) const DOCS_FONT_LG: f32 = 15.0;
/// Secondary label font size in logical pixels for dropdown items, top-level tree labels, and card body text.
pub(crate) const DOCS_FONT_MD: f32 = 13.0;
/// Nested tree and topbar pill label font size in logical pixels.
pub(crate) const DOCS_FONT_SM: f32 = 12.5;
/// Caption, badge, filter chip, and inline error font size in logical pixels.
pub(crate) const DOCS_FONT_XS: f32 = 12.0;
/// Topbar secondary pill icon size in logical pixels.
pub(crate) const DOCS_ICON_LG: f32 = 15.0;
/// Medium inline icon size in logical pixels for TOC headers and dropdown checkmarks.
pub(crate) const DOCS_ICON_MD: f32 = 13.0;
/// Small inline icon and color-swatch size in logical pixels.
pub(crate) const DOCS_ICON_SM: f32 = 12.0;
/// Base subtitle and section-index title font size in logical pixels.
pub(crate) const DOCS_FONT_BASE: f32 = 14.0;
/// Footer segment icon size in logical pixels.
pub(crate) const DOCS_ICON_BASE: f32 = 14.0;
/// Height in logical pixels shared by directory filter pills and compact disclosure toggle buttons.
pub(crate) const DOCS_DIR_PILL_HEIGHT: f32 = 28.0;
/// Accessibility label assigned to balanced multi-column documentation card grids.
pub(crate) const DOCS_BALANCED_GRID_A11Y: &str = "Balanced card grid";
/// Error boundary scope name isolating the docs viewer sidebar navigation tree.
pub(crate) const DOCS_BOUNDARY_SIDEBAR: &str = "docs:sidebar";
/// Error boundary scope prefix isolating mounted documentation route pages.
pub(crate) const DOCS_BOUNDARY_ROUTE_PREFIX: &str = "docs:route:";
/// Error boundary scope prefix isolating rendered Markdown document bodies.
pub(crate) const DOCS_BOUNDARY_MARKDOWN_PREFIX: &str = "docs:markdown:";
pub(crate) const DOCS_DEFAULT_FOOTER: &str = "MIT Licensed | Built with euv + euv-ui";
pub(crate) const DOCS_HTML_FILE_SUFFIX: &str = ".html";
pub(crate) const DOCS_DEFAULT_REPO_URL: &str = "https://github.com/euv-dev/euv";
pub(crate) const DOCS_SEARCH_BTN_EN: &str = "Search";
pub(crate) const DOCS_SEARCH_BTN_ZH: &str = "搜索";
pub(crate) const DOCS_SEARCH_BTN_JA: &str = "検索";
pub(crate) const DOCS_SEARCH_BTN_KO: &str = "검색";
pub(crate) const DOCS_SEARCH_SHORTCUT_HINT: &str = "⌘K";
pub(crate) const DOCS_DIR_BTN_EN: &str = "Directory";
pub(crate) const DOCS_DIR_BTN_ZH: &str = "目录";
pub(crate) const DOCS_DIR_BTN_JA: &str = "目次";
pub(crate) const DOCS_DIR_BTN_KO: &str = "목차";
pub(crate) const DOCS_DIR_TITLE_EN: &str = "Full Documentation Directory";
pub(crate) const DOCS_DIR_TITLE_ZH: &str = "完整文档目录";
pub(crate) const DOCS_DIR_TITLE_JA: &str = "全ドキュメント目次";
pub(crate) const DOCS_DIR_TITLE_KO: &str = "전체 문서 목차";
pub(crate) const DOCS_DIR_SUBTITLE_EN: &str =
    "Browse every project and document section across this documentation hub.";
pub(crate) const DOCS_DIR_SUBTITLE_ZH: &str =
    "浏览本站所有项目与完整文档目录结构，点击任意条目直达对应页面。";
pub(crate) const DOCS_DIR_SUBTITLE_JA: &str =
    "このドキュメントハブ内のすべてのプロジェクトとページ目次を一覧表示します。";
pub(crate) const DOCS_DIR_SUBTITLE_KO: &str =
    "이 문서 허브의 모든 프로젝트와 전체 페이지 목차를 한눈에 탐색하세요.";
pub(crate) const DOCS_DIR_SEARCH_EN: &str = "Filter projects or pages...";
pub(crate) const DOCS_DIR_SEARCH_ZH: &str = "筛选项目或文档标题...";
pub(crate) const DOCS_DIR_SEARCH_JA: &str = "プロジェクトやページを絞り込む...";
pub(crate) const DOCS_DIR_SEARCH_KO: &str = "프로젝트 또는 페이지 필터...";
pub(crate) const DOCS_DIR_PROJECTS_EN: &str = "Projects";
pub(crate) const DOCS_DIR_PROJECTS_ZH: &str = "个项目";
pub(crate) const DOCS_DIR_PROJECTS_JA: &str = "プロジェクト";
pub(crate) const DOCS_DIR_PROJECTS_KO: &str = "프로젝트";
pub(crate) const DOCS_DIR_PAGES_EN: &str = "Pages";
pub(crate) const DOCS_DIR_PAGES_ZH: &str = "篇文档";
pub(crate) const DOCS_DIR_PAGES_JA: &str = "ページ";
pub(crate) const DOCS_DIR_PAGES_KO: &str = "페이지";
pub(crate) const DOCS_DIR_STANDALONE_EN: &str = "General Pages";
pub(crate) const DOCS_DIR_STANDALONE_ZH: &str = "通用页面";
pub(crate) const DOCS_DIR_STANDALONE_JA: &str = "一般ページ";
pub(crate) const DOCS_DIR_STANDALONE_KO: &str = "일반 페이지";
pub(crate) const DOCS_DIR_EMPTY_EN: &str = "No matching projects or pages.";
pub(crate) const DOCS_DIR_EMPTY_ZH: &str = "未找到匹配的项目或文档。";
pub(crate) const DOCS_DIR_EMPTY_JA: &str = "一致するプロジェクトやページはありません。";
pub(crate) const DOCS_DIR_EMPTY_KO: &str = "일치하는 프로젝트나 페이지가 없습니다.";
pub(crate) const DOCS_DIR_ALL_EN: &str = "All";
pub(crate) const DOCS_DIR_ALL_ZH: &str = "全部";
pub(crate) const DOCS_DIR_ALL_JA: &str = "すべて";
pub(crate) const DOCS_DIR_ALL_KO: &str = "전체";
pub(crate) const DOCS_DIR_CLEAR_EN: &str = "Clear";
pub(crate) const DOCS_DIR_CLEAR_ZH: &str = "清空";
pub(crate) const DOCS_DIR_CLEAR_JA: &str = "クリア";
pub(crate) const DOCS_DIR_CLEAR_KO: &str = "지우기";
pub(crate) const DOCS_DIR_EXPAND_ALL_EN: &str = "Expand all";
pub(crate) const DOCS_DIR_EXPAND_ALL_ZH: &str = "展开全部";
pub(crate) const DOCS_DIR_EXPAND_ALL_JA: &str = "すべて展開";
pub(crate) const DOCS_DIR_EXPAND_ALL_KO: &str = "모두 펼치기";
pub(crate) const DOCS_DIR_COLLAPSE_ALL_EN: &str = "Collapse all";
pub(crate) const DOCS_DIR_COLLAPSE_ALL_ZH: &str = "收起全部";
pub(crate) const DOCS_DIR_COLLAPSE_ALL_JA: &str = "すべて折りたたむ";
pub(crate) const DOCS_DIR_COLLAPSE_ALL_KO: &str = "모두 접기";
pub(crate) const DOCS_DIR_TOGGLE_PREFIX: &str = "Toggle ";
pub(crate) const DOCS_DIR_FILTER_PREFIX: &str = "Filter ";
pub(crate) const DOCS_HOME_FEATURE_CARD_HEIGHT: f32 = 152.0;
pub(crate) const DOCS_SECTION_INDEX_CARD_HEIGHT: f32 = 104.0;
pub(crate) const DOCS_DIR_AUTO_EXPAND_MAX_PROJECTS: usize = 6;
pub(crate) const DOCS_DIR_AUTO_EXPAND_MAX_PAGES: usize = 40;
pub(crate) const DOCS_DIR_MAX_INDENT_DEPTH: usize = 3;
pub(crate) const DOCS_DIR_QUICK_FILTER_MAX_CHIPS: usize = 10;
pub(crate) const DOCS_LOCK_TITLE_EN: &str = "Protected Document";
pub(crate) const DOCS_LOCK_TITLE_ZH: &str = "受保护的文档";
pub(crate) const DOCS_LOCK_TITLE_JA: &str = "保護されたドキュメント";
pub(crate) const DOCS_LOCK_TITLE_KO: &str = "보호된 문서";
pub(crate) const DOCS_LOCK_DESC_EN: &str =
    "Enter the password configured for this section to unlock and read.";
pub(crate) const DOCS_LOCK_DESC_ZH: &str = "请输入该目录设置的访问密码以解锁阅读。";
pub(crate) const DOCS_LOCK_DESC_JA: &str =
    "このセクションに設定されたパスワードを入力してロックを解除してください。";
pub(crate) const DOCS_LOCK_DESC_KO: &str =
    "이 섹션에 설정된 비밀번호를 입력하여 잠금을 해제하세요.";
pub(crate) const DOCS_LOCK_PLACEHOLDER_EN: &str = "Enter password...";
pub(crate) const DOCS_LOCK_PLACEHOLDER_ZH: &str = "请输入密码...";
pub(crate) const DOCS_LOCK_PLACEHOLDER_JA: &str = "パスワードを入力...";
pub(crate) const DOCS_LOCK_PLACEHOLDER_KO: &str = "비밀번호를 입력하세요...";
pub(crate) const DOCS_LOCK_BTN_EN: &str = "Unlock";
pub(crate) const DOCS_LOCK_BTN_ZH: &str = "解锁";
pub(crate) const DOCS_LOCK_BTN_JA: &str = "ロック解除";
pub(crate) const DOCS_LOCK_BTN_KO: &str = "잠금 해제";
pub(crate) const DOCS_LOCK_ERR_EN: &str = "Incorrect password. Please try again.";
pub(crate) const DOCS_LOCK_ERR_ZH: &str = "密码错误，请重试。";
pub(crate) const DOCS_LOCK_ERR_JA: &str = "パスワードが正しくありません。もう一度お試しください。";
pub(crate) const DOCS_LOCK_ERR_KO: &str = "비밀번호가 올바르지 않습니다. 다시 시도해 주세요.";
/// Right-side inner padding in logical pixels reserving clear gutter for desktop overlay scrollbars.
pub(crate) const DOCS_SCROLLBAR_GUTTER_PX: f32 = 10.0;
/// Minimum desktop viewport width in logical pixels required to render configured navbar links in the top bar.
pub(crate) const DOCS_NAVBAR_MIN_WIDTH: f32 = 1024.0;
/// Environment flag indicating headless verification mode on desktop targets.
#[cfg(all(not(target_arch = "wasm32"), test))]
pub(crate) const DOCS_ENV_HEADLESS: &str = "EUV_HEADLESS";
/// Case-insensitive Content-Type substring identifying JSON HTTP responses for `/api/page-artifacts`.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const DOCS_CATALOG_JSON_TOKEN: &str = "json";
/// Leading character prefix identifying HTML SPA fallback payloads on static origins.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const DOCS_CATALOG_HTML_PREFIX: &str = "<";
pub(crate) const DOCS_HOME_FEATURES_TITLE: &str = "Highlights";
pub(crate) const DOCS_HOME_FEATURES_TITLE_ZH: &str = "核心亮点";
pub(crate) const DOCS_HOME_FEATURES_TITLE_JA: &str = "主な特徴";
pub(crate) const DOCS_HOME_FEATURES_TITLE_KO: &str = "주요 특징";
pub(crate) const DOCS_HOME_PROJECTS_TITLE_EN: &str = "Documentation Projects";
pub(crate) const DOCS_HOME_PROJECTS_TITLE_ZH: &str = "文档项目导航";
pub(crate) const DOCS_HOME_PROJECTS_TITLE_JA: &str = "ドキュメントプロジェクト";
pub(crate) const DOCS_HOME_PROJECTS_TITLE_KO: &str = "문서 프로젝트";
pub(crate) const DOCS_SECTION_INDEX_TITLE_EN: &str = "In This Section";
pub(crate) const DOCS_SECTION_INDEX_TITLE_ZH: &str = "本目录内容";
pub(crate) const DOCS_SECTION_INDEX_TITLE_JA: &str = "このセクションの内容";
pub(crate) const DOCS_SECTION_INDEX_TITLE_KO: &str = "이 섹션의 문서";
pub(crate) const DOCS_HOME_STAT_PROJECTS_EN: &str = "Projects";
pub(crate) const DOCS_HOME_STAT_PROJECTS_ZH: &str = "文档项目";
pub(crate) const DOCS_HOME_STAT_PROJECTS_JA: &str = "プロジェクト";
pub(crate) const DOCS_HOME_STAT_PROJECTS_KO: &str = "프로젝트";
pub(crate) const DOCS_HOME_STAT_PAGES_EN: &str = "Articles";
pub(crate) const DOCS_HOME_STAT_PAGES_ZH: &str = "文档页面";
pub(crate) const DOCS_HOME_STAT_PAGES_JA: &str = "ページ";
pub(crate) const DOCS_HOME_STAT_PAGES_KO: &str = "문서";
pub(crate) const DOCS_HOME_STAT_LOCALES_EN: &str = "Languages";
pub(crate) const DOCS_HOME_STAT_LOCALES_ZH: &str = "支持语言";
pub(crate) const DOCS_HOME_STAT_LOCALES_JA: &str = "対応言語";
pub(crate) const DOCS_HOME_STAT_LOCALES_KO: &str = "지원 언어";
pub(crate) const DOCS_INLINE_TOC_MAX_HEIGHT: f32 = 260.0;
pub(crate) const DOCS_SCROLL_PERSIST_MIN_DELTA: f32 = 24.0;
pub(crate) const DOCS_CATALOG_TITLE_EN: &str = "Stored Projects";
pub(crate) const DOCS_CATALOG_TITLE_ZH: &str = "已存储项目";
pub(crate) const DOCS_CATALOG_TITLE_JA: &str = "保存済みプロジェクト";
pub(crate) const DOCS_CATALOG_TITLE_KO: &str = "저장된 프로젝트";
pub(crate) const DOCS_CATALOG_LOADING_EN: &str = "Loading published projects...";
pub(crate) const DOCS_CATALOG_LOADING_ZH: &str = "正在加载已存储项目...";
pub(crate) const DOCS_CATALOG_LOADING_JA: &str = "保存済みプロジェクトを読み込み中...";
pub(crate) const DOCS_CATALOG_LOADING_KO: &str = "저장된 프로젝트를 불러오는 중...";
pub(crate) const DOCS_CATALOG_ERROR_EN: &str =
    "Unable to load /api/page-artifacts from the current origin.";
pub(crate) const DOCS_CATALOG_ERROR_ZH: &str = "无法从当前源加载 /api/page-artifacts 项目目录。";
pub(crate) const DOCS_CATALOG_ERROR_JA: &str =
    "現在のオリジンから /api/page-artifacts を読み込めませんでした。";
pub(crate) const DOCS_CATALOG_ERROR_KO: &str =
    "현재 출처에서 /api/page-artifacts 목록을 불러올 수 없습니다.";
pub(crate) const DOCS_CATALOG_RETRY_EN: &str = "Retry";
pub(crate) const DOCS_CATALOG_RETRY_ZH: &str = "重试";
pub(crate) const DOCS_CATALOG_RETRY_JA: &str = "再試行";
pub(crate) const DOCS_CATALOG_RETRY_KO: &str = "다시 시도";
pub(crate) const DOCS_CATALOG_FILES_EN: &str = "Files";
pub(crate) const DOCS_CATALOG_FILES_ZH: &str = "文件数";
pub(crate) const DOCS_CATALOG_FILES_JA: &str = "ファイル数";
pub(crate) const DOCS_CATALOG_FILES_KO: &str = "파일 수";
pub(crate) const DOCS_CATALOG_SIZE_EN: &str = "Size";
pub(crate) const DOCS_CATALOG_SIZE_ZH: &str = "大小";
pub(crate) const DOCS_CATALOG_SIZE_JA: &str = "サイズ";
pub(crate) const DOCS_CATALOG_SIZE_KO: &str = "크기";
pub(crate) const DOCS_CATALOG_UPDATED_EN: &str = "Updated (UTC)";
pub(crate) const DOCS_CATALOG_UPDATED_ZH: &str = "更新时间 (UTC)";
pub(crate) const DOCS_CATALOG_UPDATED_JA: &str = "更新日時 (UTC)";
pub(crate) const DOCS_CATALOG_UPDATED_KO: &str = "업데이트 (UTC)";
pub(crate) const DOCS_CATALOG_SHA_COPY: &str = "Copy SHA-256";
pub(crate) const DOCS_CATALOG_SHA_COPIED: &str = "Copied";
pub(crate) const DOCS_CATALOG_ERR_SHAPE: &str = "Invalid /api/page-artifacts JSON payload";
pub(crate) const DOCS_BNAV_ICON_HOME: &str = "Home";
pub(crate) const DOCS_BNAV_ICON_CATALOG: &str = "Docs";
pub(crate) const DOCS_FOOTER_SEP: &str = "|";
pub(crate) const DOCS_FOOTER_SEP_GAP: f32 = 10.0;
pub(crate) const DOCS_WIDE_TOC_BREAKPOINT: f32 = 1180.0;
pub(crate) const DOCS_COMPACT_SEARCH_BREAKPOINT: f32 = 560.0;
pub(crate) const DOCS_PAGER_STACK_BREAKPOINT: f32 = 600.0;
pub(crate) const DOCS_MOBILE_ACTION_FULL_WIDTH: f32 = 320.0;
pub(crate) const DOCS_MOBILE_ACTION_COMPACT_WIDTH: f32 = 200.0;
pub(crate) const DOCS_SEARCH_MODAL_MAX_WIDTH: f32 = 560.0;
pub(crate) const DOCS_SEARCH_MODAL_MAX_HEIGHT: f32 = 640.0;
pub(crate) const DOCS_SEARCH_MODAL_MAX_TOP: f32 = 96.0;
pub(crate) const DOCS_SEARCH_MODAL_CHROME_HEIGHT: f32 = 112.0;
pub(crate) const DOCS_RIGHT_TOC_WIDTH: f32 = 248.0;
/// Ergonomic centered reading prose maximum width in logical pixels for PC and ultrawide documentation articles.
pub(crate) const DOCS_ARTICLE_PROSE_MAX_WIDTH: f32 = 820.0;
/// Maximum combined width in logical pixels of the centered article + sticky right TOC row on wide and ultrawide PC displays (`820px` prose + `32px` gap + `228px` TOC).
pub(crate) const DOCS_WIDE_CONTENT_MAX_WIDTH: f32 =
    DOCS_ARTICLE_PROSE_MAX_WIDTH + DOCS_RIGHT_TOC_WIDTH + SPACE_2XL;
/// Maximum centered content width in logical pixels for the documentation landing home page on wide and ultrawide PC displays.
pub(crate) const DOCS_HOME_MAX_WIDTH: f32 = 1120.0;
/// Standard design-token vertical clearance (`SPACE_LG = 16px`) between the persistent desktop navbar bottom and the pinned sticky right TOC.
pub(crate) const DOCS_STICKY_TOC_TOP_GAP: f32 = SPACE_LG;
pub(crate) const DOCS_LANG_PREFIX_EN: &str = "en";
pub(crate) const DOCS_LANG_PREFIX_ZH: &str = "zh";
pub(crate) const DOCS_LANG_PREFIX_JA: &str = "ja";
/// Maximum real wall-clock rAF interval in seconds included in truthful browser cadence measurement for the docs viewer.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_DOCS_RAF_MAX_MEASURE_DT_SECS: f64 = 1.0;
/// Minimum sampling window duration in seconds before updating reported browser refresh cadence in the docs viewer.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_DOCS_RAF_SAMPLE_WINDOW_SECS: f64 = 0.35;
/// Minimum active frame count required before updating reported browser refresh cadence in the docs viewer.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_DOCS_RAF_MIN_SAMPLE_FRAMES: u32 = 4;
pub(crate) const DOCS_LANG_PREFIX_KO: &str = "ko";
pub(crate) const DOCS_KNOWN_LOCALE_SEGMENTS: [&str; 4] = [
    DOCS_LANG_PREFIX_EN,
    DOCS_LANG_PREFIX_ZH,
    DOCS_LANG_PREFIX_JA,
    DOCS_LANG_PREFIX_KO,
];
pub(crate) const DOCS_SUFFIX_INDEX_HTML: &str = "index.html";
pub(crate) const DOCS_SUFFIX_HTML: &str = ".html";
pub(crate) const DOCS_HOME_ACTION_PRIMARY: &str = "primary";
pub(crate) const DOCS_URL_SCHEME_HTTP: &str = "http://";
pub(crate) const DOCS_URL_SCHEME_HTTPS: &str = "https://";
pub(crate) const DOCS_URL_SCHEME_MAILTO: &str = "mailto:";
pub(crate) const DOCS_CATALOG_FIELD_SUCCESS: &str = "success";
pub(crate) const DOCS_CATALOG_FIELD_ITEMS: &str = "items";
pub(crate) const DOCS_CATALOG_FIELD_ARTIFACTS: &str = "artifacts";
pub(crate) const DOCS_CATALOG_FIELD_DATA: &str = "data";
pub(crate) const DOCS_CATALOG_FIELD_COUNT: &str = "count";
pub(crate) const DOCS_CATALOG_FIELD_NAME: &str = "name";
pub(crate) const DOCS_CATALOG_FIELD_FILES: &str = "fileCount";
pub(crate) const DOCS_CATALOG_FIELD_FILES_SNAKE: &str = "file_count";
pub(crate) const DOCS_CATALOG_FIELD_BYTES: &str = "totalBytes";
pub(crate) const DOCS_CATALOG_FIELD_BYTES_SNAKE: &str = "total_bytes";
pub(crate) const DOCS_CATALOG_FIELD_SHA: &str = "sha256";
pub(crate) const DOCS_CATALOG_FIELD_UPDATED: &str = "updatedAt";
pub(crate) const DOCS_CATALOG_FIELD_UPDATED_SNAKE: &str = "updated_at";
pub(crate) const DOCS_BYTE_DASH: u8 = b'-';
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_ENTER: &str = "Enter";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_BACKSPACE: &str = "Backspace";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_DELETE: &str = "Delete";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_ESCAPE: &str = "Escape";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_TAB: &str = "Tab";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_SPACE: &str = " ";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_ARROW_LEFT: &str = "ArrowLeft";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_ARROW_RIGHT: &str = "ArrowRight";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_ARROW_UP: &str = "ArrowUp";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_ARROW_DOWN: &str = "ArrowDown";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_PAGE_UP: &str = "PageUp";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_PAGE_DOWN: &str = "PageDown";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_HOME: &str = "Home";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_KEY_END: &str = "End";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_SELECTOR_CANVAS: &str = "canvas";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_JS_FETCH: &str = "fetch";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_JS_TEXT: &str = "text";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_JS_HEADERS_GET: &str = "get";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_STATUS: &str = "status";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_HEADERS: &str = "headers";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_HEADER_CONTENT_TYPE: &str = "content-type";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_PERSISTED: &str = "persisted";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_TYPE: &str = "type";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_JS_OPEN: &str = "open";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_JS_BLANK: &str = "_blank";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_JS_NOOPENER: &str = "noopener,noreferrer";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_HASH_CHANGE: &str = "hashchange";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_POP_STATE: &str = "popstate";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_PAGE_SHOW: &str = "pageshow";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_BLUR: &str = "blur";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_FULLSCREEN_CHANGE: &str = "fullscreenchange";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE: &str = "webkitfullscreenchange";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_TOUCH_CANCEL: &str = "touchcancel";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_CHANGE: &str = "change";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_MEDIA_PREFERS_DARK: &str = "(prefers-color-scheme: dark)";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT: &str = "webkitFullscreenElement";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_DOCS_WAKE: &str = "__euvDocsWake";
/// Window callback invoked by `web_docs_native_action_bridge` to show, reposition, or hide the hidden browser IME proxy `<input>`.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_DOCS_IME: &str = "__euvDocsIme";
/// Native action subcommand showing or repositioning the browser IME proxy input.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_IME_ACTION_SHOW: &str = "show";
/// Native action subcommand hiding the browser IME proxy input.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_IME_ACTION_HIDE: &str = "hide";
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_DOCS_IDLE_SETTLE_MS: f64 = 350.0;
/// Maximum number of buffered re-entrant browser DOM events kept in the docs viewer queue.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_DOCS_DEFERRED_EVENT_CAP: usize = 256;
