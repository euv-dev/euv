pub(crate) const FRONTMATTER_DELIMITER: &str = "---";
pub(crate) const FRONTMATTER_ALT_DELIMITER: &str = "...";
pub(crate) const MARKDOWN_EXT: &str = "md";
pub(crate) const README_STEM: &str = "README";
pub(crate) const README_FILENAME: &str = "README.md";
pub(crate) const INDEX_STEM: &str = "index";
pub(crate) const DEFAULT_SECTION: &str = "General";
pub(crate) const GUIDE_SECTION: &str = "Guide";
pub(crate) const GENERIC_DOCS_DIR: &str = "docs";
pub(crate) const GENERIC_SRC_DIR: &str = "src";
pub(crate) const DEFAULT_CODE_LANG: &str = "text";
pub(crate) const ROUTE_ROOT: &str = "/";
pub(crate) const FALLBACK_SLUG_PREFIX: &str = "section";
pub(crate) const TASK_CHECKED_PREFIX: &str = "[x] ";
pub(crate) const TASK_UNCHECKED_PREFIX: &str = "[ ] ";
pub(crate) const ERR_INVALID_LOCALE_DIR: &str = "invalid locale content directory";
pub(crate) const ERR_MISSING_LOCALE_DIR: &str = "locale content directory not found";
pub(crate) const FM_KEY_TITLE: &str = "title";
pub(crate) const FM_KEY_ORDER: &str = "order";
pub(crate) const FM_KEY_TAGLINE: &str = "tagline";
pub(crate) const FM_KEY_DESCRIPTION: &str = "description";
pub(crate) const FM_KEY_SECTION: &str = "section";
pub(crate) const FM_KEY_UPDATED: &str = "updated";
pub(crate) const FM_KEY_DATE: &str = "date";
pub(crate) const FM_KEY_CATEGORY: &str = "category";
pub(crate) const FM_KEY_INDEX: &str = "index";
pub(crate) const FM_KEY_EXPANDED: &str = "expanded";
pub(crate) const FM_KEY_DIR: &str = "dir";
pub(crate) const FM_KEY_PASSWORD: &str = "password";
pub(crate) const FM_KEY_HEAD: &str = "head";
pub(crate) const FM_KEY_HOME: &str = "home";
pub(crate) const FM_KEY_HERO_TEXT_CAMEL: &str = "heroText";
pub(crate) const FM_KEY_HERO_TEXT_SNAKE: &str = "hero_text";
pub(crate) const FM_KEY_ACTIONS: &str = "actions";
pub(crate) const FM_KEY_STATS: &str = "stats";
pub(crate) const FM_KEY_FEATURES: &str = "features";
pub(crate) const FM_KEY_SIDEBAR_ORDER: &str = "sidebar_order";
pub(crate) const FM_KEY_SIDEBAR: &str = "sidebar";
pub(crate) const FM_KEY_SITE: &str = "site";
pub(crate) const FM_KEY_LOCALES: &str = "locales";
pub(crate) const FM_KEY_TEXT: &str = "text";
pub(crate) const FM_KEY_LINK: &str = "link";
pub(crate) const FM_KEY_COLLAPSIBLE: &str = "collapsible";
pub(crate) const FM_KEY_LOGO: &str = "logo";
pub(crate) const FM_KEY_URL: &str = "url";
pub(crate) const FM_KEY_FOOTER: &str = "footer";
pub(crate) const FM_KEY_FOOTER_LINK: &str = "footer_link";
pub(crate) const FM_KEY_FOOTER_ITEMS: &str = "footer_items";
pub(crate) const ALWAYS_IGNORED_SCAN_DIRS: [&str; 1] = ["node_modules"];
pub(crate) const ROOT_IGNORED_BUILD_DIRS: [&str; 6] =
    ["build", "out", "dist", "pkg", "target", "www"];
pub(crate) const IGNORED_SCAN_DIRS: [&str; 12] = [
    "target",
    ".git",
    "node_modules",
    "dist",
    "www",
    ".cargo",
    ".idea",
    ".vscode",
    ".next",
    "pkg",
    "out",
    "build",
];
