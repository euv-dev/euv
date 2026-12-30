pub(crate) const INDEX_JSON_NAME: &str = "search-index.json";
pub(crate) const SITEMAP_XML_NAME: &str = "sitemap.xml";
pub(crate) const INDEX_HTML_NAME: &str = "index.html";
pub(crate) const NOT_FOUND_HTML_NAME: &str = "404.html";
pub(crate) const NOJEKYLL_NAME: &str = ".nojekyll";
pub(crate) const WELL_KNOWN_DIR_NAME: &str = ".well-known";
pub(crate) const PUBLIC_DIR_NAME: &str = "public";
pub(crate) const DS_STORE_NAME: &str = ".DS_Store";
pub(crate) const HTML_EXT: &str = ".html";
pub(crate) const PNG_EXT: &str = ".png";
pub(crate) const DATA_PNG_PREFIX: &str = "data:image/png";
pub(crate) const MARKDOWN_EXT_CHECK: &str = "md";
pub(crate) const MARKDOWN_EXT_SUFFIX: &str = ".md";
pub(crate) const STEM_README_LOWER: &str = "readme";
pub(crate) const STEM_INDEX_LOWER: &str = "index";
pub(crate) const FENCE_TILDE: &str = "~~~";
pub(crate) const RELATIVE_BASE_DOT: &str = ".";
pub(crate) const RELATIVE_BASE_DOT_SLASH: &str = "./";
pub(crate) const RELATIVE_BASE_PARENT: &str = "..";
pub(crate) const JSON_NULL_STR: &str = "null";
pub(crate) const HASH_STR: &str = "#";
pub(crate) const DEFAULT_CHART_TITLE: &str = "Chart";
pub(crate) const EUV_LOGO_ALT: &str = "Euv logo";
pub(crate) const HTML_A_HREF_OPEN: &str = "<a href=\"";
pub(crate) const HTML_TITLE_ATTR_OPEN: &str = " title=\"";
pub(crate) const HTML_EXTERNAL_LINK_ATTRS: &str = " target=\"_blank\" rel=\"noopener noreferrer\"";
pub(crate) const HTML_DETAILS_CLOSE: &str = "</details>";
pub(crate) const HTML_DIV_CLOSE: &str = "</div>";
pub(crate) const ROOT_ROUTE_STR: &str = "/";
pub(crate) const EMPTY_JSON_ARRAY: &str = "[]";
pub(crate) const EMPTY_JSON_STRING: &str = "\"\"";
pub(crate) const TOC_LVL3_CLASS: &str = "lvl3";
pub(crate) const TOC_LVL4_CLASS: &str = "lvl4";
pub(crate) const DEFAULT_BRAND_MONOGRAM: char = 'E';
pub(crate) const DEFAULT_CODE_LABEL: &str = "text";
pub(crate) const ERR_NO_MARKDOWN_FOUND: &str =
    "No Markdown (.md) files discovered under source directory";
pub(crate) const CALLOUT_FENCE: &str = ":::";
pub(crate) const CALLOUT_KIND_TIP: &str = "tip";
pub(crate) const CALLOUT_KIND_WARNING: &str = "warning";
pub(crate) const CALLOUT_KIND_DANGER: &str = "danger";
pub(crate) const CALLOUT_KIND_INFO: &str = "info";
pub(crate) const CALLOUT_KIND_NOTE: &str = "note";
pub(crate) const CALLOUT_KIND_IMPORTANT: &str = "important";
pub(crate) const CALLOUT_KIND_CAUTION: &str = "caution";
pub(crate) const CALLOUT_KIND_DETAILS: &str = "details";
pub(crate) const CALLOUT_TITLE_TIP: &str = "Tip";
pub(crate) const CALLOUT_TITLE_WARNING: &str = "Warning";
pub(crate) const CALLOUT_TITLE_DANGER: &str = "Danger";
pub(crate) const CALLOUT_TITLE_INFO: &str = "Info";
pub(crate) const CALLOUT_TITLE_NOTE: &str = "Note";
pub(crate) const CALLOUT_TITLE_IMPORTANT: &str = "Important";
pub(crate) const CALLOUT_TITLE_CAUTION: &str = "Caution";
pub(crate) const CALLOUT_TITLE_DETAILS: &str = "Details";
pub(crate) const SCHEME_HTTP: &str = "http://";
pub(crate) const SCHEME_HTTPS: &str = "https://";
pub(crate) const SCHEME_MAILTO: &str = "mailto:";
pub(crate) const SCHEME_DATA: &str = "data:";
pub(crate) const SCHEME_DATA_HTML: &str = "data:text/html";
pub(crate) const SCHEME_JAVASCRIPT: &str = "javascript:";
pub(crate) const SCHEME_VBSCRIPT: &str = "vbscript:";
pub(crate) const UNSAFE_HTML_TAGS: [&str; 10] = [
    "<script", "<iframe", "<object", "<embed", "<svg", "<style", "<base", "<meta", "<math", "<form",
];
pub(crate) const ASSET_COPY_DIRS: [&str; 5] =
    ["img", "images", "assets", "static", "markdown-images"];
