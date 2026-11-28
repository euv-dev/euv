#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

VENDOR="${EUV_MINIAPP_VENDOR:-all}"
SHELL_ONLY=0
OUT_BASE="${REPO_ROOT}/dist/miniapp"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --vendor)
      VENDOR="${2:-all}"
      shift 2
      ;;
    --shell-only)
      SHELL_ONLY=1
      shift
      ;;
    --out-dir)
      OUT_BASE="${2:-${REPO_ROOT}/dist/miniapp}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

ALL_VENDORS=(wechat alipay douyin baidu qq kuaishou harmony-atomic)
TARGETS=()
if [ "${VENDOR}" = "all" ]; then
  TARGETS=("${ALL_VENDORS[@]}")
else
  TARGETS=("${VENDOR}")
fi

WASM_STAGE="${REPO_ROOT}/target/mobile-hosts/miniapp-wasm"
HAS_WASM=0
if [ "${SHELL_ONLY}" -eq 0 ] && command -v wasm-pack >/dev/null 2>&1; then
  mkdir -p "${WASM_STAGE}"
  log_info "Building Release WebAssembly core for Mini-Program hosts..."
  (
    cd "${REPO_ROOT}/example"
    wasm-pack build --target web --release --out-dir "${WASM_STAGE}"
  )
  if [ -f "${WASM_STAGE}/euv_example_bg.wasm" ]; then
    WASM_SCHEMA="$(strings "${WASM_STAGE}/euv_example_bg.wasm" | grep -c "euv.ai.schema.v1" || true)"
    log_info "MiniApp WASM built ($(du -h "${WASM_STAGE}/euv_example_bg.wasm" | cut -f1)), release ai-schema=${WASM_SCHEMA}"
    [ "${WASM_SCHEMA}" -eq 0 ]
    HAS_WASM=1
  fi
fi

