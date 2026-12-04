pub(crate) const BIN_RUSTC: &str = "rustc";
pub(crate) const BIN_RUSTUP: &str = "rustup";
pub(crate) const BIN_XCRUN: &str = "xcrun";
pub(crate) const BIN_NODE: &str = "node";
pub(crate) const ARG_VERSION: &str = "--version";
pub(crate) const ARG_TARGET_SUB: &str = "target";
pub(crate) const ARG_LIST: &str = "list";
pub(crate) const ARG_INSTALLED: &str = "--installed";
pub(crate) const ARG_SHOW_SDK: &str = "--show-sdk-path";
pub(crate) const ARG_CHECK: &str = "check";
pub(crate) const ARG_FMT: &str = "fmt";
pub(crate) const ARG_FMT_ALL: &str = "--all";
pub(crate) const ARG_FMT_CHECK: &str = "--check";
pub(crate) const ARG_PACKAGE: &str = "--package";
pub(crate) const ARG_RUN: &str = "run";
pub(crate) const ARG_DOUBLE_DASH: &str = "--";
pub(crate) const ENV_ANDROID_NDK: &str = "ANDROID_NDK_HOME";
pub(crate) const ENV_OHOS_SDK: &str = "OHOS_SDK_HOME";
pub(crate) const ENV_DEVECO_SDK: &str = "DEVECO_SDK_HOME";
pub(crate) const RUSTFLAGS_DENY_WARNINGS: &str = "-D warnings";
pub(crate) const STATUS_OK: &str = "ok";
pub(crate) const STATUS_MISSING: &str = "missing";
pub(crate) const CARGO_TOML_NAME: &str = "Cargo.toml";
pub(crate) const SRC_DIR_NAME: &str = "src";
pub(crate) const MAIN_RS_NAME: &str = "main.rs";
pub(crate) const README_NAME: &str = "README.md";
pub(crate) const INDEX_HTML_NAME: &str = "index.html";
pub(crate) const SUFFIX_WASM: &str = ".wasm";
pub(crate) const SUFFIX_JS: &str = ".js";
pub(crate) const SUFFIX_DTS: &str = ".d.ts";
pub(crate) const PACKAGE_JSON_NAME: &str = "package.json";
pub(crate) const GITIGNORE_NAME: &str = ".gitignore";
pub(crate) const EXPORT_BRACE_PREFIX: &str = "export {";
pub(crate) const EXPORT_DEFAULT_PREFIX: &str = "export default ";
pub(crate) const EXPORT_PREFIX: &str = "export ";
pub(crate) const FALLBACK_WBG_INIT: &str = "async function __wbg_init(p){var u=typeof p==='string'?p:p.module_or_path;if(u instanceof Uint8Array||u instanceof ArrayBuffer){await WebAssembly.instantiate(u);return;}await WebAssembly.instantiateStreaming(fetch(u));}";
pub(crate) const WEB_BRAND_LOGO_DATA_URI: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAGAAAABgCAMAAADVRocKAAADAFBMVEUAAAADAgINAwEMCgsXBwMXDwsSERQjDQMeFhIaGR0rFws8EwMmHRlrAgslIyY1IRMwJiJFJQqPAhMwLTA+Kx6DDCJbJwlLLhY+My5xHRw4NzxNNiRVNhCqBylDPT1NPDBcPBdoOhGHJDJdPylHREl6MiR1MDxVRDhkQxt9OQ2fIzhYSkFjSTVpSSZvSRtQTlR3RSiSM0iMPDBeUUxnUT+QRg5vUDK6J0OBTRl3UiNaV11qWEqORVKoOVOHUTB7WC12WT+FWyOVVB9mYGGcS0GBXTLMLmV0YU+7P1qDYzxpaG+NZC2tWhWAZ06ZXj+bYyZ5amKNaj2rVmKHcFWZbzF3dHi1YzatbSWXckXTUnKSeFqLeW2meTagfE3Adh6FgobBanaegWCsg0O7fEK4gzG0fGCahXfTdzasiFbUgBqVjImki2zMiCe7j0e0kl/ejhnPgYahlpSvlXfOkznVlSXXjk3kji27mWfFnFDknBq5n4DfnS/XnUWto5/Lk6XmiJjUpjTFo23SpFvnqCbno0HYqkvHqoLhrzjCrZTTr2zfr1rhq3XqsEe+tbLRtIfvnqvwty3hu1PguGjbuHrrvULQu53bvIXivHPuvVbqv2jhwH/msr3ewo3nxHTnx4DPxsbvyl73y0jbx6rjyozsyJHxznbn0Zzs0or612D6wtPm07X32YXy2pf7y9vl2c3833Ly3ar545796Iz25bn76qjw59798Lj88Mj/+9X9++8AAAD////7AAAAAPz+/QD2APYA+gAA/Pz+/v4AAAD///64wbzn2uCvlu/3+KN1b2z///uonX9MRjQCAADTvp0yIhTz7MSHfVX//vtbUT+nnIH//vrs4b99dGfKwKT//vctJSXv48T///SZjYhhV1T//vS+rKP//vJ+dHBMREL//e3lz8MhGxz++uOolot4amRJQkH+/OTKuarr28b8+NuejIrez7scFhVANC5UTk5wa27JuKd6N0SZeWTAqIz268H9+uBlSS6BYEixlnPfyI/s3KbzxK/cAAABAHRSTlMA//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////8FBQYHCAkJCQ4UGBkZGhogJCUmKTAyMjU3QElMUVRbYnFyd3x+ipueqauwtMLCytTV1dnZ6ff3+fr6+vr7+/v7+/z8/P39yhI96gAAEGNJREFUeNrtWW9MWumePveyGpgwlFyZyEpH3Is3eKvoTEvIWLaFbss6rNFKdbYslelAacMOynTUXRxhcwuKFEK4FSjIGc5ZVypn74yZOGlyP+zH3UBiMNRGA6QElmBOAwYyd6bd205a6b5Q7Uz9l64z82Uzb0w0As/z/v48z/t7DxD08/p57b/CiVTkpX+EDgi0++dCyY3sy/iZzAEJEvhu2y/kX4Y/OD4E/Sm2I6ZQQb0NPwmHKy9F/w9ZeLG3bSEkE1BC9z380CoExdDKm0LFq+mdAEv5TxP74EdTpZd3UwiFNrLg/1ubTSWg5RJSDjNa/ODteKy4DWAZyp7bhyGUSU2GX6pJDkpdXoXC+CZB4mo4hiJBEEH0DwB/OVDahlDEI9kPPo3uXeOUeiuF4co2FdHH3ZlkYbOoSV8RhxH4dmITv4Rsbwo8kIzkr+7BkIxGNi5vEcQK5TdFtSWdXJp/nutl3DeDelE0WAhH//APAB/zIsntGGgguXhud4bwn6JQRrexGctkpbJRh/FyWWJl1lhpbgbBygzRBMC/Gyt5EXR5ew1QGMRw4neFXXopWgIEC8+TEdI+/50pXU6VK5FLgb1hM3MIgiKlaOLTdwH+La8XKexAKSGuUuzuud/hOxlCukS0NFluw2Uo8VY5xhB+83K2jB+BVpcD2MyMD/HNFROZMn7ylsuL7sgQyBECu0rJu+/+fhfJPtoo6LJ4dLkYg3JnwqEk7rjcXcafjEKrGRydm572zczNoVc/ffevI8kAwPdi4R0gyyhaZoi/+/vUjtdyxklF6nFxYSGZ6e7Gg9ruk93xshRAtnJJDJuROKdnfHjigxN/juCwCwUlxsPbhR8OFb1oADCkTpxb3aHioFauC86j2PzkyW75maMnux+tRhOPcyEo5koiyKjE50NikTzrz6u4y4VhXh+2jG8XWqwYQ7235mEYT3G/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";
pub(crate) const WEB_HTML_HEAD_OPEN: &str = "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,viewport-fit=cover\"/>\n<link rel=\"icon\" type=\"image/png\" href=\"";
pub(crate) const WEB_HTML_HEAD_ICON_MID: &str = "\"/>\n<link rel=\"apple-touch-icon\" href=\"";
pub(crate) const WEB_HTML_HEAD_TITLE_OPEN: &str = "\"/>\n<title>";
pub(crate) const WEB_HTML_STYLE_AND_LOADER_OPEN: &str = "</title>\n<style>:root{--euv-safe-top:env(safe-area-inset-top,0px);--euv-safe-right:env(safe-area-inset-right,0px);--euv-safe-bottom:env(safe-area-inset-bottom,0px);--euv-safe-left:env(safe-area-inset-left,0px);--euv-bg:#09090b;--euv-fg:#fafafa;--euv-muted:#a1a1aa;--euv-track:rgba(255,255,255,0.1);--euv-ring:rgba(255,255,255,0.1);--euv-surface:rgba(24,24,27,0.78);--euv-glow:rgba(99,102,241,0.18);}@media (prefers-color-scheme:light){:root{--euv-bg:#fafafa;--euv-fg:#09090b;--euv-muted:#52525b;--euv-track:rgba(9,9,11,0.09);--euv-ring:rgba(9,9,11,0.09);--euv-surface:rgba(255,255,255,0.88);--euv-glow:rgba(99,102,241,0.12);}}html,body{margin:0;padding:0;width:100vw;height:100vh;height:100dvh;overflow:hidden;background:var(--euv-bg);touch-action:none;-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;user-select:none;-webkit-user-select:none;outline:none;}canvas{display:block;touch-action:none;outline:none;-webkit-tap-highlight-color:transparent;}canvas:focus,canvas:focus-visible{outline:none;}#euv-wasm-loader{position:fixed;inset:0;z-index:9999;display:flex;align-items:center;justify-content:center;padding:24px;box-sizing:border-box;background:radial-gradient(620px circle at 50% 42%,var(--euv-glow),transparent 68%),var(--euv-bg);color:var(--euv-fg);font-family:-apple-system,BlinkMacSystemFont,\"Segoe UI\",Roboto,Inter,sans-serif;transition:opacity 220ms cubic-bezier(0.22,1,0.36,1);}.euv-wl-card{width:min(320px,86vw);display:flex;flex-direction:column;align-items:center;gap:14px;}.euv-wl-mark{width:56px;height:56px;border-radius:16px;padding:6px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;background:var(--euv-surface);border:1px solid var(--euv-ring);box-shadow:0 8px 28px rgba(0,0,0,0.12);overflow:hidden;}.euv-wl-mark img{display:block;width:42px;height:42px;object-fit:contain;}.euv-wl-title{font-size:16px;font-weight:600;letter-spacing:-0.015em;text-align:center;line-height:1.3;margin:0;}.euv-wl-track{width:100%;height:4px;border-radius:999px;background:var(--euv-track);overflow:hidden;position:relative;}.euv-wl-bar{height:100%;width:0%;border-radius:999px;background:linear-gradient(90deg,#6366f1 0%,#38bdf8 55%,#22d3ee 100%);transition:width 140ms cubic-bezier(0.22,1,0.36,1);position:relative;overflow:hidden;}.euv-wl-bar::after{content:\"\";position:absolute;inset:0;background:linear-gradient(90deg,transparent 0%,rgba(255,255,255,0.45) 50%,transparent 100%);transform:translateX(-100%);animation:euv-wl-shimmer 1.3s ease-in-out infinite;}.euv-wl-meta{width:100%;display:flex;align-items:center;justify-content:space-between;gap:12px;font-size:12px;font-weight:500;color:var(--euv-muted);font-variant-numeric:tabular-nums;}.euv-wl-err{display:none;width:100%;flex-direction:column;align-items:center;gap:10px;text-align:center;}.euv-wl-err-msg{font-size:12px;color:#ef4444;line-height:1.45;}.euv-wl-retry{appearance:none;border:1px solid var(--euv-ring);background:var(--euv-surface);color:var(--euv-fg);font:600 12px/1 -apple-system,BlinkMacSystemFont,\"Segoe UI\",Roboto,sans-serif;padding:8px 16px;border-radius:999px;cursor:pointer;}@keyframes euv-wl-shimmer{0%{transform:translateX(-100%);}100%{transform:translateX(220%);}}</style>\n</head>\n<body>\n<div id=\"euv-wasm-loader\" role=\"status\" aria-live=\"polite\" aria-label=\"Loading WebAssembly\"><div class=\"euv-wl-card\"><div class=\"euv-wl-mark\" aria-hidden=\"true\"><img src=\"";
pub(crate) const WEB_HTML_LOADER_LOGO_END: &str =
    "\" width=\"42\" height=\"42\" alt=\"\" decoding=\"sync\"/></div><div class=\"euv-wl-title\">";