pub(crate) const CO_LOCATED_ASSET_EXTS: [&str; 12] = [
    "png", "jpg", "jpeg", "gif", "svg", "webp", "ico", "avif", "mp4", "webm", "pdf", "woff2",
];
pub(crate) const SITEMAP_HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n";
pub(crate) const SITEMAP_FOOTER: &str = "</urlset>\n";
pub(crate) const SITEMAP_URL_OPEN: &str = "  <url><loc>";
pub(crate) const SITEMAP_URL_CLOSE: &str = "</loc></url>\n";
pub(crate) const HTML_DOCTYPE_OPEN: &str = "<!DOCTYPE html><html lang=\"";
pub(crate) const HTML_HEAD_META_OPEN: &str = "\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><link rel=\"icon\"";
pub(crate) const HTML_ICON_TYPE_PNG: &str = " type=\"image/png\"";
pub(crate) const HTML_ICON_HREF_OPEN: &str = " href=\"";
pub(crate) const HTML_APPLE_ICON_OPEN: &str = "\"><link rel=\"apple-touch-icon\" href=\"";
pub(crate) const HTML_THEME_INIT_SCRIPT: &str = "\"><script>(function(){try{var k='euv-docs-theme',s=localStorage.getItem(k);if(s==='dark'||(!s&&window.matchMedia&&window.matchMedia('(prefers-color-scheme: dark)').matches)){document.documentElement.setAttribute('data-theme','dark');}}catch(e){}})();</script><title>";
pub(crate) const HTML_TITLE_SEP: &str = " - ";
pub(crate) const HTML_STYLES_AND_HEAD_END: &str = r#"</title><style>
:root{--bg:#ffffff;--fg:#09090b;--muted:#f4f4f5;--muted-fg:#52525b;--card:#ffffff;--border:#e4e4e7;--accent:#18181b;--accent-fg:#fafafa;--toolbar-hover:#ebecef;--code-bg:#EBEEF5;--code-head:#E1E4EB;--code-border:#CED1D7;--code-fg:#5D5D5F;--code-ln:#46464F;--code-hl:#E3E6ED;--inline-code-bg:#E5E8EF;--inline-code-fg:#166534;--tok-kw:#6D28D9;--tok-ctrl:#A21CAF;--tok-self:#BE185D;--tok-op:#0E6675;--tok-assign:#46464FD8;--tok-fn:#1D4ED8;--tok-ty:#0E6675;--tok-prim:#9D174D;--tok-param:#92400E;--tok-str:#166534;--tok-esc:#52525B;--tok-num:#9A3412;--tok-cmt:#52525B;--tok-mac:#1D4ED8;--tok-prop:#BE123C;--tok-const:#A21CAF;--tok-punc:#52525BF2;--tok-col:#52525B;--tok-semi:#52525B;--tok-dot:#46464FD8;--tok-b0:#46464FD8;--tok-b1:#A21CAF;--tok-b2:#6D28D9;--tok-b3:#A21CAF;--tok-b4:#0E6675;--tok-b5:#166534;--tok-add:#166534;--tok-del:#B91C1C;--tok-dhdr:#6D28D9;--link:#1D4ED8;--radius:10px;--radius-sm:4px;--radius-md:6px;--shadow:0 1px 2px rgba(0,0,0,.05);--tip:#15803d;--warn:#b45309;--danger:#dc2626;--info:#1d4ed8;--important:#7c3aed}
[data-theme="dark"]{--bg:#09090b;--fg:#fafafa;--muted:#18181b;--muted-fg:#b4b4bd;--card:#111114;--border:#27272a;--accent:#fafafa;--accent-fg:#09090b;--toolbar-hover:#222226;--code-bg:#282C34;--code-head:#21252B;--code-border:#181A1F;--code-fg:#B0B7C3;--code-ln:#A7B0C2;--code-hl:#2F323C;--inline-code-bg:#181A1F;--inline-code-fg:#98C379;--tok-kw:#A78CFA;--tok-ctrl:#DA7CE7;--tok-self:#FB7185;--tok-op:#56B7C3;--tok-assign:#A7B0C2;--tok-fn:#7CB0FF;--tok-ty:#56B7C3;--tok-prim:#FF6AB3;--tok-param:#E4BF7F;--tok-str:#98C379;--tok-esc:#9AA9CE;--tok-num:#FF9070;--tok-cmt:#98A3BA;--tok-mac:#7CB0FF;--tok-prop:#F08A94;--tok-const:#DA7CE7;--tok-punc:#98A3BA;--tok-col:#A0ABC0;--tok-semi:#98A3BA;--tok-dot:#A7B0C2;--tok-b0:#A7B0C2;--tok-b1:#DA7CE7;--tok-b2:#A78CFA;--tok-b3:#FF6AB3;--tok-b4:#56B7C3;--tok-b5:#3EC141;--tok-add:#4EC150;--tok-del:#F87171;--tok-dhdr:#A78CFA;--link:#6495EE;--tip:#4ade80;--warn:#fbbf24;--danger:#f87171;--info:#60a5fa;--important:#a78bfa}
*{box-sizing:border-box}html,body{margin:0;padding:0;background:var(--bg);color:var(--fg);font-family:Inter,ui-sans-serif,system-ui,-apple-system,Segoe UI,Roboto,sans-serif;line-height:1.68;-webkit-font-smoothing:antialiased;overflow-x:clip}
a{color:var(--link);text-decoration:none}
.content a:not(.anchor):not(.pager-card){border-radius:4px;padding:1px 2px;transition:background .12s;box-decoration-break:clone;-webkit-box-decoration-break:clone}
.content a:not(.anchor):not(.pager-card):hover{background:color-mix(in srgb,var(--link) 12%,transparent)}
.topbar{position:sticky;top:0;z-index:40;height:56px;display:flex;align-items:center;justify-content:space-between;gap:12px;padding:0 20px;background:color-mix(in srgb,var(--bg) 90%,transparent);backdrop-filter:blur(10px);border-bottom:1px solid var(--border)}
.brand{display:inline-flex;align-items:center;justify-content:center;gap:10px;min-height:40px;padding:6px 10px;border-radius:8px;font-weight:700;font-size:15px;color:var(--fg);text-decoration:none;min-width:0;transition:background .15s}
.brand:active{background:color-mix(in srgb,var(--fg) 10%,var(--muted))}
.brand-mark{width:28px;height:28px;flex:0 0 28px;border-radius:7px;background:var(--accent);color:var(--accent-fg);display:inline-flex;align-items:center;justify-content:center;font-weight:800;font-size:13px}
.brand-logo{width:28px;height:28px;flex:0 0 28px;border-radius:7px;object-fit:contain;display:block}
.brand-name{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.top-actions{display:flex;align-items:center;gap:8px;flex-shrink:0}
.search-wrap{position:relative;width:240px;max-width:44vw}
.search-input{width:100%;height:32px;padding:0 34px 0 34px;border-radius:8px;border:1px solid var(--border);background:var(--muted);color:var(--fg);font-size:13px;outline:none}
.search-input:focus{border-color:var(--accent);background:var(--bg)}
.search-icon{position:absolute;left:11px;top:50%;transform:translateY(-50%);width:15px;height:15px;display:inline-flex;align-items:center;justify-content:center;color:var(--muted-fg);pointer-events:none}
.search-icon svg{width:15px;height:15px;display:block}
.search-kbd{position:absolute;right:7px;top:50%;transform:translateY(-50%);min-width:22px;height:20px;padding:0 5px;border-radius:4px;border:1px solid var(--border);background:var(--card);color:var(--muted-fg);font:11px/18px ui-monospace,monospace;text-align:center;pointer-events:none}
.search-results{position:fixed;top:48px;left:8px;right:8px;width:auto;max-width:360px;margin-left:auto;max-height:min(380px,calc(100dvh - 96px));overflow:auto;background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:0 12px 32px rgba(0,0,0,.16);display:none;z-index:60;padding:6px}
.search-results.open{display:block}
.search-item{display:block;padding:8px 10px;border-radius:7px;color:var(--fg);text-decoration:none}
.search-item:hover,.search-item.selected{background:var(--muted)}
.search-item-title{font-weight:600;font-size:13px}.search-item-meta{font-size:11.5px;color:var(--muted-fg)}.search-item-snip{font-size:12px;color:var(--muted-fg);margin-top:2px;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.btn{height:32px;padding:0 11px;border-radius:8px;border:1px solid var(--border);background:var(--card);color:var(--fg);font-size:13px;font-weight:500;cursor:pointer;display:inline-flex;align-items:center;gap:6px;white-space:nowrap}
.btn-icon{width:17px;height:17px;flex:0 0 17px;display:inline-flex;align-items:center;justify-content:center}
.btn-icon svg{width:17px;height:17px;display:block}
@media(max-width:959px){.brand:hover,.btn:hover{background:var(--muted)}}.menu-btn{display:none}
.backdrop{display:none;position:fixed;inset:56px 0 0 0;background:rgba(0,0,0,.42);z-index:45;backdrop-filter:blur(2px)}
.backdrop.open{display:block}
.mobile-nav{display:none}
@media(max-width:959px){.mobile-nav{display:block;position:fixed;left:0;top:56px;width:272px;max-width:82vw;height:calc(100dvh - 56px);overflow:auto;padding:12px 12px 8px;border-right:1px solid var(--border);background:var(--bg);z-index:50;box-shadow:0 12px 32px rgba(0,0,0,.22);transform:translateX(-100%);visibility:hidden;pointer-events:none;transition:transform .2s ease}.mobile-nav.open{transform:translateX(0);visibility:visible;pointer-events:auto}}
.shell{max-width:1440px;margin:0 auto;display:grid;grid-template-columns:256px minmax(0,1fr) 228px;min-height:calc(100vh - 56px)}
.shell.no-toc{grid-template-columns:256px minmax(0,1fr)}
.shell.no-sidebar{grid-template-columns:minmax(0,1fr)}
.shell.no-sidebar.has-toc{grid-template-columns:minmax(0,1fr) 228px}
.dir-grid{display:flex;flex-direction:column;gap:12px;margin-top:20px}
.dir-card{border:1px solid var(--border);border-radius:var(--radius);background:var(--card);padding:12px 16px}
.dir-card-head{display:flex;align-items:center;justify-content:space-between;gap:8px;font-weight:600;font-size:15px;cursor:pointer;list-style:none}
.dir-card-head::-webkit-details-marker{display:none}
.dir-list{list-style:none;margin:10px 0 0;padding:0;display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:4px 12px}
.dir-list li{margin:0}
.dir-list a{display:block;padding:4px 8px;border-radius:6px;color:var(--muted-fg);font-size:13.5px}
.dir-list a:hover{background:var(--muted)}
.sidebar{position:sticky;top:56px;height:calc(100vh - 56px);overflow:auto;padding:12px 12px 8px;border-right:1px solid var(--border);background:var(--bg)}
.sec-title{font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.06em;color:var(--muted-fg);padding:12px 10px 6px}
.nav-link{display:block;padding:7px 10px;border-radius:7px;font-size:13.5px;color:var(--muted-fg);margin-bottom:2px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.nav-link:hover{background:var(--muted);}
.nav-link.active{background:var(--muted);color:var(--fg);font-weight:600;border-left:2px solid var(--accent)}
.content{min-width:0;padding:28px 36px 56px;max-width:820px;width:100%;margin:0 auto;overflow-wrap:anywhere}
.badge{display:inline-block;padding:2px 10px;border-radius:999px;background:var(--muted);border:1px solid var(--border);color:var(--muted-fg);font-size:12px;font-weight:600;margin-bottom:10px}
.content h1{font-size:32px;line-height:1.2;margin:0 0 10px;letter-spacing:-.02em}
.lead{font-size:15.5px;color:var(--muted-fg);margin:0 0 24px}
.content h2{font-size:22px;margin:30px 0 10px;padding-bottom:6px;border-bottom:1px solid var(--border);scroll-margin-top:72px}
.content h3{font-size:17px;margin:22px 0 8px;scroll-margin-top:72px}
.content h4,.content h5,.content h6{font-size:15px;margin:18px 0 6px;scroll-margin-top:72px}
.anchor{margin-left:8px;font-weight:500;font-size:.85em;color:var(--muted-fg)}
.content p{margin:12px 0;font-size:15px}
.content ul,.content ol{margin:10px 0 14px;padding-left:22px}.content li{margin:5px 0;font-size:15px}
.content li>ul,.content li>ol{margin:4px 0}
.task-box{margin-right:6px;vertical-align:middle;accent-color:var(--tok-kw)}
.content code{display:inline;vertical-align:baseline;text-align:left;line-height:1.35;padding:1px 6px;border-radius:5px;background:var(--inline-code-bg);border:1px solid var(--code-border);color:var(--inline-code-fg);font-size:.86em;font-family:'MesloLGS Nerd Font Mono','JetBrains Mono','SF Mono',Menlo,Monaco,Consolas,ui-monospace,monospace;word-break:break-word;box-decoration-break:clone}
.content kbd{display:inline-flex;align-items:center;justify-content:center;vertical-align:baseline;text-align:center;line-height:1.35;padding:1px 6px;border-radius:5px;border:1px solid var(--border);background:var(--muted);font-size:.82em;font-family:'MesloLGS Nerd Font Mono','JetBrains Mono','SF Mono',Menlo,Monaco,Consolas,ui-monospace,monospace;box-shadow:inset 0 -1px 0 var(--border)}
.content mark{padding:1px 5px;border-radius:4px;background:color-mix(in srgb,var(--warn) 25%,transparent);color:var(--fg);box-decoration-break:clone;-webkit-box-decoration-break:clone}
.content sup,.content sub{font-size:.76em;line-height:0}
.content dl{margin:16px 0;padding:12px 16px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card)}
.content dt{font-weight:700;font-size:14.5px;margin-top:10px;color:var(--fg)}.content dt:first-child{margin-top:0}
.content dd{margin:4px 0 8px 16px;font-size:14px;color:var(--muted-fg)}
.math-inline{padding:2px 7px;border-radius:5px;background:var(--muted);color:var(--tok-fn);font-style:italic}
.math-display{margin:16px 0;padding:14px 18px;border:1px solid var(--border);border-radius:var(--radius);background:var(--muted);text-align:center;overflow-x:auto}
.math-display code{border:0;background:transparent;font-size:14.5px;color:var(--tok-fn)}
.content details{margin:16px 0;padding:12px 16px;border:1px solid var(--border);border-radius:var(--radius);background:var(--muted)}
.content details>summary{cursor:pointer;font-weight:600;font-size:14.5px}
.content img{max-width:100%;border-radius:8px;vertical-align:middle}
.content img:not([height]){height:auto}
.content blockquote{margin:16px 0;padding:10px 16px;border-left:3px solid var(--accent);background:var(--muted);border-radius:0 8px 8px 0;color:var(--muted-fg)}
.content blockquote>p:first-child{margin-top:0}.content blockquote>p:last-child{margin-bottom:0}
.callout{margin:16px 0;padding:12px 16px;border:1px solid var(--border);border-left:4px solid var(--info);border-radius:8px;background:var(--muted)}
.callout-title{font-weight:700;font-size:12.5px;margin-bottom:4px;text-transform:uppercase;letter-spacing:.05em}
.callout-tip{border-left-color:var(--tip)}.callout-tip .callout-title{color:var(--tip)}
.callout-warning{border-left-color:var(--warn)}.callout-warning .callout-title{color:var(--warn)}
.callout-danger,.callout-caution{border-left-color:var(--danger)}.callout-danger .callout-title,.callout-caution .callout-title{color:var(--danger)}
.callout-note,.callout-info{border-left-color:var(--info)}.callout-note .callout-title,.callout-info .callout-title{color:var(--info)}
.callout-important{border-left-color:var(--important)}.callout-important .callout-title{color:var(--important)}
.callout-details summary{cursor:pointer;font-weight:600;font-size:14px;list-style:none}.callout-details summary::-webkit-details-marker{display:none}
.content hr{border:0;border-top:1px solid var(--border);margin:24px 0}
.code-wrap{position:relative;margin:16px 0;border:1px solid var(--border);border-radius:var(--radius-md);overflow:hidden;background:var(--code-bg);max-width:100%}
.code-head{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:8px 12px;background:var(--muted);border-bottom:1px solid var(--border);font-size:12px;font-weight:600;color:var(--fg)}
.copy-btn{display:inline-flex;align-items:center;justify-content:center;height:30px;padding:0 8px;border:1px solid var(--border);background:var(--card);color:var(--fg);border-radius:var(--radius-sm);font-size:11px;font-weight:600;box-shadow:var(--shadow);cursor:pointer}
.copy-btn:hover{background:var(--toolbar-hover)}
.code-wrap pre{margin:0;padding:12px 0;overflow-x:auto;font-size:13.5px;line-height:1.58;tab-size:2;font-family:'MesloLGS Nerd Font Mono','JetBrains Mono','SF Mono',Menlo,Monaco,Consolas,ui-monospace,monospace;color:var(--code-fg);max-width:100%}
.code-wrap pre code{display:block;padding:0;border:0;background:transparent;color:inherit;font-size:inherit;text-align:left;line-height:inherit;word-break:normal}
.code-line{display:flex;padding:0 16px 0 0;min-height:1.58em}
.code-line.hl{background:var(--code-hl);box-shadow:inset 3px 0 0 var(--tok-kw)}
.code-ln{flex:0 0 42px;padding-right:12px;text-align:right;color:var(--code-ln);user-select:none;opacity:.85}
.code-txt{flex:1 1 auto;white-space:pre}
.mermaid-card{margin:16px 0;border:1px solid var(--border);border-radius:var(--radius);overflow:hidden;background:var(--card);max-width:100%}
.mermaid-head{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:8px 12px;background:var(--muted);border-bottom:1px solid var(--border);font-size:12px;font-weight:600;color:var(--fg)}
.mermaid-body{padding:14px;overflow-x:auto;display:flex;justify-content:center}
.mermaid-body svg{display:block;max-width:100%;height:auto;font-family:Inter,ui-sans-serif,system-ui,-apple-system,Segoe UI,Roboto,sans-serif}
.tok-kw{color:var(--tok-kw);font-weight:700}.tok-ctrl{color:var(--tok-ctrl);font-weight:700}.tok-self{color:var(--tok-self);font-weight:700}.tok-op{color:var(--tok-op);font-weight:400}.tok-assign{color:var(--tok-assign);font-weight:400}.tok-fn{color:var(--tok-fn);font-weight:700}.tok-ty{color:var(--tok-ty);font-weight:400}.tok-prim{color:var(--tok-prim);font-weight:400}.tok-param{color:var(--tok-param);font-weight:400}.tok-str{color:var(--tok-str);font-weight:400}.tok-esc{color:var(--tok-esc);font-weight:400}.tok-num{color:var(--tok-num);font-weight:400}.tok-cmt{color:var(--tok-cmt);font-style:italic;font-weight:400}.tok-mac{color:var(--tok-mac);font-weight:700}.tok-lt{color:var(--tok-fn);font-weight:400}.tok-prop{color:var(--tok-prop);font-weight:400}.tok-const{color:var(--tok-const);font-weight:700}.tok-punc{color:var(--tok-punc);font-weight:400}.tok-col{color:var(--tok-col);font-weight:400}.tok-semi{color:var(--tok-semi);font-weight:400}.tok-dot{color:var(--tok-dot);font-weight:700}.tok-b0{color:var(--tok-b0);font-weight:400}.tok-b1{color:var(--tok-b1);font-weight:400}.tok-b2{color:var(--tok-b2);font-weight:400}.tok-b3{color:var(--tok-b3);font-weight:400}.tok-b4{color:var(--tok-b4);font-weight:400}.tok-b5{color:var(--tok-b5);font-weight:400}.tok-add{color:var(--tok-add);font-weight:400}.tok-del{color:var(--tok-del);font-weight:400}.tok-dhdr{color:var(--tok-dhdr);font-weight:400}
.table-wrap{overflow-x:auto;-webkit-overflow-scrolling:touch;margin:16px 0;border:1px solid var(--border);border-radius:var(--radius);max-width:100%}
.code-wrap pre:focus-visible,.table-wrap:focus-visible{outline:2px solid var(--link);outline-offset:-2px}
table{width:100%;border-collapse:collapse;font-size:13.5px}th,td{padding:10px 12px;text-align:left;border-bottom:1px solid var(--border)}th{background:var(--muted);font-weight:600}tbody tr:last-child td{border-bottom:0}
.pager{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-top:36px;padding-top:20px;border-top:1px solid var(--border)}
.pager-card{display:block;padding:12px 14px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card);color:var(--fg);min-width:0}
.pager-card:hover{background:var(--muted);}.pager-label{font-size:11.5px;color:var(--muted-fg)}.pager-title{font-weight:600;font-size:14px;overflow-wrap:anywhere;white-space:normal}.pager-next{text-align:right}
.toc{align-self:start;position:sticky;top:72px;max-height:calc(100vh - 88px);overflow-y:auto;padding:16px;border-left:1px solid var(--border)}
.sidebar,.toc,.code-wrap pre,.table-wrap,.search-results,.mermaid-body,.math-display{scrollbar-width:none;-ms-overflow-style:none}
.sidebar::-webkit-scrollbar,.toc::-webkit-scrollbar,.code-wrap pre::-webkit-scrollbar,.table-wrap::-webkit-scrollbar,.search-results::-webkit-scrollbar,.mermaid-body::-webkit-scrollbar,.math-display::-webkit-scrollbar{width:0;height:0;display:none}
.toc-title{font-size:11.5px;font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--muted-fg);margin-bottom:10px}
.toc a{display:flex;align-items:center;min-height:30px;line-height:1.35;font-size:12.5px;color:var(--muted-fg);padding:4px 8px;border-left:2px solid transparent;border-radius:6px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.toc a:hover{background:var(--muted);}.toc a.active{color:var(--fg);font-weight:600;border-left-color:var(--accent)}.toc a.lvl3{padding-left:18px}.toc a.lvl4{padding-left:28px}
.toc-disclosure{display:none;margin:0 0 20px;padding:10px 14px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card)}
.toc-disclosure>summary{cursor:pointer;font-size:13.5px;font-weight:600;color:var(--fg)}
.toc-disclosure>summary:focus-visible{outline:2px solid var(--link);outline-offset:2px;border-radius:4px}
.toc-disclosure-links{display:flex;flex-direction:column;gap:2px;margin-top:8px}
.toc-disclosure-links a{display:block;padding:4px 8px;border-radius:6px;color:var(--muted-fg);font-size:13px;border-left:2px solid transparent}
.toc-disclosure-links a:hover{background:var(--muted)}
.toc-disclosure-links a.active{color:var(--fg);border-left-color:var(--accent)}
.toc-disclosure-links a.lvl3{padding-left:18px}.toc-disclosure-links a.lvl4{padding-left:28px}
footer{margin-top:40px;padding-top:16px;border-top:1px solid var(--border);font-size:12.5px;color:var(--muted-fg)}
.hmr-err{position:fixed;bottom:16px;right:16px;max-width:min(420px,calc(100vw - 32px));padding:12px 14px;border-radius:10px;background:#7f1d1d;color:#fef2f2;font-size:12.5px;z-index:90;box-shadow:0 10px 28px rgba(0,0,0,.35)}
.shell.no-toc .content,.shell.no-sidebar .content{max-width:820px}
.sidebar{height:calc(100dvh - 56px)}
.toc{max-height:calc(100dvh - 88px)}
.code-wrap pre,.table-wrap,.mermaid-body,.math-display{scrollbar-width:thin;scrollbar-color:color-mix(in srgb,var(--muted-fg) 42%,transparent) transparent}
.code-wrap pre::-webkit-scrollbar,.table-wrap::-webkit-scrollbar,.mermaid-body::-webkit-scrollbar,.math-display::-webkit-scrollbar{display:block;width:7px;height:7px}
.code-wrap pre::-webkit-scrollbar-thumb,.table-wrap::-webkit-scrollbar-thumb,.mermaid-body::-webkit-scrollbar-thumb,.math-display::-webkit-scrollbar-thumb{border-radius:999px;background:color-mix(in srgb,var(--muted-fg) 42%,transparent)}
.code-wrap pre code{width:max-content;min-width:100%}
.code-ln{position:sticky;left:0;background:var(--code-bg)}
.code-line.hl .code-ln{background:var(--code-hl)}
.mermaid-body{justify-content:safe center}
.mermaid-body svg{max-width:none;flex:0 0 auto}
.home-hero{padding:28px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card);margin-bottom:24px}
.home-hero h1{margin:0 0 10px;font-size:34px;letter-spacing:-.025em}
.home-actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:18px}
.home-btn{display:inline-flex;align-items:center;gap:6px;height:38px;padding:0 16px;border-radius:8px;border:1px solid var(--border);background:var(--card);color:var(--fg);font-size:13.5px;font-weight:600;text-decoration:none}
.home-btn.primary{background:var(--accent);color:var(--accent-fg);border-color:var(--accent)}
.home-btn:hover{background:var(--muted)}
.home-btn.primary:hover{background:color-mix(in srgb,var(--accent) 92%,var(--bg))}
.home-card-rows{display:flex;flex-direction:column;gap:12px;margin:20px 0}
.home-card-row{display:flex;align-items:stretch;gap:12px;width:100%}
.home-stats{margin:20px 0}
.home-stat{flex:1 1 0;min-width:0;padding:16px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card)}
.home-stat-val{font-size:22px;font-weight:700;letter-spacing:-.02em}
.home-stat-lbl{font-size:12.5px;color:var(--muted-fg);margin-top:4px}
.home-features{margin:20px 0}
.home-feature{flex:1 1 0;min-width:0;display:flex;flex-direction:column;gap:6px;padding:16px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card);color:var(--fg);text-decoration:none}
a.home-feature:hover{background:var(--muted)}
.home-feature-title{font-size:15px;font-weight:600;color:var(--fg)}
.home-feature-desc{font-size:13.5px;color:var(--muted-fg);line-height:1.45}
.dir-tree{margin-top:20px;padding:12px 14px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card)}
.dir-tree-list,.dir-tree-children{list-style:none;margin:0;padding:0}
.dir-tree-children{margin-top:2px;margin-left:14px;padding-left:10px;border-left:1px solid var(--border)}
.dir-tree-item{margin:2px 0}
.dir-tree-branch{margin:0;padding:0;border:0;background:transparent}
.dir-tree-row{display:flex;align-items:center;gap:8px;min-height:34px;padding:4px 8px;border-radius:7px;cursor:pointer;list-style:none;font-size:14px;font-weight:600;color:var(--fg)}
.dir-tree-row::-webkit-details-marker{display:none}
.dir-tree-row:hover,.dir-tree-leaf:hover{background:var(--muted)}
.dir-tree-chevron{width:14px;height:14px;flex:0 0 14px;display:inline-flex;align-items:center;justify-content:center;color:var(--muted-fg);transition:transform .15s}
.dir-tree-chevron::before{content:"";width:6px;height:6px;border-right:1.8px solid currentColor;border-bottom:1.8px solid currentColor;transform:rotate(-45deg)}
.dir-tree-branch[open]>.dir-tree-row>.dir-tree-chevron{transform:rotate(90deg)}
.dir-tree-link,.dir-tree-label{flex:1 1 auto;min-width:0;color:var(--fg);text-decoration:none;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.dir-tree-leaf{display:flex;align-items:center;min-height:32px;padding:4px 8px 4px 28px;border-radius:7px;font-size:13.5px;color:var(--muted-fg);text-decoration:none;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.dir-filter{width:100%;height:40px;padding:0 14px;border-radius:9px;border:1px solid var(--border);background:var(--card);color:var(--fg);font-size:14px;margin:14px 0 8px;outline:none}
.dir-filter:focus{border-color:var(--accent)}
.dir-badge{font-size:11.5px;font-weight:600;color:var(--muted-fg);padding:2px 8px;border-radius:999px;background:var(--muted);border:1px solid var(--border);flex-shrink:0}
.dir-sub{grid-column:1 / -1;margin-left:12px;border-left:1px solid var(--border);padding-left:8px}
.dir-group{grid-column:1 / -1}
.locked-notice{margin:24px 0;padding:24px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card)}
.locked-notice h2{margin:0 0 8px;border:0;padding:0;font-size:20px}
.locked-notice p{margin:0;color:var(--muted-fg)}
.top-nav{display:flex;align-items:center;gap:4px;min-width:0;overflow:hidden}
.top-nav-link{display:inline-flex;align-items:center;height:32px;padding:0 10px;border-radius:7px;font-size:13.5px;font-weight:500;color:var(--fg);white-space:nowrap}
.top-nav-link:hover{background:var(--muted)}
.locale-switcher{position:relative}
.locale-btn{list-style:none}
.locale-btn::-webkit-details-marker{display:none}
.locale-menu{position:absolute;right:0;top:calc(100% + 6px);min-width:140px;padding:4px;border:1px solid var(--border);border-radius:var(--radius);background:var(--card);box-shadow:0 12px 28px rgba(0,0,0,.16);display:flex;flex-direction:column;gap:2px;z-index:65}
.locale-link{display:block;padding:6px 10px;border-radius:6px;font-size:13px;color:var(--fg);white-space:nowrap}
.locale-link:hover,.locale-link.active{background:var(--muted)}
.footer-item{display:inline-flex;align-items:center;gap:4px;vertical-align:middle}
.footer-icon{width:14px;height:14px;object-fit:contain;vertical-align:middle}
@media(min-width:1180px){.shell,.shell.no-toc{grid-template-columns:256px minmax(0,1fr) 228px}.shell.no-sidebar.has-toc{grid-template-columns:minmax(0,1fr) 228px}.toc{display:block}.toc-disclosure{display:none}}
@media(max-width:1179px){.toc-disclosure{display:block}}
@media(min-width:960px) and (max-width:1179px){.shell,.shell.no-toc{grid-template-columns:256px minmax(0,1fr)}.shell.no-sidebar.has-toc{grid-template-columns:minmax(0,1fr)}.toc{display:none}}
@media(max-width:959px){.shell,.shell.no-toc,.shell.no-sidebar,.shell.no-sidebar.has-toc{grid-template-columns:minmax(0,1fr)}.toc{display:none}.menu-btn{display:inline-flex}.sidebar{display:block;position:fixed;left:0;top:56px;width:272px;max-width:82vw;z-index:50;box-shadow:0 12px 32px rgba(0,0,0,.22);transform:translateX(-100%);visibility:hidden;pointer-events:none;transition:transform .2s ease}.sidebar.open{transform:translateX(0);visibility:visible;pointer-events:auto}.backdrop{display:block;opacity:0;visibility:hidden;transition:opacity .2s ease}.backdrop.open{opacity:1;visibility:visible}.content{padding:20px 0 40px;padding-inline:16px;max-width:100%;overflow-x:clip}.content h1{font-size:26px}}
@media(max-width:899px),(max-height:539px){html,body,*{scrollbar-width:none;-ms-overflow-style:none}html::-webkit-scrollbar,body::-webkit-scrollbar,*::-webkit-scrollbar{width:0;height:0;display:none}}
@media(max-width:767px){.content{padding-inline:12px}}
@media(max-width:479px){.content{padding-inline:8px}}
@media(max-width:599px){.pager,.dir-list{grid-template-columns:minmax(0,1fr)}.home-card-row{flex-direction:column}footer{display:flex;flex-direction:column;gap:6px}}
@media(max-width:767px){.topbar{padding:0 8px;gap:4px}.top-nav{display:none}.brand{gap:6px;padding:4px}.brand-name{max-width:min(46vw,180px)}.top-actions{gap:4px}.btn{width:34px;padding:0;justify-content:center}.btn-label{display:none}.search-wrap{width:124px;max-width:38vw}.search-kbd{display:none}.search-input{padding-left:34px;padding-right:8px}}
@media(max-width:559px){.search-kbd{display:none}}
@media(max-width:239px){.search-wrap{width:42px;max-width:none}.search-input{padding:0;padding-left:34px;color:transparent}.search-input::placeholder{color:transparent}.search-icon{left:11px}.brand-name{display:none}.theme-btn{display:none}}
</style></head><body>"#;
pub(crate) const HTML_TOPBAR_START: &str = "<header class=\"topbar\"><a class=\"brand\" href=\"";
pub(crate) const HTML_TOPBAR_MARK_OPEN: &str = "\"><span class=\"brand-mark\">";
pub(crate) const HTML_TOPBAR_MARK_CLOSE: &str = "</span><span class=\"brand-name\">";
pub(crate) const HTML_TOPBAR_LOGO_PREFIX: &str = "\"><img class=\"brand-logo\" src=\"";
pub(crate) const HTML_TOPBAR_LOGO_ALT: &str = "\" alt=\"";
pub(crate) const HTML_TOPBAR_LOGO_SUFFIX: &str =
    "\" width=\"28\" height=\"28\"><span class=\"brand-name\">";
pub(crate) const HTML_TOPBAR_BRAND_END: &str = "</span></a>";
pub(crate) const HTML_TOPBAR_NAV_OPEN: &str =
    "<nav class=\"top-nav\" aria-label=\"Primary navigation\">";
pub(crate) const HTML_TOPBAR_NAV_LINK_OPEN: &str = "<a class=\"top-nav-link\" href=\"";
pub(crate) const HTML_TOPBAR_NAV_CLOSE: &str = "</nav>";
pub(crate) const HTML_TOPBAR_ACTIONS_OPEN: &str = "<div class=\"top-actions\">";
pub(crate) const HTML_TOPBAR_DIR_BTN_OPEN: &str = "<a class=\"btn dir-btn\" href=\"";
pub(crate) const HTML_LOCALE_OPEN: &str = "<details class=\"locale-switcher\"><summary class=\"btn locale-btn\" aria-label=\"Switch language\"><span class=\"btn-label\">";
pub(crate) const HTML_LOCALE_LIST_OPEN: &str = "</span></summary><div class=\"locale-menu\">";
pub(crate) const HTML_LOCALE_LINK_OPEN: &str = "<a class=\"locale-link\" href=\"";
pub(crate) const HTML_LOCALE_LINK_ACTIVE_OPEN: &str =
    "<a class=\"locale-link active\" aria-current=\"true\" href=\"";
pub(crate) const HTML_LOCALE_CLOSE: &str = "</div></details>";
pub(crate) const BRAND_PREFIX_EUV: &str = "euv";
pub(crate) const HTML_TOPBAR_DIR_CLOSE: &str = "\" aria-label=\"Open full documentation directory\"><span class=\"btn-icon\" aria-hidden=\"true\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\"><path d=\"M4 5h6v6H4zM14 5h6v6h-6zM4 15h6v6H4zM14 15h6v6h-6z\"/></svg></span><span class=\"btn-label\">Directory</span></a><div class=\"search-wrap\"><span class=\"search-icon\" aria-hidden=\"true\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-4-4\"/></svg></span><input id=\"euv-search\" class=\"search-input\" type=\"search\" placeholder=\"Search... (/)\" autocomplete=\"off\" role=\"combobox\" aria-autocomplete=\"list\" aria-controls=\"euv-search-res\" aria-expanded=\"false\" aria-activedescendant=\"\" aria-label=\"Search documentation\"><kbd class=\"search-kbd\">/</kbd><div id=\"euv-search-res\" class=\"search-results\" role=\"listbox\"></div></div><button id=\"euv-theme\" class=\"btn theme-btn\" type=\"button\" aria-label=\"Toggle theme\"><span class=\"btn-icon\" aria-hidden=\"true\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\"><circle cx=\"12\" cy=\"12\" r=\"8\"/><path d=\"M12 4v16\"/></svg></span><span id=\"euv-theme-label\" class=\"btn-label\">Theme</span></button><button id=\"euv-menu\" class=\"btn menu-btn\" type=\"button\" aria-label=\"Open navigation menu\" aria-expanded=\"false\" aria-controls=\"euv-mobile-nav\"><span class=\"btn-icon\" aria-hidden=\"true\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"><path d=\"M4 7h16M4 12h16M4 17h16\"/></svg></span><span class=\"btn-label\">Menu</span></button></div></header><div id=\"euv-backdrop\" class=\"backdrop\"></div>";
pub(crate) const HTML_MOBILE_NAV_OPEN: &str = "<aside id=\"euv-mobile-nav\" class=\"mobile-nav\" aria-label=\"Mobile navigation\"><nav class=\"mobile-nav-primary\" aria-label=\"Primary navigation\">";
pub(crate) const HTML_MOBILE_NAV_HOME_LINK_OPEN: &str = "<a class=\"nav-link\" href=\"";
pub(crate) const HTML_MOBILE_NAV_HOME_LINK_CLOSE: &str = "\">Home</a>";
pub(crate) const HTML_MOBILE_NAV_DIRECTORY_LINK_OPEN: &str = "<a class=\"nav-link\" href=\"";
pub(crate) const HTML_MOBILE_NAV_DIRECTORY_LINK_CLOSE: &str = "\">Directory</a>";
pub(crate) const HTML_MOBILE_NAV_SECTIONS_OPEN: &str = "</nav><div class=\"mobile-nav-sections\">";
pub(crate) const HTML_MOBILE_NAV_CLOSE: &str = "</div></aside>";
pub(crate) const HTML_SHELL_OPEN: &str = "<div class=\"shell\">";
pub(crate) const HTML_SHELL_NO_TOC_OPEN: &str = "<div class=\"shell no-toc\">";
pub(crate) const HTML_SHELL_NO_SIDEBAR_OPEN: &str = "<div class=\"shell no-sidebar\">";
pub(crate) const HTML_SHELL_NO_SIDEBAR_TOC_OPEN: &str = "<div class=\"shell no-sidebar has-toc\">";
pub(crate) const HTML_MAIN_OPEN: &str = "<main class=\"content\">";
pub(crate) const HTML_DIR_GRID_OPEN: &str = "<div class=\"dir-grid\">";
pub(crate) const HTML_DIR_CARD_OPEN: &str =
    "<details class=\"dir-card\" open><summary class=\"dir-card-head\">";
pub(crate) const HTML_DIR_CARD_COLLAPSED_OPEN: &str =
    "<details class=\"dir-card\"><summary class=\"dir-card-head\">";
pub(crate) const HTML_DIR_CARD_LIST_OPEN: &str = "</summary><ul class=\"dir-list\">";
pub(crate) const HTML_DIR_CARD_CLOSE: &str = "</ul></details>";
/// Opening markup for balanced static HTML home stat card rows.
pub(crate) const HTML_HOME_STATS_OPEN: &str = "<div class=\"home-card-rows home-stats\">";
/// Opening markup for balanced static HTML home feature card rows.
pub(crate) const HTML_HOME_FEATURES_OPEN: &str = "<div class=\"home-card-rows home-features\">";
/// Opening markup for one equal-width static HTML home card row.
pub(crate) const HTML_HOME_CARD_ROW_OPEN: &str = "<div class=\"home-card-row\">";
/// Opening markup for a static HTML home stat card value container.
pub(crate) const HTML_HOME_STAT_OPEN: &str =
    "<div class=\"home-stat\"><div class=\"home-stat-val\">";
/// Transition markup between static HTML home stat value and label containers.
pub(crate) const HTML_HOME_STAT_MID: &str = "</div><div class=\"home-stat-lbl\">";
/// Closing markup for a static HTML home stat card.
pub(crate) const HTML_HOME_STAT_CLOSE: &str = "</div></div>";
/// Opening markup for a linked static HTML home feature card.
pub(crate) const HTML_HOME_FEAT_LINK_OPEN: &str = "<a class=\"home-feature\" href=\"";
/// Opening markup for a non-linked static HTML home feature card.
pub(crate) const HTML_HOME_FEAT_DIV_OPEN: &str =
    "<div class=\"home-feature\"><div class=\"home-feature-title\">";
/// Opening markup for a linked static HTML home feature title.
pub(crate) const HTML_HOME_FEAT_TITLE_OPEN: &str = "<div class=\"home-feature-title\">";
/// Transition markup between static HTML home feature title and description containers.
pub(crate) const HTML_HOME_FEAT_TITLE_MID: &str = "</div><div class=\"home-feature-desc\">";
/// Closing markup for a non-linked static HTML home feature card.
pub(crate) const HTML_HOME_FEAT_CLOSE_DIV: &str = "</div></div>";
/// Closing markup for a linked static HTML home feature card.
pub(crate) const HTML_HOME_FEAT_CLOSE_LINK: &str = "</div></a>";
/// External anchor target attributes appended for cross-origin links.
pub(crate) const HTML_EXT_LINK_ATTRS: &str = "\" target=\"_blank\" rel=\"noopener noreferrer\">";
/// Opening markup for the static HTML home collapsible directory tree container.
pub(crate) const HTML_DIR_TREE_OPEN: &str =
    "<nav class=\"dir-tree\" aria-label=\"Documentation directory\"><ul class=\"dir-tree-list\">";
/// Closing markup for the static HTML home collapsible directory tree container.
pub(crate) const HTML_DIR_TREE_CLOSE: &str = "</ul></nav>";
/// Opening markup for one static HTML directory tree list item.
pub(crate) const HTML_DIR_TREE_ITEM_OPEN: &str = "<li class=\"dir-tree-item\">";
/// Opening markup for a collapsed collapsible static HTML directory tree branch.
pub(crate) const HTML_DIR_TREE_BRANCH_OPEN: &str = "<details class=\"dir-tree-branch\"><summary class=\"dir-tree-row\"><span class=\"dir-tree-chevron\" aria-hidden=\"true\"></span>";
/// Opening markup for a navigable branch label link in the static HTML directory tree.
pub(crate) const HTML_DIR_TREE_LINK_OPEN: &str = "<a class=\"dir-tree-link\" href=\"";
/// Opening markup for a non-link branch label in the static HTML directory tree.
pub(crate) const HTML_DIR_TREE_LABEL_OPEN: &str = "<span class=\"dir-tree-label\">";
/// Opening markup for a directory count badge in the static HTML directory tree.
pub(crate) const HTML_DIR_TREE_BADGE_OPEN: &str = "<span class=\"dir-badge\">";
/// Transition markup from branch summary to nested child list in the static HTML directory tree.
pub(crate) const HTML_DIR_TREE_CHILDREN_OPEN: &str = "</summary><ul class=\"dir-tree-children\">";
/// Closing markup for a collapsible branch in the static HTML directory tree.
pub(crate) const HTML_DIR_TREE_BRANCH_CLOSE: &str = "</ul></details></li>";
/// Opening markup for a leaf entry link in the static HTML directory tree.
pub(crate) const HTML_DIR_TREE_LEAF_OPEN: &str = "<a class=\"dir-tree-leaf\" href=\"";
pub(crate) const HTML_DIR_TITLE: &str = "Full Documentation Directory";
pub(crate) const HTML_DIR_SUBTITLE: &str =
    "Browse every project and page in this documentation site.";
pub(crate) const HTML_SIDEBAR_OPEN: &str =
    "<aside id=\"euv-sidebar\" class=\"sidebar\" aria-label=\"Sidebar navigation\">";
pub(crate) const HTML_SIDEBAR_CLOSE: &str = "</aside><main class=\"content\">";
pub(crate) const HTML_SEC_OPEN: &str = "<div class=\"sec-title\">";
pub(crate) const HTML_SEC_CLOSE: &str = "</div>";
pub(crate) const HTML_NAV_LINK_OPEN: &str = "<a class=\"nav-link\" href=\"";
pub(crate) const HTML_NAV_LINK_ACTIVE_OPEN: &str =
    "<a class=\"nav-link active\" aria-current=\"page\" href=\"";
pub(crate) const HTML_LINK_MID: &str = "\">";
pub(crate) const HTML_LINK_CLOSE: &str = "</a>";
pub(crate) const HTML_BADGE_OPEN: &str = "<div class=\"badge\">";
pub(crate) const HTML_BADGE_CLOSE: &str = "</div><h1>";
pub(crate) const HTML_H1_CLOSE: &str = "</h1>";
pub(crate) const HTML_LEAD_OPEN: &str = "<p class=\"lead\">";
pub(crate) const HTML_P_OPEN: &str = "<p>";
pub(crate) const HTML_P_CLOSE: &str = "</p>";
pub(crate) const HTML_UL_OPEN: &str = "<ul>";
pub(crate) const HTML_UL_CLOSE: &str = "</ul>";
pub(crate) const HTML_OL_OPEN: &str = "<ol>";
pub(crate) const HTML_OL_CLOSE: &str = "</ol>";
pub(crate) const HTML_LI_OPEN: &str = "<li>";
pub(crate) const HTML_LI_CLOSE: &str = "</li>";
pub(crate) const HTML_STRONG_OPEN: &str = "<strong>";
pub(crate) const HTML_STRONG_CLOSE: &str = "</strong>";
pub(crate) const HTML_EM_OPEN: &str = "<em>";
pub(crate) const HTML_EM_CLOSE: &str = "</em>";
pub(crate) const HTML_DEL_OPEN: &str = "<del>";
pub(crate) const HTML_DEL_CLOSE: &str = "</del>";
pub(crate) const HTML_INLINE_CODE_OPEN: &str = "<code>";
pub(crate) const HTML_INLINE_CODE_CLOSE: &str = "</code>";
pub(crate) const HTML_BR: &str = "<br>";
pub(crate) const HTML_TASK_CHECKED: &str =
    "<input class=\"task-box\" type=\"checkbox\" disabled checked>";
pub(crate) const HTML_TASK_UNCHECKED: &str =
    "<input class=\"task-box\" type=\"checkbox\" disabled>";
pub(crate) const HTML_QUOTE_OPEN: &str = "<blockquote>";
pub(crate) const HTML_QUOTE_CLOSE: &str = "</blockquote>";
pub(crate) const HTML_HR: &str = "<hr>";
pub(crate) const HTML_CODE_WRAP_OPEN: &str =
    "<div class=\"code-wrap\"><div class=\"code-head\"><span>";
pub(crate) const HTML_CODE_HEAD_MID: &str = "</span><button class=\"copy-btn\" type=\"button\">Copy</button></div><pre tabindex=\"0\" role=\"region\" aria-label=\"Code block\"><code class=\"language-";
pub(crate) const HTML_CODE_CLOSE: &str = "</code></pre></div>";
pub(crate) const HTML_TABLE_OPEN: &str =
    "<div class=\"table-wrap\" tabindex=\"0\" role=\"region\" aria-label=\"Table\"><table>";
pub(crate) const HTML_THEAD_OPEN: &str = "<thead><tr>";
pub(crate) const HTML_THEAD_CLOSE: &str = "</tr></thead>";
pub(crate) const HTML_TBODY_OPEN: &str = "<tbody>";
pub(crate) const HTML_TBODY_CLOSE: &str = "</tbody>";
pub(crate) const HTML_TR_OPEN: &str = "<tr>";
pub(crate) const HTML_TR_CLOSE: &str = "</tr>";
pub(crate) const HTML_TH_OPEN: &str = "<th>";
pub(crate) const HTML_TH_CLOSE: &str = "</th>";
pub(crate) const HTML_TD_OPEN: &str = "<td>";
pub(crate) const HTML_TD_CLOSE: &str = "</td>";
pub(crate) const HTML_TABLE_CLOSE: &str = "</table></div>";
pub(crate) const HTML_ALIGN_CENTER: &str = " style=\"text-align:center\"";
pub(crate) const HTML_ALIGN_RIGHT: &str = " style=\"text-align:right\"";
pub(crate) const HTML_PAGER_OPEN: &str = "<nav class=\"pager\" aria-label=\"Pagination\">";
pub(crate) const HTML_PAGER_PREV_OPEN: &str = "<a class=\"pager-card\" href=\"";
pub(crate) const HTML_PAGER_NEXT_OPEN: &str = "<a class=\"pager-card pager-next\" href=\"";
pub(crate) const HTML_PAGER_LABEL_OPEN: &str = "\"><div class=\"pager-label\">";
pub(crate) const HTML_PAGER_TITLE_OPEN: &str = "</div><div class=\"pager-title\">";
pub(crate) const HTML_PAGER_CARD_CLOSE: &str = "</div></a>";
pub(crate) const HTML_PAGER_EMPTY: &str = "<div></div>";
pub(crate) const HTML_PAGER_CLOSE: &str = "</nav>";
pub(crate) const HTML_FOOTER_OPEN: &str = "<footer>";
pub(crate) const HTML_FOOTER_DEFAULT_PREFIX: &str = "Generated by Euv Docs &middot; ";
pub(crate) const HTML_FOOTER_SEP: &str = " &middot; ";
pub(crate) const HTML_FOOTER_ITEM_OPEN: &str = "<span class=\"footer-item\">";
pub(crate) const HTML_FOOTER_LINK_OPEN: &str = "<a class=\"footer-item\" href=\"";
pub(crate) const HTML_FOOTER_ICON_OPEN: &str = "<img class=\"footer-icon\" src=\"";
pub(crate) const HTML_FOOTER_ICON_CLOSE: &str = "\" width=\"14\" height=\"14\">";
pub(crate) const HTML_FOOTER_SUFFIX: &str = "</footer></main>";
pub(crate) const HTML_TOC_DISCLOSURE_PREFIX: &str = "<details class=\"toc-disclosure\"><summary>";
pub(crate) const HTML_TOC_DISCLOSURE_MID: &str = "</summary><div class=\"toc-disclosure-links\">";
pub(crate) const HTML_TOC_DISCLOSURE_CLOSE: &str = "</div></details>";
pub(crate) const HTML_TOC_PREFIX: &str =
    "<aside class=\"toc\" aria-label=\"Table of contents\"><div class=\"toc-title\">";
pub(crate) const HTML_TOC_CLOSE: &str = "</aside>";
pub(crate) const HTML_HOME_HERO_OPEN: &str = "<section class=\"home-hero\">";
pub(crate) const HTML_SECTION_CLOSE: &str = "</section>";
pub(crate) const HTML_HOME_ACTIONS_OPEN: &str = "<div class=\"home-actions\">";
pub(crate) const HTML_HOME_BTN_PRIMARY_OPEN: &str = "<a class=\"home-btn primary\" href=\"";
pub(crate) const HTML_HOME_BTN_OPEN: &str = "<a class=\"home-btn\" href=\"";
pub(crate) const HTML_DIR_SUB_OPEN: &str = "<li class=\"dir-sub\">";
pub(crate) const HTML_DIR_GROUP_OPEN: &str = "<li class=\"dir-group\">";
pub(crate) const HTML_DIR_BADGE_OPEN: &str = "<span class=\"dir-badge\">";
pub(crate) const HTML_DIR_FILTER_INPUT: &str = "<input id=\"euv-dir-filter\" class=\"dir-filter\" type=\"search\" placeholder=\"Filter projects or pages...\" autocomplete=\"off\" aria-label=\"Filter documentation directory\">";
pub(crate) const HTML_LOCKED_CARD_OPEN: &str =
    "<section class=\"locked-notice\" role=\"status\"><h2>";
pub(crate) const HTML_LOCKED_CARD_MID: &str = "</h2><p>";
pub(crate) const HTML_LOCKED_CARD_CLOSE: &str = "</p></section>";
pub(crate) const STATIC_LOCK_TITLE_EN: &str = "Password Protected Page";
pub(crate) const STATIC_LOCK_DESC_EN: &str = "This page is password-protected and redacted in static HTML output. Open this site in the interactive WASM viewer to unlock it.";
pub(crate) const STATIC_LOCK_TITLE_ZH: &str = "受密码保护的页面";
pub(crate) const STATIC_LOCK_DESC_ZH: &str =
    "此页面受密码保护，在静态 HTML 构建中已隐藏正文内容。请在交互式 WASM 文档视图中解锁阅读。";
pub(crate) const STATIC_LOCK_TITLE_JA: &str = "パスワードで保護されたページ";
pub(crate) const STATIC_LOCK_DESC_JA: &str = "このページはパスワードで保護されているため、静的 HTML 出力では本文を非表示にしています。インタラクティブな WASM ビューアでロックを解除して閲覧してください。";
pub(crate) const STATIC_LOCK_TITLE_KO: &str = "비밀번호로 보호된 페이지";
pub(crate) const STATIC_LOCK_DESC_KO: &str = "이 페이지는 비밀번호로 보호되어 정적 HTML 출력에서 본문이 숨겨집니다. 대화형 WASM 뷰어에서 잠금을 해제하여 확인하세요.";
pub(crate) const HTML_NOT_FOUND_TITLE: &str = "404 - Page Not Found";
pub(crate) const HTML_NOT_FOUND_HEADING: &str = "Page Not Found";
pub(crate) const HTML_NOT_FOUND_SUBTITLE: &str =
    "The requested documentation page does not exist or has moved.";
pub(crate) const HTML_NOT_FOUND_HOME_LABEL: &str = "Return Home";
pub(crate) const HTML_NOT_FOUND_DIR_LABEL: &str = "Browse Directory";
pub(crate) const HTML_SHELL_CLOSE: &str = "</div>";
pub(crate) const HTML_SCRIPT_PREFIX: &str = "<script>window.__EUV_DOCS_INDEX__=";
pub(crate) const HTML_SCRIPT_BASE_PREFIX: &str = ";window.__EUV_DOCS_BASE__=";
pub(crate) const HTML_SCRIPT_BODY: &str = r##";(function(){
var root=document.documentElement,tKey='euv-docs-theme',tBtn=document.getElementById('euv-theme');
function syncThemeBtn(){if(!tBtn)return;var d=root.getAttribute('data-theme')==='dark';var l=document.getElementById('euv-theme-label');if(l)l.textContent=d?'Light':'Dark';}
syncThemeBtn();
if(tBtn){tBtn.onclick=function(){var d=root.getAttribute('data-theme')==='dark';if(d){root.removeAttribute('data-theme');try{localStorage.setItem(tKey,'light');}catch(e){}}else{root.setAttribute('data-theme','dark');try{localStorage.setItem(tKey,'dark');}catch(e){}}syncThemeBtn();};}
var mBtn=document.getElementById('euv-menu'),sb=document.getElementById('euv-mobile-nav'),bd=document.getElementById('euv-backdrop'),tb=document.querySelector('.topbar');
function revealChrome(){if(tb){tb.style.transform='none';tb.style.opacity='1';tb.style.visibility='visible';}if(res){res.classList.remove('open');}}
function closeNav(){if(sb)sb.classList.remove('open');if(bd)bd.classList.remove('open');if(mBtn)mBtn.setAttribute('aria-expanded','false');}
function toggleNav(){if(!sb)return;var open=sb.classList.toggle('open');if(bd)bd.classList.toggle('open',open);if(mBtn)mBtn.setAttribute('aria-expanded',open?'true':'false');}
if(mBtn){mBtn.onclick=toggleNav;}
if(bd){bd.onclick=closeNav;}
if(sb){sb.querySelectorAll('a').forEach(function(a){a.addEventListener('click',function(){closeNav();revealChrome();});});}
window.addEventListener('hashchange',function(){closeNav();revealChrome();});
window.addEventListener('popstate',function(){closeNav();revealChrome();});
window.addEventListener('pageshow',function(){closeNav();revealChrome();});
document.querySelectorAll('.copy-btn').forEach(function(b){b.onclick=function(){var w=b.closest('.code-wrap'),c=w&&w.querySelector('code');if(!c)return;var lines=c.querySelectorAll('.code-txt');var txt=lines.length?Array.prototype.map.call(lines,function(n){return n.textContent||'';}).join('\n'):(c.textContent||'');var done=function(ok){b.textContent=ok?'Copied':'Copy failed';setTimeout(function(){b.textContent='Copy';},1800);};if(navigator.clipboard&&navigator.clipboard.writeText){navigator.clipboard.writeText(txt).then(function(){done(true);},function(){done(fallbackCopy(txt,b));});}else{done(fallbackCopy(txt,b));}};});
function fallbackCopy(t,b){var ta=document.createElement('textarea');try{ta.value=t;ta.style.position='fixed';ta.style.opacity='0';document.body.appendChild(ta);ta.select();var copied=document.execCommand('copy');document.body.removeChild(ta);b.focus();return copied===true;}catch(e){if(ta&&ta.parentNode)ta.parentNode.removeChild(ta);if(b)b.focus();return false;}}
var inp=document.getElementById('euv-search'),res=document.getElementById('euv-search-res'),idx=window.__EUV_DOCS_INDEX__,base=window.__EUV_DOCS_BASE__||'',sel=-1,idxLoading=false,idxCallbacks=[];
function routeHref(r){if(!r)return base?base+'/':'/';var p=r.charAt(0)==='/'?r:'/'+r;if(/\.html$/.test(p))return base+p;if(p==='/')return base?base+'/':'/';return base+p+'/';}
function clearEl(el){while(el.firstChild){el.removeChild(el.firstChild);}}
function ensureIdx(cb){if(Array.isArray(idx)){cb();return;}if(typeof cb==='function')idxCallbacks.push(cb);if(idxLoading)return;idxLoading=true;fetch((base?base+'/':'/')+'search-index.json').then(function(r){if(!r.ok)throw new Error('HTTP '+r.status);return r.json();}).then(function(d){if(!Array.isArray(d))throw new Error('Invalid search index');idx=d;idxLoading=false;var q=idxCallbacks.slice();idxCallbacks=[];q.forEach(function(fn){fn();});}).catch(function(){idx=null;idxLoading=false;idxCallbacks=[];});}
function closeSearch(){res.classList.remove('open');if(inp){inp.setAttribute('aria-expanded','false');inp.removeAttribute('aria-activedescendant');}}
function updateSel(){var items=res?res.querySelectorAll('a.search-item'):[];items.forEach(function(el,i){var selected=i===sel;el.classList.toggle('selected',selected);el.setAttribute('aria-selected',selected?'true':'false');});if(inp){if(sel>=0&&items[sel])inp.setAttribute('aria-activedescendant',items[sel].id);else inp.removeAttribute('aria-activedescendant');}}
function renderHits(q){var s=(q||'').trim().toLowerCase();sel=-1;clearEl(res);closeSearch();if(!s){return;}
if(!Array.isArray(idx)){ensureIdx(function(){renderHits(inp?inp.value:q);});return;}
var hits=idx.filter(function(p){var hay=(p.title+' '+p.section+' '+p.summary+' '+(p.headings||[]).join(' ')+' '+p.excerpt).toLowerCase();return hay.indexOf(s)!==-1;}).slice(0,12);
if(!hits.length){var empty=document.createElement('div');empty.className='search-item';var em=document.createElement('div');em.className='search-item-meta';em.textContent='No matching pages';empty.appendChild(em);res.appendChild(empty);}else{hits.forEach(function(p,i){var a=document.createElement('a');a.id='euv-search-option-'+i;a.className='search-item';a.href=routeHref(p.route);a.setAttribute('role','option');a.setAttribute('aria-selected','false');var t=document.createElement('div');t.className='search-item-title';t.textContent=p.title||'';var m=document.createElement('div');m.className='search-item-meta';m.textContent=(p.section||'')+' · '+(p.route||'/');a.appendChild(t);a.appendChild(m);var sn=p.summary||p.excerpt||'';if(sn){var d=document.createElement('div');d.className='search-item-snip';d.textContent=Array.from(sn).slice(0,120).join('');a.appendChild(d);}res.appendChild(a);});}
res.classList.add('open');if(inp)inp.setAttribute('aria-expanded','true');}
if(inp&&res){inp.addEventListener('focus',function(){if(!Array.isArray(idx))ensureIdx(function(){});});inp.addEventListener('input',function(){renderHits(inp.value);});inp.addEventListener('keydown',function(e){var items=res.querySelectorAll('a.search-item');if(e.key==='ArrowDown'&&items.length){e.preventDefault();sel=(sel+1)%items.length;updateSel();}else if(e.key==='ArrowUp'&&items.length){e.preventDefault();sel=(sel<=0?items.length-1:sel-1);updateSel();}else if(e.key==='Enter'&&sel>=0&&items[sel]){e.preventDefault();items[sel].click();}else if(e.key==='Escape'){closeSearch();inp.blur();}});document.addEventListener('keydown',function(e){var ae=document.activeElement,tag=ae&&ae.tagName?ae.tagName.toLowerCase():'',inField=!!(ae&&(tag==='input'||tag==='textarea'||tag==='select'||ae.isContentEditable));if(((!inField&&!e.ctrlKey&&!e.metaKey&&!e.altKey&&e.key==='/')||(e.key.toLowerCase()==='k'&&(e.metaKey||e.ctrlKey)))&&ae!==inp){e.preventDefault();inp.focus();inp.select();}else if(e.key==='Escape'){closeNav();closeSearch();}});document.addEventListener('click',function(e){if(!e.target.closest('.search-wrap'))closeSearch();});}
var dirInp=document.getElementById('euv-dir-filter');
if(dirInp){dirInp.addEventListener('input',function(){var q=(dirInp.value||'').trim().toLowerCase();document.querySelectorAll('.dir-card').forEach(function(card){var headEl=card.querySelector('.dir-card-head'),head='';if(headEl){headEl.childNodes.forEach(function(n){if(n.nodeType===3||(n.nodeType===1&&!n.classList.contains('dir-badge'))){head+=(n.textContent||'');}});}head=head.trim().toLowerCase();var headHit=!q||head.indexOf(q)!==-1;var anyHit=headHit;card.querySelectorAll('.dir-list li').forEach(function(li){var hit=headHit||((li.textContent||'').toLowerCase().indexOf(q)!==-1);li.style.display=hit?'':'none';if(hit)anyHit=true;});card.style.display=anyHit?'':'none';if(q&&anyHit)card.open=true;});});}
var tocLinks=Array.prototype.slice.call(document.querySelectorAll('.toc a[href^="#"],.toc-disclosure a[href^="#"]'));
function decHrefId(a){var r=(a.getAttribute('href')||'').slice(1);try{return decodeURIComponent(r);}catch(e){return r;}}
if(tocLinks.length){var tocSeen={},tocHeadings=[];tocLinks.forEach(function(a){var id=decHrefId(a);if(tocSeen[id])return;var h=document.getElementById(id);if(h){tocSeen[id]=true;tocHeadings.push({id:id,h:h});}});var tocRaf=0;var syncToc=function(){tocRaf=0;if(!tocHeadings.length)return;var atBottom=(window.innerHeight+window.scrollY)>=document.documentElement.scrollHeight-6;var activeId=atBottom?tocHeadings[tocHeadings.length-1].id:tocHeadings[0].id;if(!atBottom){for(var i=0;i<tocHeadings.length;i++){if(tocHeadings[i].h.getBoundingClientRect().top<=96){activeId=tocHeadings[i].id;}else{break;}}}tocLinks.forEach(function(l){l.classList.toggle('active',decHrefId(l)===activeId);});};var onTocScroll=function(){if(!tocRaf)tocRaf=requestAnimationFrame(syncToc);};window.addEventListener('scroll',onTocScroll,{passive:true});window.addEventListener('resize',onTocScroll,{passive:true});syncToc();}
})();</script>"##;
pub(crate) const HTML_HMR_PREFIX: &str = "<script>(function(){try{var es=new EventSource(";
pub(crate) const HTML_HMR_SUFFIX: &str = ");var showErr=function(msg){var el=document.getElementById('euv-hmr-err');if(!el){el=document.createElement('div');el.id='euv-hmr-err';el.className='hmr-err';document.body.appendChild(el);}el.textContent='Build error: '+msg;};es.addEventListener('reload',function(){location.reload();});es.addEventListener('ota',function(){location.reload();});es.addEventListener('error',function(ev){if(ev&&ev.data){try{var d=JSON.parse(ev.data);showErr(d.message||ev.data);}catch(e){showErr(ev.data);}}});}catch(e){}})();</script>";
pub(crate) const HTML_BODY_END: &str = "</body></html>";
pub(crate) const HTML_ESC_AMP: &str = "&amp;";
pub(crate) const HTML_ESC_LT: &str = "&lt;";
pub(crate) const HTML_ESC_GT: &str = "&gt;";
pub(crate) const HTML_ESC_QUOT: &str = "&quot;";
pub(crate) const SCRIPT_ESC_CLOSE_FROM: &str = "</";
pub(crate) const SCRIPT_ESC_CLOSE_TO: &str = "<\\/";
pub(crate) const SCRIPT_ESC_LT_TO: &str = "\\u003c";
pub(crate) const HTML_DL_OPEN: &str = "<dl>";
pub(crate) const HTML_DL_CLOSE: &str = "</dl>";
pub(crate) const HTML_DT_OPEN: &str = "<dt>";
pub(crate) const HTML_DT_CLOSE: &str = "</dt>";
pub(crate) const HTML_DD_OPEN: &str = "<dd>";
pub(crate) const HTML_DD_CLOSE: &str = "</dd>";
pub(crate) const HTML_MATH_INLINE_OPEN: &str = "<code class=\"math-inline\">";
pub(crate) const HTML_MATH_INLINE_CLOSE: &str = "</code>";
pub(crate) const HTML_MATH_DISPLAY_OPEN: &str = "<div class=\"math-display\"><code>";
pub(crate) const HTML_MATH_DISPLAY_CLOSE: &str = "</code></div>";
pub(crate) const HTML_CODE_LINE_OPEN: &str = "<span class=\"code-line\"><span class=\"code-ln\">";
pub(crate) const HTML_CODE_LINE_HL_OPEN: &str =
    "<span class=\"code-line hl\"><span class=\"code-ln\">";
