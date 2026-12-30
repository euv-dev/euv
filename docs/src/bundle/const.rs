/// CLI flag enabling release profile compilation for multi-locale WASM bundles.
pub const DOCS_FLAG_RELEASE: &str = "--release";
/// CLI flag enabling debug profile compilation for multi-locale WASM bundles.
pub const DOCS_FLAG_DEBUG: &str = "--debug";
/// CLI flag selecting a single locale to build (`--locale <dir|prefix|label>`).
pub const DOCS_FLAG_LOCALE: &str = "--locale";
/// CLI flag forcing legacy single-locale static HTML output even when `locales:` is declared.
pub const DOCS_FLAG_STATIC_HTML: &str = "--static-html";

pub(crate) const BUNDLE_PKG_DIR: &str = "pkg";
pub(crate) const BUNDLE_INDEX_HTML: &str = "index.html";
pub(crate) const BUNDLE_NOT_FOUND_HTML: &str = "404.html";
pub(crate) const BUNDLE_NOJEKYLL: &str = ".nojekyll";
pub(crate) const BUNDLE_WELL_KNOWN_DIR: &str = ".well-known";
pub(crate) const BUNDLE_PUBLIC_DIR: &str = "public";
pub(crate) const BUNDLE_BUILDER_DIR: &str = "euv-docs-wasm-builder";
pub(crate) const BUNDLE_TARGET_DIR: &str = "euv-docs-wasm-target";
pub(crate) const BUNDLE_CRATE_NAME: &str = "euv_docs_site";
pub(crate) const BUNDLE_SHELL_JSON_FILE: &str = "site_shell.json";
pub(crate) const BUNDLE_BODIES_BIN_FILE: &str = "site_bodies.euvz";
pub(crate) const BUNDLE_CARGO_TOML: &str = "Cargo.toml";
pub(crate) const BUNDLE_CARGO_LOCK: &str = "Cargo.lock";
pub(crate) const BUNDLE_SRC_DIR: &str = "src";
pub(crate) const BUNDLE_LIB_RS: &str = "lib.rs";
pub(crate) const BUNDLE_WASM_PACK_BIN: &str = "wasm-pack";
pub(crate) const BUNDLE_ARG_BUILD: &str = "build";
pub(crate) const BUNDLE_ARG_TARGET: &str = "--target";
pub(crate) const BUNDLE_ARG_WEB: &str = "web";
pub(crate) const BUNDLE_ARG_NO_TS: &str = "--no-typescript";
pub(crate) const BUNDLE_ARG_OUT_DIR: &str = "--out-dir";
pub(crate) const BUNDLE_ARG_OUT_NAME: &str = "--out-name";
pub(crate) const BUNDLE_ARG_DEV: &str = "--dev";
pub(crate) const BUNDLE_ENV_TARGET_DIR: &str = "CARGO_TARGET_DIR";
pub(crate) const BUNDLE_ENV_RUSTC_WRAPPER: &str = "RUSTC_WRAPPER";
pub(crate) const BUNDLE_NAME_PREFIX: &str = "euv_docs_";
pub(crate) const BUNDLE_BG_WASM_SUFFIX: &str = "_bg.wasm";
pub(crate) const BUNDLE_JS_EXT: &str = ".js";
pub(crate) const BUNDLE_MJS_EXT: &str = ".mjs";
pub(crate) const BUNDLE_CSS_EXT: &str = ".css";
pub(crate) const BUNDLE_PNG_EXT: &str = ".png";
pub(crate) const BUNDLE_DATA_PNG_PREFIX: &str = "data:image/png";
pub(crate) const BUNDLE_FORBIDDEN_DIRS: [&str; 2] = ["js", "webfonts"];
pub(crate) const BUNDLE_SKIP_FILES: [&str; 1] = [".DS_Store"];
pub(crate) const BUNDLE_EXPORT_PREFIX: &str = "export ";
pub(crate) const BUNDLE_EXPORT_BRACE: &str = "export {";
pub(crate) const BUNDLE_EXPORT_DEFAULT: &str = "export default ";
pub(crate) const BUNDLE_EXPORT_FN_PREFIX: &str = "function ";
pub(crate) const BUNDLE_EXPORT_ASYNC_FN_PREFIX: &str = "async function ";
pub(crate) const BUNDLE_EXPORT_CLASS_PREFIX: &str = "class ";
pub(crate) const BUNDLE_WASM_BINDGEN_VER: &str = "0.2";
pub(crate) const BUNDLE_DIR_CORE: &str = "core";
pub(crate) const BUNDLE_DIR_REACTIVE: &str = "reactive";
pub(crate) const BUNDLE_DIR_BINDING: &str = "binding";
pub(crate) const BUNDLE_DIR_MACROS: &str = "macros";
pub(crate) const BUNDLE_DIR_UI: &str = "ui";
pub(crate) const BUNDLE_DEFAULT_LOCALE_SUFFIX: &str = "default";
pub(crate) const BUNDLE_ESC_AMP: &str = "&amp;";
pub(crate) const BUNDLE_ESC_LT: &str = "&lt;";
pub(crate) const BUNDLE_ESC_GT: &str = "&gt;";
pub(crate) const BUNDLE_ESC_QUOT: &str = "&quot;";
pub(crate) const BUNDLE_HTML_DOCTYPE_OPEN: &str = "<!DOCTYPE html>\n<html lang=\"";
pub(crate) const BUNDLE_ERR_NO_LOCALES: &str =
    "No locales declared in root README.md frontmatter for multi-locale WASM build";
pub(crate) const BUNDLE_ERR_NO_MATCHING_LOCALE: &str =
    "No locale matched the requested --locale filter";
pub(crate) const BUNDLE_ERR_WASM_PACK: &str = "wasm-pack build failed";
pub(crate) const BUNDLE_ERR_BUILDER_DIR: &str =
    "Failed to allocate isolated temporary WASM builder directory";