pub(crate) const WEB_HTML_LOADER_CLOSE_SCRIPT_OPEN: &str = "</div><div class=\"euv-wl-track\"><div class=\"euv-wl-bar\" id=\"euv-wasm-bar\"></div></div><div class=\"euv-wl-meta\"><span id=\"euv-wasm-status\">Downloading WebAssembly…</span><span id=\"euv-wasm-pct\">0%</span></div><div class=\"euv-wl-err\" id=\"euv-wasm-err\"><span class=\"euv-wl-err-msg\" id=\"euv-wasm-err-msg\"></span><button type=\"button\" class=\"euv-wl-retry\" id=\"euv-wasm-retry\">Retry</button></div></div></div>\n<script type=\"module\">\n";
pub(crate) const WEB_HTML_BOOT_PREFIX: &str = "\nconst __euvWasmUrl='./";
pub(crate) const WEB_HTML_BOOT_MID: &str = r#"';
const __euvLoader=document.getElementById('euv-wasm-loader');
const __euvBar=document.getElementById('euv-wasm-bar');
const __euvStatus=document.getElementById('euv-wasm-status');
const __euvPct=document.getElementById('euv-wasm-pct');
const __euvErr=document.getElementById('euv-wasm-err');
const __euvErrMsg=document.getElementById('euv-wasm-err-msg');
const __euvRetry=document.getElementById('euv-wasm-retry');
const __euvFmtMb=(b)=>(b/1048576).toFixed(1)+' MB';
const __euvSetProg=(p,msg)=>{const c=Math.max(0,Math.min(100,Math.round(p)));if(__euvBar)__euvBar.style.width=c+'%';if(__euvPct)__euvPct.textContent=c+'%';if(__euvStatus&&msg)__euvStatus.textContent=msg;};
async function __euvFetchWasm(url){
const resp=await fetch(url);
if(!resp.ok)throw new Error('HTTP '+resp.status);
const total=Number(resp.headers.get('content-length')||0);
if(!resp.body||typeof resp.body.getReader!=='function'){__euvSetProg(50,'Downloading WebAssembly…');return new Uint8Array(await resp.arrayBuffer());}
const reader=resp.body.getReader();
const chunks=[];let loaded=0;
for(;;){const r=await reader.read();if(r.done)break;chunks.push(r.value);loaded+=r.value.byteLength;if(total>0){__euvSetProg(Math.min(90,(loaded/total)*90),__euvFmtMb(loaded)+' / '+__euvFmtMb(total));}else{__euvSetProg(Math.min(85,85*(1-Math.exp(-loaded/3145728))),__euvFmtMb(loaded));}}
const out=new Uint8Array(loaded);let off=0;
for(const ch of chunks){out.set(ch,off);off+=ch.byteLength;}
return out;
}
async function __euvBoot(){
if(__euvErr)__euvErr.style.display='none';
__euvSetProg(0,'Downloading WebAssembly…');
try{
if(typeof fetch==='function'&&typeof ReadableStream!=='undefined'){
const bytes=await __euvFetchWasm(__euvWasmUrl);
__euvSetProg(92,'Compiling WebAssembly…');
await __wbg_init({ module_or_path: bytes });
}else{
__euvSetProg(50,'Loading WebAssembly…');
await __wbg_init({ module_or_path: './"#;
pub(crate) const WEB_HTML_BOOT_SUFFIX: &str = r#"' });
}
__euvSetProg(100,'Ready');
requestAnimationFrame(()=>{if(__euvLoader){__euvLoader.style.opacity='0';setTimeout(()=>{if(__euvLoader)__euvLoader.remove();},240);}});
}catch(err){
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
pub(crate) const WEB_BUNDLE_TITLE: &str = "Euv Native WebAssembly App";
pub(crate) const ERR_WEB_WASM_MISSING: &str = "No .wasm artifact found in web output directory";
pub(crate) const ERR_STEP_FAILED: &str = "External command exited with non-zero status";
pub(crate) const HTML_ESC_AMP: &str = "&amp;";
pub(crate) const HTML_ESC_LT: &str = "&lt;";
pub(crate) const HTML_ESC_GT: &str = "&gt;";
pub(crate) const HTML_ESC_QUOT: &str = "&quot;";
pub(crate) const TEMPLATE_MAIN_RS: &str = "use {euv::*, euv_ui::*};\n\nfn main() {\n    let mut win: WindowConfig = WindowConfig::default();\n    win.set_title(\"euv Native App\".to_string())\n        .set_size(1024, 720)\n        .set_render(RenderConfig::default());\n    let mut cfg: AppConfig = AppConfig::default();\n    cfg.set_window(win);\n    if let Ok(mut app) = App::new(cfg) {\n        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);\n        let _: NodeId = app.mount(move || {\n            view! {\n                column {\n                    style: {\n                        width: Length::Percent(100.0)\n                        padding: Edges::all(SPACE_LG)\n                        gap: SPACE_MD\n                    }\n                    EuvHeader {\n                        title: \"euv Native App\"\n                        subtitle: \"Cross-platform Rust UI across 13 native targets\"\n                        tokens: tokens\n                    }\n                    EuvButton {\n                        label: \"Get Started\"\n                        tokens: tokens\n                    }\n                }\n            }\n        });\n        let _: Result<FrameStats, PlatformError> = app.run_frames(Some(1));\n    }\n}\n";
pub(crate) const TEMPLATE_README_SUFFIX: &str = "\n\nCross-platform native Rust UI app built with `euv` targeting Web, Android, iOS, iPadOS, macOS, Windows, and Linux.\n";