pub(crate) const HTML_CODE_LINE_MID: &str = "</span><span class=\"code-txt\">";
pub(crate) const HTML_CODE_LINE_CLOSE: &str = "</span></span>";
pub(crate) const HTML_SPAN_CLOSE: &str = "</span>";
pub(crate) const TOK_CLASS_KW: &str = "tok-kw";
pub(crate) const TOK_CLASS_CTRL: &str = "tok-ctrl";
pub(crate) const TOK_CLASS_SELF: &str = "tok-self";
pub(crate) const TOK_CLASS_OP: &str = "tok-op";
pub(crate) const TOK_CLASS_ASSIGN: &str = "tok-assign";
pub(crate) const TOK_CLASS_FN: &str = "tok-fn";
pub(crate) const TOK_CLASS_TY: &str = "tok-ty";
pub(crate) const TOK_CLASS_PRIM: &str = "tok-prim";
pub(crate) const TOK_CLASS_PARAM: &str = "tok-param";
pub(crate) const TOK_CLASS_STR: &str = "tok-str";
pub(crate) const TOK_CLASS_ESC: &str = "tok-esc";
pub(crate) const TOK_CLASS_NUM: &str = "tok-num";
pub(crate) const TOK_CLASS_CMT: &str = "tok-cmt";
pub(crate) const TOK_CLASS_MAC: &str = "tok-mac";
pub(crate) const TOK_CLASS_LT: &str = "tok-lt";
pub(crate) const TOK_CLASS_PROP: &str = "tok-prop";
pub(crate) const TOK_CLASS_CONST: &str = "tok-const";
pub(crate) const TOK_CLASS_PUNC: &str = "tok-punc";
pub(crate) const TOK_CLASS_COL: &str = "tok-col";
pub(crate) const TOK_CLASS_SEMI: &str = "tok-semi";
pub(crate) const TOK_CLASS_DOT: &str = "tok-dot";
pub(crate) const TOK_CLASS_BRACKETS: [&str; 6] =
    ["tok-b0", "tok-b1", "tok-b2", "tok-b3", "tok-b4", "tok-b5"];