pub(crate) const CLI_DEFAULT_DOCS_DIR: &str = "docs/docs/en";
pub(crate) const CLI_DEFAULT_OUT_DIR: &str = "dist/docs";
pub(crate) const CLI_FLAG_OUT: &str = "--out";
pub(crate) const CLI_FLAG_OUT_PREFIX: &str = "--out=";
pub(crate) const CLI_FLAG_TITLE: &str = "--title";
pub(crate) const CLI_FLAG_TITLE_PREFIX: &str = "--title=";
pub(crate) const CLI_FLAG_BASE: &str = "--base";
pub(crate) const CLI_FLAG_BASE_PREFIX: &str = "--base=";
pub(crate) const CLI_FLAG_LOCALE_PREFIX: &str = "--locale=";
pub(crate) const CLI_FLAG_HELP_SHORT: &str = "-h";
pub(crate) const CLI_FLAG_HELP_LONG: &str = "--help";
pub(crate) const CLI_FLAG_VERSION_SHORT: &str = "-v";
pub(crate) const CLI_FLAG_VERSION_LONG: &str = "--version";
pub(crate) const CLI_ERR_MISSING_VALUE: &str = "Missing or invalid value for flag";
pub(crate) const CLI_ERR_UNKNOWN_FLAG: &str = "Unknown CLI flag";
pub(crate) const CLI_ERR_EXTRA_POSITIONAL: &str = "Unexpected positional argument";
pub(crate) const CLI_ERR_CONFLICT_BUILD_VIEWER: &str =
    "Conflicting options: build flags cannot be combined with --headless or --interactive";
pub(crate) const CLI_ERR_CONFLICT_VIEWER_MODES: &str =
    "Conflicting options: --headless and --interactive cannot be combined";
pub(crate) const CLI_USAGE_BODY: &str = "build multi-locale WASM or static HTML documentation sites and native viewer.\nUSAGE:\n  euv-docs [SRC_DIR] --out <OUT_DIR> [--title <TITLE>] [--base <BASE_URL>] [--release|--debug] [--locale <LOCALE>] [--static-html]\n  euv-docs --generate [SRC_DIR [OUT_DIR]] [--title <TITLE>] [--base <BASE_URL>] [--release|--debug] [--locale <LOCALE>] [--static-html]\n  euv-docs [SRC_DIR] [--title <TITLE>] [--headless|--interactive]\n  euv-docs --help | --version";
pub(crate) const BUNDLE_WRAPPER_LIB_RS: &str = r#"use wasm_bindgen::prelude::wasm_bindgen;

const SITE_SHELL_JSON: &str = include_str!("site_shell.json");
const SITE_BODIES_BIN: &[u8] = include_bytes!("site_bodies.euvz");

#[wasm_bindgen]
pub fn euv_docs_web_start() -> u64 {
    euv_docs::DocsViewerState::wasm_boot_compressed_bundle(SITE_SHELL_JSON, SITE_BODIES_BIN)
}

#[wasm_bindgen]
pub fn euv_docs_render_route(route: &str) -> u64 {
    euv_docs::DocsViewerState::wasm_render_route(route)
}

#[wasm_bindgen]
pub fn euv_docs_pointer_move(x: f32, y: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_pointer_move(x, y)
}

#[wasm_bindgen]
pub fn euv_docs_pointer_down(x: f32, y: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_pointer_down(x, y)
}

#[wasm_bindgen]
pub fn euv_docs_pointer_up(x: f32, y: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_pointer_up(x, y)
}

#[wasm_bindgen]
pub fn euv_docs_pointer_event(
    kind: u8,
    pointer_id: u32,
    is_touch: bool,
    x: f32,
    y: f32,
    pressure: f32,
) -> u64 {
    euv_docs::DocsViewerState::wasm_pointer_event(kind, pointer_id, is_touch, x, y, pressure)
}

#[wasm_bindgen]
pub fn euv_docs_pointer_event_button(
    kind: u8,
    pointer_id: u32,
    is_touch: bool,
    x: f32,
    y: f32,
    pressure: f32,
    button: u8,
) -> u64 {
    euv_docs::DocsViewerState::wasm_pointer_event_button(
        kind,
        pointer_id,
        is_touch,
        x,
        y,
        pressure,
        button,
    )
}

#[wasm_bindgen]
pub fn euv_docs_scroll(dx: f32, dy: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_scroll(dx, dy)
}

#[wasm_bindgen]
pub fn euv_docs_scroll_at(x: f32, y: f32, dx: f32, dy: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_scroll_at(x, y, dx, dy)
}

#[wasm_bindgen]
pub fn euv_docs_key_down(key: &str) -> u64 {
    euv_docs::DocsViewerState::wasm_key_down(key)
}

#[wasm_bindgen]
pub fn euv_docs_key_down_mods(key: &str, ctrl: bool, shift: bool, alt: bool, meta: bool) -> u64 {
    euv_docs::DocsViewerState::wasm_key_down_mods(key, ctrl, shift, alt, meta)
}

#[wasm_bindgen]
pub fn euv_docs_text_input(text: &str) -> u64 {
    euv_docs::DocsViewerState::wasm_text_input(text)
}

#[wasm_bindgen]
pub fn euv_docs_ime_preedit(text: &str) -> u64 {
    euv_docs::DocsViewerState::wasm_ime_preedit(text)
}

#[wasm_bindgen]
pub fn euv_docs_ime_rect() -> String {
    euv_docs::DocsViewerState::wasm_ime_rect()
}

#[wasm_bindgen]
pub fn euv_docs_has_focused_input() -> bool {
    euv_docs::DocsViewerState::wasm_has_focused_input()
}

#[wasm_bindgen]
pub fn euv_docs_copy_selected() -> String {
    euv_docs::DocsViewerState::wasm_copy_selected()
}

#[wasm_bindgen]
pub fn euv_docs_cut_selected() -> String {
    euv_docs::DocsViewerState::wasm_cut_selected()
}

#[wasm_bindgen]
pub fn euv_docs_resize(width: u32, height: u32, dpr: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_resize(width, height, dpr)
}