emit_js_miniapp_shell() {
  local v="$1"
  local api_ns="$2"
  local markup_ext="$3"
  local style_ext="$4"
  local cfg_file="$5"
  local out_dir="${OUT_BASE}/${v}"

  mkdir -p "${out_dir}/pages/index" "${out_dir}/runtime"

  cat > "${out_dir}/app.json" <<'EOF'
{
  "pages": [
    "pages/index/index"
  ],
  "window": {
    "navigationStyle": "custom",
    "backgroundColor": "#09090B",
    "backgroundTextStyle": "dark"
  },
  "darkmode": true,
  "resizable": true
}
EOF

  cat > "${out_dir}/app.js" <<EOF
const euvBridge = require('./runtime/euv-bridge');

App({
  onLaunch(options) {
    const query = options && options.query ? JSON.stringify(options.query) : '';
    euvBridge.dispatchLifecycle('onLaunch', query);
  },
  onShow(options) {
    const query = options && options.query ? JSON.stringify(options.query) : '';
    euvBridge.dispatchLifecycle('onShow', query);
  },
  onHide() {
    euvBridge.dispatchLifecycle('onHide', '');
  },
  onThemeChange(res) {
    euvBridge.dispatchTheme((res && res.theme) === 'dark');
  },
  onMemoryWarning(res) {
    euvBridge.dispatchMemoryWarning(res && typeof res.level === 'number' ? res.level : 5);
  }
});
EOF

  cat > "${out_dir}/app.${style_ext}" <<'EOF'
page {
  width: 100%;
  height: 100%;
  margin: 0;
  padding: 0;
  overflow: hidden;
  background-color: #09090b;
}
EOF

  if [ "${v}" = "alipay" ]; then
    cat > "${out_dir}/pages/index/index.${markup_ext}" <<'EOF'
<view class="euv-root">
  <canvas
    id="euv-canvas"
    type="2d"
    class="euv-canvas"
    onTouchStart="onTouchStart"
    onTouchMove="onTouchMove"
    onTouchEnd="onTouchEnd"
    onTouchCancel="onTouchCancel"
  />
  <input
    class="euv-ime-proxy"
    focus="{{imeFocused}}"
    value="{{imeValue}}"
    onInput="onImeInput"
    onConfirm="onImeConfirm"
    onBlur="onImeBlur"
  />
</view>
EOF
  else
    cat > "${out_dir}/pages/index/index.${markup_ext}" <<'EOF'
<view class="euv-root">
  <canvas
    id="euv-canvas"
    type="2d"
    class="euv-canvas"
    disable-scroll="true"
    bindtouchstart="onTouchStart"
    bindtouchmove="onTouchMove"
    bindtouchend="onTouchEnd"
    bindtouchcancel="onTouchCancel"
  />
  <input
    class="euv-ime-proxy"
    focus="{{imeFocused}}"
    value="{{imeValue}}"
    bindinput="onImeInput"
    bindconfirm="onImeConfirm"
    bindblur="onImeBlur"
  />
</view>
EOF
  fi

  cat > "${out_dir}/pages/index/index.${style_ext}" <<'EOF'
.euv-root {
  position: relative;
  width: 100vw;
  height: 100vh;
  overflow: hidden;
  background-color: #09090b;
}
.euv-canvas {
  width: 100vw;
  height: 100vh;
  display: block;
}
.euv-ime-proxy {
  position: fixed;
  left: -9999px;
  top: -9999px;
  width: 1px;
  height: 1px;
  opacity: 0;
}
EOF

  cat > "${out_dir}/pages/index/index.json" <<'EOF'
{
  "navigationStyle": "custom",
  "disableScroll": true
}
EOF

  cat > "${out_dir}/pages/index/index.js" <<'EOF'
const euvBridge = require('../../runtime/euv-bridge');

Page({
  data: {
    imeFocused: false,
    imeValue: ''
  },
  onReady() {
    euvBridge.mountPage(this, '#euv-canvas');
  },
  onShow() {
    euvBridge.dispatchLifecycle('onShow', '');
  },
  onHide() {
    euvBridge.dispatchLifecycle('onHide', '');
  },
  onUnload() {
    euvBridge.dispatchLifecycle('onUnload', '');
    euvBridge.unmountPage();
  },
  onTouchStart(e) {
    euvBridge.dispatchTouch('down', e);
  },
  onTouchMove(e) {
    euvBridge.dispatchTouch('move', e);
  },
  onTouchEnd(e) {
    euvBridge.dispatchTouch('up', e);
  },
  onTouchCancel(e) {
    euvBridge.dispatchTouch('cancel', e);
  },
  onImeInput(e) {
    const val = (e && e.detail && e.detail.value) || '';
    euvBridge.dispatchIme(val, false);
    this.setData({ imeValue: '' });
  },
  onImeConfirm(e) {
    const val = (e && e.detail && e.detail.value) || '';
    euvBridge.dispatchIme(val, true);
    this.setData({ imeFocused: false, imeValue: '' });
  },
  onImeBlur() {
    this.setData({ imeFocused: false });
  }
});
EOF

  cat > "${out_dir}/runtime/euv-bridge.js" <<EOF
const EUV_VENDOR = '${v}';
const HOST = (typeof ${api_ns} !== 'undefined') ? ${api_ns} : (typeof globalThis !== 'undefined' ? globalThis.${api_ns} : null);

let activePage = null;
let activeCanvas = null;
let activeCtx = null;
let wasmExports = null;
let running = false;
let rafId = 0;

function readSystemMetrics() {
  const sys = HOST && typeof HOST.getSystemInfoSync === 'function' ? HOST.getSystemInfoSync() : {};
  const capsule = HOST && typeof HOST.getMenuButtonBoundingClientRect === 'function'
    ? HOST.getMenuButtonBoundingClientRect()
    : { top: 48, right: 368, bottom: 80, left: 281, width: 87, height: 32 };
  const statusBarHeight = Number(sys.statusBarHeight || 44);
  const safeTop = Math.max(statusBarHeight, Number(capsule.bottom || 80) + 8);
  const safeBottom = sys.safeArea && sys.windowHeight
    ? Math.max(0, Number(sys.windowHeight) - Number(sys.safeArea.bottom || sys.windowHeight))
    : 24;
  return {
    vendor: EUV_VENDOR,
    windowWidth: Number(sys.windowWidth || 375),
    windowHeight: Number(sys.windowHeight || 812),
    pixelRatio: Number(sys.pixelRatio || 2),
    statusBarHeight,
    safeArea: { top: safeTop, right: 0, bottom: safeBottom, left: 0 },
    capsule
  };
}

function executeHostCommand(cmd) {
  if (!HOST || !cmd) return;
  switch (cmd.kind) {
    case 'setNavigationBarTitle':
      if (HOST.setNavigationBarTitle) HOST.setNavigationBarTitle({ title: cmd.value || '' });
      break;
    case 'setClipboardData':
      if (HOST.setClipboardData) HOST.setClipboardData({ data: cmd.value || '' });
      break;
    case 'setStorageSync':
      if (HOST.setStorageSync) HOST.setStorageSync(cmd.key, cmd.value);
      break;
    case 'removeStorageSync':
      if (HOST.removeStorageSync) HOST.removeStorageSync(cmd.key);
      break;
    case 'clearStorageSync':
      if (HOST.clearStorageSync) HOST.clearStorageSync();
      break;
    case 'navigateTo':
      if (HOST.navigateTo) HOST.navigateTo({ url: cmd.url });
      break;
    case 'navigateBack':
      if (HOST.navigateBack) HOST.navigateBack({ delta: cmd.delta || 1 });
      break;
    case 'showKeyboard':
      if (activePage) activePage.setData({ imeFocused: Boolean(cmd.enabled) });
      break;
    case 'vibrateShort':
      if (HOST.vibrateShort) HOST.vibrateShort({});
      break;
    default:
      break;
  }
}

function mountPage(page, selector) {
  activePage = page;
  const metrics = readSystemMetrics();
  if (!HOST || typeof HOST.createSelectorQuery !== 'function') return;
  const query = HOST.createSelectorQuery();
  query.select(selector).fields({ node: true, size: true }).exec((res) => {
    const entry = res && res[0];
    if (!entry || !entry.node) return;
    activeCanvas = entry.node;
    activeCanvas.width = Math.max(1, Math.round(metrics.windowWidth * metrics.pixelRatio));
    activeCanvas.height = Math.max(1, Math.round(metrics.windowHeight * metrics.pixelRatio));
    activeCtx = activeCanvas.getContext('2d');
    if (HOST.onKeyboardHeightChange) {
      HOST.onKeyboardHeightChange((ev) => dispatchKeyboardHeight(Number((ev && ev.height) || 0)));
    }
    if (HOST.onNetworkStatusChange) {
      HOST.onNetworkStatusChange((ev) => dispatchNetworkStatus(ev && ev.isConnected ? (ev.networkType || 'online') : 'offline'));
    }
    initWasmIfPresent(metrics);
    startLoop();
  });
}

function initWasmIfPresent(metrics) {
  if (!HOST || typeof WebAssembly === 'undefined') return;
  const instantiate = typeof WXWebAssembly !== 'undefined' ? WXWebAssembly.instantiate : WebAssembly.instantiate;
  if (typeof instantiate !== 'function') return;
  try {
    Promise.resolve(instantiate('/runtime/euv_app.wasm', {})).then((result) => {
      wasmExports = (result && result.instance && result.instance.exports) || null;
      if (wasmExports && typeof wasmExports.euv_miniapp_init === 'function') {
        wasmExports.euv_miniapp_init(
          metrics.windowWidth,
          metrics.windowHeight,
          metrics.pixelRatio,
          metrics.safeArea.top,
          metrics.safeArea.bottom
        );
      }
    }).catch(() => {});
  } catch (_ignored) {}
}

function startLoop() {
  if (running || !activeCanvas || typeof activeCanvas.requestAnimationFrame !== 'function') return;
  running = true;
  let lastTs = 0;
  const tick = (ts) => {
    if (!running) return;
    const dt = lastTs > 0 ? Math.min(0.05, Math.max(0.002, (ts - lastTs) / 1000)) : (1 / 60);
    lastTs = ts;
    if (wasmExports && typeof wasmExports.euv_miniapp_step === 'function') {
      wasmExports.euv_miniapp_step(dt);
    }
    rafId = activeCanvas.requestAnimationFrame(tick);
  };
  rafId = activeCanvas.requestAnimationFrame(tick);
}

function stopLoop() {
  running = false;
  if (activeCanvas && typeof activeCanvas.cancelAnimationFrame === 'function' && rafId) {
    activeCanvas.cancelAnimationFrame(rafId);
  }
  rafId = 0;
}

function unmountPage() {
  stopLoop();
  activeCanvas = null;
  activeCtx = null;
  activePage = null;
}

function dispatchLifecycle(hook, payload) {
  if (hook === 'onHide' || hook === 'onUnload') {
    stopLoop();
  } else if (hook === 'onShow' && activeCanvas) {
    startLoop();
  }
  if (wasmExports && typeof wasmExports.euv_miniapp_lifecycle === 'function') {
    const tag = hook === 'onLaunch' ? 1 : hook === 'onShow' ? 2 : hook === 'onHide' ? 3 : 4;
    wasmExports.euv_miniapp_lifecycle(tag);
  }
  void payload;
}

function dispatchTouch(phase, event) {
  const touches = (event && (event.changedTouches || event.touches)) || [];
  const phaseTag = phase === 'down' ? 0 : phase === 'move' ? 1 : phase === 'up' ? 2 : 3;
  if (wasmExports && typeof wasmExports.euv_miniapp_touch === 'function') {
    for (let i = 0; i < touches.length; i += 1) {
      const t = touches[i];
      wasmExports.euv_miniapp_touch(phaseTag, Number(t.identifier || 0), Number(t.x || t.clientX || 0), Number(t.y || t.clientY || 0));
    }
  }
}

function dispatchIme(text, confirmed) {
  void text;
  void confirmed;
}

function dispatchTheme(isDark) {
  if (wasmExports && typeof wasmExports.euv_miniapp_theme === 'function') {
    wasmExports.euv_miniapp_theme(isDark ? 1 : 0);
  }
}

function dispatchMemoryWarning(level) {
  if (wasmExports && typeof wasmExports.euv_miniapp_memory === 'function') {
    wasmExports.euv_miniapp_memory(level);
  }
}

function dispatchKeyboardHeight(height) {
  if (wasmExports && typeof wasmExports.euv_miniapp_keyboard === 'function') {
    wasmExports.euv_miniapp_keyboard(height);
  }
}

function dispatchNetworkStatus(status) {
  void status;
}

module.exports = {
  EUV_VENDOR,
  readSystemMetrics,
  executeHostCommand,
  mountPage,
  unmountPage,
  dispatchLifecycle,
  dispatchTouch,
  dispatchIme,
  dispatchTheme,
  dispatchMemoryWarning,
  dispatchKeyboardHeight,
  dispatchNetworkStatus
};
EOF

  if [ -n "${cfg_file}" ]; then
    cat > "${out_dir}/${cfg_file}" <<EOF
{
  "appid": "euv-showcase-${v}",
  "projectname": "euv-miniapp-${v}",
  "compileType": "miniprogram",
  "setting": {
    "es6": true,
    "minified": true,
    "urlCheck": false
  }
}
EOF
  fi

  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/assets/logo.png" 192 "${EUV_APP_ICON:-}" || true
  fi

  if [ "${HAS_WASM}" -eq 1 ]; then
    cp "${WASM_STAGE}/euv_example_bg.wasm" "${out_dir}/runtime/euv_app.wasm"
  fi
  log_info "Generated MiniApp host shell (${v}, namespace=${api_ns}) in ${out_dir}"
}