pub(crate) const TOK_CLASS_ADD: &str = "tok-add";
pub(crate) const TOK_CLASS_DEL: &str = "tok-del";
pub(crate) const TOK_CLASS_DHDR: &str = "tok-dhdr";
pub(crate) const HTML_MARK_OPEN: &str = "<mark>";
pub(crate) const HTML_MARK_CLOSE: &str = "</mark>";
pub(crate) const HTML_SUP_OPEN: &str = "<sup>";
pub(crate) const HTML_SUP_CLOSE: &str = "</sup>";
pub(crate) const HTML_SUB_OPEN: &str = "<sub>";
pub(crate) const HTML_SUB_CLOSE: &str = "</sub>";
pub(crate) const CODE_LANG_MERMAID: &str = "mermaid";
pub(crate) const CODE_LANG_ECHART: &str = "echart";
pub(crate) const CODE_LANG_ECHARTS: &str = "echarts";
pub(crate) const ECHART_CARD_OPEN: &str =
    "<figure class=\"mermaid-card\"><div class=\"mermaid-head\"><span>EChart</span><span>";
pub(crate) const MERMAID_CARD_OPEN: &str =
    "<figure class=\"mermaid-card\"><div class=\"mermaid-head\"><span>Mermaid</span><span>";
pub(crate) const MERMAID_CARD_MID: &str = "</span></div><div class=\"mermaid-body\">";
pub(crate) const MERMAID_CARD_CLOSE: &str = "</div></figure>";
pub(crate) const MERMAID_BADGE_FLOWCHART: &str = "Flowchart";
pub(crate) const MERMAID_BADGE_SEQUENCE: &str = "Sequence";
pub(crate) const MERMAID_BADGE_STATE: &str = "State";
pub(crate) const MERMAID_BADGE_CLASS: &str = "Class";
pub(crate) const MERMAID_BADGE_ER: &str = "ER";
pub(crate) const MERMAID_BADGE_PIE: &str = "Pie";
pub(crate) const MERMAID_BADGE_GANTT: &str = "Gantt";
pub(crate) const MERMAID_BADGE_TIMELINE: &str = "Timeline";
pub(crate) const MERMAID_BADGE_MINDMAP: &str = "Mindmap";
pub(crate) const MERMAID_BADGE_XYCHART: &str = "XYChart";
pub(crate) const MERMAID_BADGE_GITGRAPH: &str = "GitGraph";
pub(crate) const MERMAID_SVG_PALETTE: [&str; 6] = [
    "var(--link)",
    "var(--tip)",
    "var(--important)",
    "var(--warn)",
    "var(--danger)",
    "var(--tok-op)",
];
pub(crate) const MERMAID_SVG_DASH_ATTR: &str = " stroke-dasharray=\"5 4\"";
pub(crate) const MERMAID_SVG_VAR_TIP: &str = "var(--tip)";
pub(crate) const MERMAID_SVG_VAR_LINK: &str = "var(--link)";
pub(crate) const MERMAID_SVG_VAR_WARN: &str = "var(--warn)";
pub(crate) const MERMAID_SVG_VAR_DANGER: &str = "var(--danger)";
pub(crate) const MERMAID_SVG_VAR_IMPORTANT: &str = "var(--important)";
pub(crate) const MERMAID_SVG_VAR_FG: &str = "var(--fg)";
pub(crate) const MERMAID_SVG_VAR_MUTED: &str = "var(--muted)";
pub(crate) const MERMAID_SVG_VAR_MUTED_FG: &str = "var(--muted-fg)";
pub(crate) const MERMAID_MARKER_ARROW: &str = "euv-m-arrow";
pub(crate) const MERMAID_MARKER_CIRCLE: &str = "euv-m-circle";
pub(crate) const MERMAID_MARKER_CROSS: &str = "euv-m-cross";
pub(crate) const MERMAID_MARKER_INHERIT: &str = "euv-m-inherit";
pub(crate) const MERMAID_MARKER_COMP: &str = "euv-m-comp";
pub(crate) const MERMAID_MARKER_AGGR: &str = "euv-m-aggr";
pub(crate) const MERMAID_SVG_CLOSE: &str = "</svg>";
pub(crate) const BYTE_LOWER_O: u8 = b'o';
pub(crate) const BYTE_LOWER_N: u8 = b'n';
pub(crate) const BYTE_BACKTICK: u8 = b'`';
pub(crate) const BYTE_AMP: u8 = b'&';
pub(crate) const BYTE_LT: u8 = b'<';
pub(crate) const BYTE_GT: u8 = b'>';
pub(crate) const BYTE_DQUOTE: u8 = b'"';
pub(crate) const BYTE_EQ: u8 = b'=';
pub(crate) const BYTE_CARET: u8 = b'^';
pub(crate) const BYTE_TILDE: u8 = b'~';
pub(crate) const BYTE_COLON: u8 = b':';
pub(crate) const BYTE_UNDERSCORE: u8 = b'_';
pub(crate) const BYTE_DASH: u8 = b'-';
pub(crate) const BYTE_HASH: u8 = b'#';
pub(crate) const HTML_ENTITY_COLON: &str = "colon";
pub(crate) const HTML_ENTITY_TAB: &str = "tab";
pub(crate) const HTML_ENTITY_NEWLINE: &str = "newline";
pub(crate) const HTML_ENTITY_AMP: &str = "amp";
pub(crate) const HTML_ENTITY_LT: &str = "lt";
pub(crate) const HTML_ENTITY_GT: &str = "gt";
pub(crate) const HTML_ENTITY_QUOT: &str = "quot";
pub(crate) const HTML_ENTITY_APOS: &str = "apos";
pub(crate) const HTML_ENTITY_NBSP: &str = "nbsp";
pub(crate) const HTML_SPAN_CLASS_OPEN: &str = "<span class=\"";
pub(crate) const HTML_TOC_A_OPEN: &str = "<a class=\"";
pub(crate) const HTML_TOC_HREF_HASH: &str = "\" href=\"#";
pub(crate) const HTML_CALLOUT_DETAILS_OPEN: &str =
    "<details class=\"callout callout-details\"><summary>";