#[wasm_bindgen]
pub fn euv_docs_resize_physical(phys_w: u32, phys_h: u32, dpr: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_resize_physical(phys_w, phys_h, dpr)
}

#[wasm_bindgen]
pub fn euv_docs_sync_safe_area() -> u64 {
    euv_docs::DocsViewerState::wasm_sync_safe_area()
}

#[wasm_bindgen]
pub fn euv_docs_tick(dt_secs: f32) -> u64 {
    euv_docs::DocsViewerState::wasm_tick(dt_secs)
}

#[wasm_bindgen]
pub fn euv_docs_needs_frame() -> bool {
    euv_docs::DocsViewerState::wasm_needs_frame()
}

#[wasm_bindgen]
pub fn euv_docs_idle_settle_delay_ms() -> i32 {
    euv_docs::DocsViewerState::wasm_idle_settle_delay_ms()
}

#[wasm_bindgen]
pub fn euv_docs_transition_to_idle_if_settled() -> bool {
    euv_docs::DocsViewerState::wasm_transition_to_idle_if_settled()
}
"#;
pub(crate) const BUNDLE_HTML_HEAD_MID: &str = "\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,viewport-fit=cover\"/>\n<meta name=\"description\" content=\"";
pub(crate) const BUNDLE_HTML_DESC_END: &str = "\"/>\n<link rel=\"icon\"";
pub(crate) const BUNDLE_HTML_ICON_TYPE_PNG: &str = " type=\"image/png\"";
pub(crate) const BUNDLE_HTML_HREF_OPEN: &str = " href=\"";
pub(crate) const BUNDLE_HTML_ICON_MID: &str = "\"/>\n<link rel=\"apple-touch-icon\" href=\"";
pub(crate) const BUNDLE_HTML_TITLE_OPEN: &str = "\"/>\n<title>";
pub(crate) const BUNDLE_HTML_STYLE_AND_BODY: &str = "</title>\n<style>:root{--euv-safe-top:env(safe-area-inset-top,0px);--euv-safe-right:env(safe-area-inset-right,0px);--euv-safe-bottom:env(safe-area-inset-bottom,0px);--euv-safe-left:env(safe-area-inset-left,0px);--euv-bg:#09090b;--euv-fg:#fafafa;--euv-muted:#a1a1aa;--euv-track:rgba(255,255,255,0.1);--euv-ring:rgba(255,255,255,0.1);--euv-surface:rgba(24,24,27,0.78);--euv-glow:rgba(99,102,241,0.18);}@media (prefers-color-scheme:light){:root{--euv-bg:#fafafa;--euv-fg:#09090b;--euv-muted:#52525b;--euv-track:rgba(9,9,11,0.09);--euv-ring:rgba(9,9,11,0.09);--euv-surface:rgba(255,255,255,0.88);--euv-glow:rgba(99,102,241,0.12);}}html,body{margin:0;padding:0;width:100vw;height:100vh;height:100dvh;overflow:hidden;background:var(--euv-bg);touch-action:none;-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;user-select:none;-webkit-user-select:none;outline:none;}canvas{display:block;width:100%;height:100%;touch-action:none;-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;user-select:none;-webkit-user-select:none;outline:none;}canvas:focus,canvas:focus-visible{outline:none;}#euv-wasm-loader{position:fixed;inset:0;z-index:9999;display:flex;align-items:center;justify-content:center;padding:24px;box-sizing:border-box;background:radial-gradient(620px circle at 50% 42%,var(--euv-glow),transparent 68%),var(--euv-bg);color:var(--euv-fg);font-family:-apple-system,BlinkMacSystemFont,\"Segoe UI\",Roboto,Inter,sans-serif;transition:opacity 220ms cubic-bezier(0.22,1,0.36,1);}.euv-wl-card{width:min(320px,86vw);display:flex;flex-direction:column;align-items:center;gap:14px;}.euv-wl-mark{width:56px;height:56px;border-radius:16px;padding:6px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;background:var(--euv-surface);border:1px solid var(--euv-ring);box-shadow:0 8px 28px rgba(0,0,0,0.12);overflow:hidden;}.euv-wl-mark img{display:block;width:42px;height:42px;object-fit:contain;}.euv-wl-title{font-size:16px;font-weight:600;letter-spacing:-0.015em;text-align:center;line-height:1.3;margin:0;}.euv-wl-track{width:100%;height:4px;border-radius:999px;background:var(--euv-track);overflow:hidden;position:relative;}.euv-wl-bar{height:100%;width:0%;border-radius:999px;background:linear-gradient(90deg,#6366f1 0%,#38bdf8 55%,#22d3ee 100%);transition:width 140ms cubic-bezier(0.22,1,0.36,1);position:relative;overflow:hidden;}.euv-wl-bar::after{content:\"\";position:absolute;inset:0;background:linear-gradient(90deg,transparent 0%,rgba(255,255,255,0.45) 50%,transparent 100%);transform:translateX(-100%);animation:euv-wl-shimmer 1.3s ease-in-out infinite;}.euv-wl-meta{width:100%;display:flex;align-items:center;justify-content:space-between;gap:12px;font-size:12px;font-weight:500;color:var(--euv-muted);font-variant-numeric:tabular-nums;}.euv-wl-err{display:none;width:100%;flex-direction:column;align-items:center;gap:10px;text-align:center;}.euv-wl-err-msg{font-size:12px;color:#ef4444;line-height:1.45;}.euv-wl-retry{appearance:none;border:1px solid var(--euv-ring);background:var(--euv-surface);color:var(--euv-fg);font:600 12px/1 -apple-system,BlinkMacSystemFont,\"Segoe UI\",Roboto,sans-serif;padding:8px 16px;border-radius:999px;cursor:pointer;}@keyframes euv-wl-shimmer{0%{transform:translateX(-100%);}100%{transform:translateX(220%);}}</style>\n</head>\n<body>\n<div id=\"euv-wasm-loader\" role=\"status\" aria-live=\"polite\" aria-label=\"Loading WebAssembly\"><div class=\"euv-wl-card\"><div class=\"euv-wl-mark\" aria-hidden=\"true\"><img src=\"";
pub(crate) const BUNDLE_HTML_LOGO_END: &str = "\" width=\"42\" height=\"42\" alt=\"\" decoding=\"sync\"/></div><div class=\"euv-wl-title\" id=\"euv-wasm-title\">";
pub(crate) const BUNDLE_HTML_LOADER_END: &str = "</div><div class=\"euv-wl-track\"><div class=\"euv-wl-bar\" id=\"euv-wasm-bar\"></div></div><div class=\"euv-wl-meta\"><span id=\"euv-wasm-status\">Downloading WebAssembly…</span><span id=\"euv-wasm-pct\">0%</span></div><div class=\"euv-wl-err\" id=\"euv-wasm-err\"><span class=\"euv-wl-err-msg\" id=\"euv-wasm-err-msg\"></span><button type=\"button\" class=\"euv-wl-retry\" id=\"euv-wasm-retry\">Retry</button></div></div></div>\n<script type=\"module\">\n";
pub(crate) const BUNDLE_HTML_BOOT_PREFIX: &str = "\nconst __euvWasmUrl=";
pub(crate) const BUNDLE_HTML_BOOT_BYTES_PREFIX: &str = ";\nconst __euvWasmBytes=";
pub(crate) const BUNDLE_HTML_BOOT_SUFFIX: &str = r#";
const __euvLoader=document.getElementById('euv-wasm-loader');
const __euvBar=document.getElementById('euv-wasm-bar');
const __euvStatus=document.getElementById('euv-wasm-status');
const __euvPct=document.getElementById('euv-wasm-pct');
const __euvErr=document.getElementById('euv-wasm-err');
const __euvErrMsg=document.getElementById('euv-wasm-err-msg');
const __euvRetry=document.getElementById('euv-wasm-retry');
const __euvFmtMb=(b)=>(b/1048576).toFixed(2)+' MB';
const __euvSetProg=(p,msg)=>{const c=Math.max(0,Math.min(100,Math.round(p)));if(__euvBar)__euvBar.style.width=c+'%';if(__euvPct)__euvPct.textContent=c+'%';if(__euvStatus&&msg)__euvStatus.textContent=msg;};
async function __euvCompileWasmStreaming(url){
const resp=await fetch(url);
if(!resp.ok)throw new Error('HTTP '+resp.status);
const enc=(resp.headers.get('content-encoding')||'').trim().toLowerCase();
const headerLen=Number(resp.headers.get('content-length')||0);
const compressed=!!enc&&enc!=='identity';
const expectedTotal=__euvWasmBytes>0?((!compressed&&headerLen>=__euvWasmBytes)?headerLen:__euvWasmBytes):((!compressed&&headerLen>0)?headerLen:0);
if(!resp.body||typeof resp.body.getReader!=='function'){__euvSetProg(50,'Downloading WebAssembly…');const buf=new Uint8Array(await resp.arrayBuffer());const finalTotal=Math.max(expectedTotal,buf.byteLength);if(finalTotal>0){__euvSetProg(90,__euvFmtMb(buf.byteLength)+' / '+__euvFmtMb(finalTotal));}return buf;}
const canStream=typeof WebAssembly!=='undefined'&&typeof WebAssembly.compileStreaming==='function'&&typeof Response==='function';
const reader=resp.body.getReader();
const chunks=[];
let loaded=0,readDone=false,streamReadErr=null;
const concatChunks=()=>{const out=new Uint8Array(loaded);let off=0;for(const ch of chunks){out.set(ch,off);off+=ch.byteLength;}const finalTotal=Math.max(expectedTotal,loaded);if(finalTotal>0){__euvSetProg(90,__euvFmtMb(loaded)+' / '+__euvFmtMb(finalTotal));}return out;};
if(canStream){
const progressStream=new ReadableStream({
async pull(controller){
try{
const r=await reader.read();
if(r.done){
readDone=true;
const finalTotal=Math.max(expectedTotal,loaded);
if(finalTotal>0){__euvSetProg(94,__euvFmtMb(loaded)+' / '+__euvFmtMb(finalTotal));}
controller.close();
return;
}
chunks.push(r.value);
loaded+=r.value.byteLength;
const displayTotal=expectedTotal>0?Math.max(expectedTotal,loaded):0;
if(displayTotal>0){__euvSetProg(Math.min(92,(loaded/displayTotal)*92),__euvFmtMb(loaded)+' / '+__euvFmtMb(displayTotal));}
else{__euvSetProg(Math.min(88,88*(1-Math.exp(-loaded/3145728))),__euvFmtMb(loaded));}
controller.enqueue(r.value);
}catch(readErr){
streamReadErr=readErr;
controller.error(readErr);
}
},
cancel(){}
});
try{
const headers=new Headers({'Content-Type':'application/wasm'});
return await WebAssembly.compileStreaming(new Response(progressStream,{status:200,headers}));
}catch(err){
if(streamReadErr)throw streamReadErr;
if(!(err instanceof TypeError))throw err;
if(readDone)return concatChunks();
}
}
while(!readDone){
const r=await reader.read();
if(r.done){readDone=true;break;}
chunks.push(r.value);
loaded+=r.value.byteLength;
const displayTotal=expectedTotal>0?Math.max(expectedTotal,loaded):0;
if(displayTotal>0){__euvSetProg(Math.min(90,(loaded/displayTotal)*90),__euvFmtMb(loaded)+' / '+__euvFmtMb(displayTotal));}
else{__euvSetProg(Math.min(85,85*(1-Math.exp(-loaded/3145728))),__euvFmtMb(loaded));}
}
return concatChunks();
}
let __euvBooting=false,__euvBooted=false;
async function __euvBoot(){
if(__euvBooting||__euvBooted)return;
__euvBooting=true;
if(__euvErr)__euvErr.style.display='none';
__euvSetProg(0,__euvWasmBytes>0?('0.00 MB / '+__euvFmtMb(__euvWasmBytes)):'Downloading WebAssembly…');
try{
if(typeof fetch==='function'&&typeof ReadableStream!=='undefined'){
const compiled=await __euvCompileWasmStreaming(__euvWasmUrl);
__euvSetProg(95,'Starting…');
await __wbg_init({ module_or_path: compiled });
}else{
__euvSetProg(50,'Loading WebAssembly…');
await __wbg_init({ module_or_path: __euvWasmUrl });
}
__euvSetProg(97,'Starting…');
const startRes=euv_docs_web_start();
const cvs=document.querySelector('canvas');
if(!startRes||startRes===0n||!cvs){throw new Error('Failed to initialize documentation canvas');}
let obsPhysW=0,obsPhysH=0,lastDpr=0,lastPw=0,lastPh=0,cvsLeft=0,cvsTop=0,cvsCssW=0,cvsCssH=0,resizeDirty=false,rafId=0,idleTimerId=0,inFrame=false,wakePending=false,prevTs=performance.now();
let hasPendingMove=false,mvPid=0,mvTouch=false,mvX=0,mvY=0,mvPress=0;
let hasPendingWheel=false,whX=0,whY=0,whDx=0,whDy=0;
let lastKeyDeleteTs=0;
const capturedPids=new Set();
const clearIdleTimer=()=>{if(idleTimerId){clearTimeout(idleTimerId);idleTimerId=0;}};
function scheduleIdleSettle(){clearIdleTimer();if(document.hidden||rafId||typeof euv_docs_idle_settle_delay_ms!=='function')return;const d=euv_docs_idle_settle_delay_ms();if(d===0){if(typeof euv_docs_transition_to_idle_if_settled==='function'&&euv_docs_transition_to_idle_if_settled()){wakeRaf();}}else if(d>0){idleTimerId=setTimeout(()=>{idleTimerId=0;if(document.hidden||rafId)return;if(typeof euv_docs_transition_to_idle_if_settled==='function'&&euv_docs_transition_to_idle_if_settled()){wakeRaf();}else{scheduleIdleSettle();}},d);}}
function wakeRaf(){if(document.hidden)return;clearIdleTimer();if(inFrame){wakePending=true;return;}if(rafId)return;prevTs=performance.now();rafId=requestAnimationFrame(frame);}
window.__euvDocsWake=wakeRaf;
function safeDpr(){const r=Number(window.devicePixelRatio);return (Number.isFinite(r)&&r>0)?Math.max(0.25,Math.min(16,r)):1;}
function updateCachedRect(entry){const vv=window.visualViewport;const vvScale=(vv&&typeof vv.scale==='number'&&Number.isFinite(vv.scale)&&vv.scale>0)?vv.scale:1;const hasVv=!!(vv&&vvScale<=1.01&&vv.width>=64&&vv.height>=64);if(entry&&entry.contentRect&&entry.contentRect.width>=64&&entry.contentRect.height>=64){cvsCssW=entry.contentRect.width;cvsCssH=hasVv?Math.min(entry.contentRect.height,vv.height):entry.contentRect.height;if(hasVv&&vv.height<entry.contentRect.height-1){obsPhysH=0;}cvsLeft=0;cvsTop=0;return;}if(hasVv){cvsCssW=vv.width;cvsCssH=vv.height;cvsLeft=0;cvsTop=0;}else{const de=document.documentElement;cvsCssW=(de&&de.clientWidth)||window.innerWidth||1200;cvsCssH=(de&&de.clientHeight)||window.innerHeight||800;cvsLeft=0;cvsTop=0;}}
function applyPendingResize(){resizeDirty=false;const dpr=safeDpr();if(cvsCssW<64||cvsCssH<64){updateCachedRect(null);}const estW=Math.max(64,Math.round(cvsCssW*dpr));const estH=Math.max(64,Math.round(cvsCssH*dpr));const useObs=obsPhysW>=64&&obsPhysH>=64&&Math.abs(obsPhysW-estW)<=2&&Math.abs(obsPhysH-estH)<=2;const pw=useObs?obsPhysW:estW;const ph=useObs?obsPhysH:estH;if(pw!==lastPw||ph!==lastPh||Math.abs(dpr-lastDpr)>0.001){lastPw=pw;lastPh=ph;lastDpr=dpr;euv_docs_resize_physical(pw,ph,dpr);euv_docs_sync_safe_area();}}
function scheduleResize(entry){if(entry)updateCachedRect(entry);else{cvsCssW=0;cvsCssH=0;obsPhysW=0;obsPhysH=0;}resizeDirty=true;wakeRaf();}
updateCachedRect(null);
applyPendingResize();
window.addEventListener('resize',()=>{scheduleResize(null);});
window.addEventListener('orientationchange',()=>{scheduleResize(null);});
document.addEventListener('fullscreenchange',()=>{scheduleResize(null);});
document.addEventListener('visibilitychange',()=>{if(document.hidden){clearIdleTimer();if(rafId){cancelAnimationFrame(rafId);rafId=0;}}else{scheduleResize(null);}});
if(window.visualViewport){window.visualViewport.addEventListener('resize',()=>{scheduleResize(null);});}
if(typeof ResizeObserver==='function'){const target=cvs||document.documentElement;if(target){const ro=new ResizeObserver((entries)=>{if(entries&&entries.length>0){const e=entries[entries.length-1];const d=e.devicePixelContentBoxSize;if(d&&d.length>0){const iw=Number(d[0].inlineSize),bh=Number(d[0].blockSize);obsPhysW=Number.isFinite(iw)?Math.round(iw):0;obsPhysH=Number.isFinite(bh)?Math.round(bh):0;}scheduleResize(e);}else{scheduleResize(null);}});window.__euvDocsRo=ro;try{ro.observe(target,{box:'device-pixel-content-box'});}catch(_){try{ro.observe(target);}catch(__){}}}}
if(typeof matchMedia==='function'){let prevDprOn=null;const watchDpr=()=>{try{const prev=window.__euvDocsDprMql;if(prev&&prevDprOn){if(prev.removeEventListener){prev.removeEventListener('change',prevDprOn);}else if(prev.removeListener){prev.removeListener(prevDprOn);}}const q='(resolution: '+safeDpr()+'dppx)';const m=matchMedia(q);window.__euvDocsDprMql=m;const on=()=>{if(window.__euvDocsDprMql===m){window.__euvDocsDprMql=null;prevDprOn=null;}scheduleResize(null);watchDpr();};prevDprOn=on;if(m.addEventListener){m.addEventListener('change',on,{once:true});}else if(m.addListener){m.addListener(on);}}catch(_){}};watchDpr();}
const imeEl=document.createElement('input');
imeEl.id='euv-docs-ime-proxy';imeEl.type='text';imeEl.autocomplete='off';imeEl.autocorrect='off';imeEl.autocapitalize='off';imeEl.spellcheck=false;imeEl.setAttribute('aria-label','euv docs text input');
imeEl.style.cssText='position:fixed;left:0;top:0;width:1px;height:1px;opacity:0;pointer-events:none;border:0;padding:0;margin:0;z-index:-1;font-size:16px;outline:none;-webkit-tap-highlight-color:transparent;';
if(document.body)document.body.appendChild(imeEl);
let imeActive=false,imeComposing=false;
const applyImeRect=(csv)=>{if(typeof csv!=='string'||!csv)return;const p=csv.split(',');if(p.length<4)return;const x=Number(p[0]),y=Number(p[1]),w=Number(p[2]),h=Number(p[3]);if(!Number.isFinite(x)||!Number.isFinite(y))return;const rw=Number.isFinite(w)?Math.max(2,w):2,rh=Number.isFinite(h)?Math.max(16,h):16;imeEl.style.left=Math.max(0,cvsLeft+x)+'px';imeEl.style.top=Math.max(0,cvsTop+y)+'px';imeEl.style.width=rw+'px';imeEl.style.height=rh+'px';};
const focusIme=()=>{if(document.activeElement!==imeEl){try{imeEl.focus({preventScroll:true});}catch(_){try{imeEl.focus();}catch(__){}}}};
const setImePreedit=(t)=>{if(typeof euv_docs_ime_preedit==='function'){euv_docs_ime_preedit(typeof t==='string'?t:'');wakeRaf();}};
const flushIme=(fallback)=>{const t=imeEl.value||fallback||'';imeEl.value='';if(t&&typeof euv_docs_text_input==='function'){euv_docs_text_input(t);wakeRaf();}};
function syncImeFocus(){const has=typeof euv_docs_has_focused_input==='function'&&!!euv_docs_has_focused_input();if(has){imeActive=true;if(typeof euv_docs_ime_rect==='function'){applyImeRect(euv_docs_ime_rect());}focusIme();}else if(imeActive){imeActive=false;imeComposing=false;imeEl.value='';if(document.activeElement===imeEl){try{imeEl.blur();}catch(_){}}}}
window.__euvDocsIme=(act,rectCsv)=>{if(act==='show'){imeActive=true;applyImeRect(rectCsv);focusIme();}else if(act==='hide'){imeActive=false;imeComposing=false;imeEl.value='';if(document.activeElement===imeEl){try{imeEl.blur();}catch(_){}}}};
imeEl.addEventListener('focus',()=>{imeActive=true;});
imeEl.addEventListener('blur',()=>{const wasComp=imeComposing;imeActive=false;imeComposing=false;imeEl.value='';if(wasComp)setImePreedit('');});
imeEl.addEventListener('compositionstart',()=>{imeComposing=true;});
imeEl.addEventListener('compositionupdate',(ev)=>{imeComposing=true;const d=ev&&typeof ev.data==='string'?ev.data:'';setImePreedit(d||imeEl.value||'');});
imeEl.addEventListener('compositionend',(ev)=>{imeComposing=false;const d=ev&&typeof ev.data==='string'?ev.data:'';if(!(imeEl.value||d)){setImePreedit('');}flushIme(d);});
imeEl.addEventListener('beforeinput',(ev)=>{if(imeComposing||(ev&&ev.isComposing))return;const it=ev&&ev.inputType;if(it==='deleteContentBackward'||it==='deleteContentForward'){ev.preventDefault();if(performance.now()-lastKeyDeleteTs<20)return;const keyName=it==='deleteContentForward'?'Delete':'Backspace';if(typeof euv_docs_key_down_mods==='function'){euv_docs_key_down_mods(keyName,false,false,false,false);syncImeFocus();wakeRaf();}}});
imeEl.addEventListener('input',(ev)=>{if(imeComposing||(ev&&ev.isComposing))return;flushIme('');});
if(cvs){
const isTouch=(ev)=>ev.pointerType==='touch';
const press=(ev)=>(typeof ev.pressure==='number'&&Number.isFinite(ev.pressure)&&ev.pressure>0)?Math.min(1.0,ev.pressure):(ev.buttons>0?1.0:0.0);
const safeCoord=(v)=>Number.isFinite(v)?v:0;
const drainCoalescedInput=()=>{if(hasPendingMove){hasPendingMove=false;euv_docs_pointer_event(0,mvPid,mvTouch,mvX,mvY,mvPress);}if(hasPendingWheel){hasPendingWheel=false;const dx=whDx,dy=whDy;whDx=0;whDy=0;euv_docs_scroll_at(whX,whY,dx,dy);}};
const emitMove=(ev)=>{hasPendingMove=true;mvPid=ev.pointerId>>>0;mvTouch=isTouch(ev);mvX=safeCoord(ev.clientX-cvsLeft);mvY=safeCoord(ev.clientY-cvsTop);mvPress=press(ev);wakeRaf();};
const emitUp=(ev)=>{capturedPids.delete(ev.pointerId);drainCoalescedInput();const x=safeCoord(ev.clientX-cvsLeft),y=safeCoord(ev.clientY-cvsTop);try{cvs.releasePointerCapture(ev.pointerId);}catch(_){}const btn=(typeof ev.button==='number'&&ev.button>=0)?(ev.button&255):0;if(typeof euv_docs_pointer_event_button==='function'){euv_docs_pointer_event_button(2,ev.pointerId>>>0,isTouch(ev),x,y,0.0,btn);}else{euv_docs_pointer_event(2,ev.pointerId>>>0,isTouch(ev),x,y,0.0);}syncImeFocus();wakeRaf();};
const emitCancel=(ev)=>{capturedPids.delete(ev.pointerId);drainCoalescedInput();const x=safeCoord(ev.clientX-cvsLeft),y=safeCoord(ev.clientY-cvsTop);try{cvs.releasePointerCapture(ev.pointerId);}catch(_){}euv_docs_pointer_event(3,ev.pointerId>>>0,isTouch(ev),x,y,0.0);wakeRaf();};
cvs.addEventListener('webglcontextlost',(ev)=>{ev.preventDefault();clearIdleTimer();wakeRaf();});
cvs.addEventListener('webglcontextrestored',()=>{lastPw=0;lastPh=0;scheduleResize(null);wakeRaf();});
cvs.addEventListener('contextmenu',(ev)=>{ev.preventDefault();});
cvs.addEventListener('pointerdown',(ev)=>{drainCoalescedInput();const x=safeCoord(ev.clientX-cvsLeft),y=safeCoord(ev.clientY-cvsTop);capturedPids.add(ev.pointerId);try{cvs.setPointerCapture(ev.pointerId);}catch(_){}const btn=(typeof ev.button==='number'&&ev.button>=0)?(ev.button&255):0;if(typeof euv_docs_pointer_event_button==='function'){euv_docs_pointer_event_button(1,ev.pointerId>>>0,isTouch(ev),x,y,press(ev)||1.0,btn);}else{euv_docs_pointer_event(1,ev.pointerId>>>0,isTouch(ev),x,y,press(ev)||1.0);}syncImeFocus();wakeRaf();});
cvs.addEventListener('pointermove',emitMove);
cvs.addEventListener('pointerup',emitUp);
cvs.addEventListener('pointercancel',emitCancel);
window.addEventListener('pointermove',(ev)=>{if(ev.target!==cvs&&capturedPids.has(ev.pointerId)){emitMove(ev);}});
window.addEventListener('pointerup',(ev)=>{if(ev.target!==cvs&&capturedPids.has(ev.pointerId)){emitUp(ev);}});
window.addEventListener('pointercancel',(ev)=>{if(ev.target!==cvs&&capturedPids.has(ev.pointerId)){emitCancel(ev);}});
cvs.addEventListener('wheel',(ev)=>{ev.preventDefault();const mult=ev.deltaMode===1?24:(ev.deltaMode===2?(window.innerHeight||800):1);let dx=safeCoord(ev.deltaX*mult),dy=safeCoord(ev.deltaY*mult);if(ev.shiftKey&&Math.abs(dx)<0.01&&Math.abs(dy)>0.01){dx=dy;dy=0;}hasPendingWheel=true;whX=safeCoord(ev.clientX-cvsLeft);whY=safeCoord(ev.clientY-cvsTop);whDx+=dx;whDy+=dy;wakeRaf();},{passive:false});
}
window.addEventListener('keydown',(ev)=>{if(imeComposing||ev.isComposing||ev.key==='Process'||ev.keyCode===229){return;}const cmd=!!(ev.ctrlKey||ev.metaKey);const kl=typeof ev.key==='string'?ev.key.toLowerCase():'';if(cmd&&kl==='v'){return;}const isSinglePrintable=!cmd&&!ev.altKey&&typeof ev.key==='string'&&Array.from(ev.key).length===1;if(imeActive&&isSinglePrintable){return;}const hasInput=imeActive||(typeof euv_docs_has_focused_input==='function'&&!!euv_docs_has_focused_input());if(ev.key==='Backspace'||ev.key==='Delete'){lastKeyDeleteTs=performance.now();}if((cmd&&(kl==='k'||kl==='a'||kl==='z'||kl==='y'||(hasInput&&kl==='x')))||(!cmd&&!ev.altKey&&!hasInput&&ev.key==='/')||(!cmd&&(ev.key==='PageDown'||ev.key==='PageUp'||ev.key==='Home'||ev.key==='End'||ev.key==='ArrowDown'||ev.key==='ArrowUp'||ev.key==='ArrowLeft'||ev.key==='ArrowRight'||ev.key==='Backspace'||ev.key==='Delete'||(hasInput&&ev.key==='Tab')))){ev.preventDefault();}euv_docs_key_down_mods(ev.key,!!ev.ctrlKey,!!ev.shiftKey,!!ev.altKey,!!ev.metaKey);syncImeFocus();wakeRaf();});
document.addEventListener('paste',(ev)=>{const hasInput=imeActive||(typeof euv_docs_has_focused_input==='function'&&!!euv_docs_has_focused_input());if(!hasInput)return;const t=ev.clipboardData&&ev.clipboardData.getData('text/plain');if(t&&typeof euv_docs_text_input==='function'){ev.preventDefault();ev.stopPropagation();euv_docs_text_input(t);wakeRaf();}});
document.addEventListener('copy',(ev)=>{const t=ev.target;if(t&&t.getAttribute&&t.getAttribute('data-euv-copy-proxy')==='1'){return;}const s=euv_docs_copy_selected();if(s&&ev.clipboardData){ev.clipboardData.setData('text/plain',s);ev.preventDefault();}});
document.addEventListener('cut',(ev)=>{const t=ev.target;if(t&&t.getAttribute&&t.getAttribute('data-euv-copy-proxy')==='1'){return;}if(typeof euv_docs_cut_selected!=='function'){return;}const s=euv_docs_cut_selected();if(s&&ev.clipboardData){ev.clipboardData.setData('text/plain',s);ev.preventDefault();syncImeFocus();wakeRaf();}});
function frame(ts){rafId=0;if(document.hidden)return;inFrame=true;wakePending=false;let active=false;try{const curDpr=safeDpr();if(resizeDirty||Math.abs(curDpr-lastDpr)>0.001){applyPendingResize();}if(hasPendingMove){hasPendingMove=false;euv_docs_pointer_event(0,mvPid,mvTouch,mvX,mvY,mvPress);}if(hasPendingWheel){hasPendingWheel=false;const dx=whDx,dy=whDy;whDx=0;whDy=0;euv_docs_scroll_at(whX,whY,dx,dy);}const rawDt=(ts-prevTs)/1000;const dt=Number.isFinite(rawDt)?Math.min(0.1,Math.max(0,rawDt)):0.016;prevTs=Number.isFinite(ts)?ts:performance.now();euv_docs_tick(dt);active=wakePending||hasPendingMove||hasPendingWheel||resizeDirty||(typeof euv_docs_needs_frame==='function'&&euv_docs_needs_frame());}finally{inFrame=false;}if(active&&!rafId){rafId=requestAnimationFrame(frame);}else if(!rafId){scheduleIdleSettle();}}
__euvBooted=true;
__euvBooting=false;
wakeRaf();
__euvSetProg(100,'Ready');
requestAnimationFrame(()=>{if(__euvLoader){__euvLoader.style.opacity='0';setTimeout(()=>{if(__euvLoader)__euvLoader.remove();},240);}});
}catch(err){
__euvBooting=false;
if(__euvStatus)__euvStatus.textContent='Load failed';
if(__euvErrMsg)__euvErrMsg.textContent=(err&&err.message)?String(err.message):'Failed to load WebAssembly module';
if(__euvErr)__euvErr.style.display='flex';
}
}
if(__euvRetry)__euvRetry.addEventListener('click',__euvBoot);
__euvBoot();
</script>
</body>
</html>
"#;
pub(crate) const BUNDLE_404_HEAD_MID: &str = "\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>\n<title>";
pub(crate) const BUNDLE_404_BODY_PREFIX: &str = "</title>\n<style>body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;background:#09090b;color:#fafafa;font-family:-apple-system,BlinkMacSystemFont,\"Segoe UI\",Roboto,sans-serif}@media (prefers-color-scheme:light){body{background:#fafafa;color:#09090b}}a{color:#3b82f6}</style>\n</head>\n<body>\n<main><p id=\"euv-404-msg\">Redirecting…</p><p><a id=\"euv-404-link\" href=\"/\">Open documentation</a></p></main>\n<script>\n(async function(){\nconst localePrefix=";
pub(crate) const BUNDLE_404_PREFIXES_VAR: &str = ";\nconst allPrefixes=";
pub(crate) const BUNDLE_404_SITE_BASE_VAR: &str = ";\nconst siteBase=";
pub(crate) const BUNDLE_404_WASM_VAR: &str = ";\nconst wasmFile=";
pub(crate) const BUNDLE_404_SCRIPT_SUFFIX: &str = r#";
const p=location.pathname||'/';
const q=location.search||'';
const h=location.hash||'';
function normDir(d){let s=(d||'/').replace(/\/+$/,'');return s?s+'/':'/';}
function splitRoute(baseRoot){
const cleanBase=normDir(baseRoot);
const tail=p.startsWith(cleanBase)?p.slice(cleanBase.length):p.replace(/^\/+/,'');
const cleanTail=tail.replace(/\/index\.html$/i,'').replace(/\.html$/i,'').replace(/^\/+/,'').replace(/\/+$/,'');
const route=cleanTail?('/'+cleanTail):'/';
const target=cleanBase+q+(route!=='/'?('#'+route+(h?h:'')):h);
return target;
}
function matchSubpathPrefix(prefixes){
for(let i=0;i<prefixes.length;i++){
const pre=normDir(prefixes[i]);
if(pre==='/')continue;
const bare=pre.slice(0,-1);
const idx=p.indexOf(pre);
if(idx>=0){return p.slice(0,idx+pre.length);}
if(p.endsWith(bare)&&(p.length===bare.length||p.charAt(p.length-bare.length-1)==='/')){return p+'/';}
}
return null;
}
async function resolveRoot(){
if(localePrefix&&localePrefix!=='/'){
const matched=matchSubpathPrefix([localePrefix]);
if(matched)return matched;
}
const matchedAny=matchSubpathPrefix(allPrefixes);
if(matchedAny)return matchedAny;
if(siteBase){
const sb=normDir(siteBase);
if(p.startsWith(sb)||p===sb.slice(0,-1))return sb;
}
if(typeof fetch==='function'&&wasmFile){
const segs=p.split('/').filter(Boolean);
for(let len=Math.max(0,segs.length-1);len>=0;len--){
const cand=len===0?'/':('/'+segs.slice(0,len).join('/')+'/');
try{
const r=await fetch(cand+'pkg/'+wasmFile,{method:'HEAD'});
if(r&&r.ok)return cand;
}catch(_){}
}
}
return siteBase?normDir(siteBase):'/';
}
const root=await resolveRoot();
const target=splitRoute(root);
const link=document.getElementById('euv-404-link');
if(link)link.setAttribute('href',target);
if(target!==(p+q+h)){location.replace(target);}
})();
</script>
</body>
</html>
"#;
pub(crate) const BUNDLE_REDIRECT_HEAD_OPEN: &str = "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta http-equiv=\"refresh\" content=\"0; url=";
pub(crate) const BUNDLE_REDIRECT_TITLE_OPEN: &str = "\"/>\n<title>";
pub(crate) const BUNDLE_REDIRECT_SCRIPT_OPEN: &str = "</title>\n<script>location.replace(";
pub(crate) const BUNDLE_REDIRECT_SCRIPT_MID: &str =
    "+location.search+location.hash);</script>\n</head>\n<body><a href=\"";
pub(crate) const BUNDLE_REDIRECT_BODY_CLOSE: &str = "\">Continue</a></body>\n</html>\n";