emit_harmony_atomic_shell() {
  local out_dir="${OUT_BASE}/harmony-atomic"
  mkdir -p "${out_dir}/entry/src/main/ets/pages" "${out_dir}/entry/src/main/ets/entryability"
  cat > "${out_dir}/entry/src/main/module.json5" <<'EOF'
{
  "module": {
    "name": "entry",
    "type": "entry",
    "mainElement": "AtomicAbility",
    "deviceTypes": ["phone", "tablet", "wearable"],
    "deliveryWithInstall": true,
    "installationFree": true,
    "abilities": [
      {
        "name": "AtomicAbility",
        "srcEntry": "./ets/entryability/AtomicAbility.ets",
        "exported": true
      }
    ]
  }
}
EOF
  cat > "${out_dir}/entry/src/main/ets/pages/Index.ets" <<'EOF'
@Entry
@Component
struct AtomicIndex {
  build() {
    Stack() {
      XComponent({
        id: 'euv_atomic_xcomponent',
        type: XComponentType.SURFACE,
        libraryname: 'euv_harmony_host'
      })
        .width('100%')
        .height('100%')
    }
    .width('100%')
    .height('100%')
    .backgroundColor('#09090B')
  }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/entry/src/main/resources/base/media/app_icon.png" 192 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated HarmonyOS Atomic Service host shell (installationFree=true) in ${out_dir}"
}

for target in "${TARGETS[@]}"; do
  case "${target}" in
    wechat)
      emit_js_miniapp_shell "wechat" "wx" "wxml" "wxss" "project.config.json"
      ;;
    alipay)
      emit_js_miniapp_shell "alipay" "my" "axml" "acss" "mini.project.json"
      ;;
    douyin)
      emit_js_miniapp_shell "douyin" "tt" "ttml" "ttss" "project.config.json"
      ;;
    baidu)
      emit_js_miniapp_shell "baidu" "swan" "swan" "css" "project.swan.json"
      ;;
    qq)
      emit_js_miniapp_shell "qq" "qq" "qml" "qss" "project.config.json"
      ;;
    kuaishou)
      emit_js_miniapp_shell "kuaishou" "ks" "ksml" "css" "project.config.json"
      ;;
    harmony-atomic)
      emit_harmony_atomic_shell
      ;;
    *)
      log_error "Unsupported MiniApp vendor: ${target} (expected wechat|alipay|douyin|baidu|qq|kuaishou|harmony-atomic|all)"
      exit 1
      ;;
  esac
done