pub(crate) const HTML_SUMMARY_CLOSE: &str = "</summary>";
pub(crate) const HTML_CALLOUT_DIV_OPEN: &str = "<div class=\"callout callout-";
pub(crate) const HTML_CALLOUT_TITLE_MID: &str = "\"><div class=\"callout-title\">";
pub(crate) const HTML_IMG_SRC_OPEN: &str = "<img src=\"";
pub(crate) const HTML_IMG_ALT_MID: &str = "\" alt=\"";
pub(crate) const HTML_IMG_TITLE_MID: &str = "\" title=\"";
pub(crate) const HTML_IMG_LAZY_CLOSE: &str = "\" loading=\"lazy\">";
pub(crate) const HTML_P_IMG_OPEN: &str = "<p><img src=\"";
pub(crate) const HTML_P_IMG_CLOSE: &str = "\" loading=\"lazy\"></p>";
pub(crate) const HTML_TH_PREFIX: &str = "<th";
pub(crate) const HTML_TD_PREFIX: &str = "<td";
pub(crate) const HTML_OL_START_OPEN: &str = "<ol start=\"";
pub(crate) const HTML_FOOTNOTE_DEF_OPEN: &str = "<blockquote class=\"footnote\" id=\"fn-";
pub(crate) const HTML_FOOTNOTE_DEF_MID: &str = "\"><strong>[^";
pub(crate) const HTML_FOOTNOTE_DEF_CLOSE: &str = "]</strong> ";
pub(crate) const HTML_FOOTNOTE_REF_OPEN: &str = "<sup><a href=\"#fn-";
pub(crate) const HTML_FOOTNOTE_REF_MID: &str = "\">[^";
pub(crate) const HTML_FOOTNOTE_REF_CLOSE: &str = "]</a></sup>";
pub(crate) const HTML_HEADING_ID_MID: &str = " id=\"";
pub(crate) const HTML_ANCHOR_MID: &str = "<a class=\"anchor\" href=\"#";
pub(crate) const HTML_ANCHOR_CLOSE: &str = "\" aria-label=\"Anchor\">#</a>";
pub(crate) const SVG_TEXT_CLOSE: &str = "</text>";
pub(crate) const SVG_BRACKET_TEXT_CLOSE: &str = "]</text>";
pub(crate) const SVG_ATTR_MARKER_START: &str = "marker-start";
pub(crate) const SVG_ATTR_MARKER_END: &str = "marker-end";
pub(crate) const SVG_SERIES_PREFIX: &str = "Series";
pub(crate) const UNICODE_LINE_SEP: &str = "\u{2028}";
pub(crate) const UNICODE_LINE_SEP_ESC: &str = "\\u2028";
pub(crate) const UNICODE_PARA_SEP: &str = "\u{2029}";
pub(crate) const UNICODE_PARA_SEP_ESC: &str = "\\u2029";
