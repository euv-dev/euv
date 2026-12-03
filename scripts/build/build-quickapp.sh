#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
# shellcheck source=wasm-host-common.sh
source "${REPO_ROOT}/scripts/build/wasm-host-common.sh"
load_local_env

VENDOR="${EUV_QUICKAPP_VENDOR:-all}"
SHELL_ONLY=0
RELEASE_MODE=1
OUT_BASE="${REPO_ROOT}/dist/quickapp"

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
    --release)
      RELEASE_MODE=1
      shift
      ;;
    --debug)
      RELEASE_MODE=0
      shift
      ;;
    --out-dir)
      OUT_BASE="${2:-${REPO_ROOT}/dist/quickapp}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

VENDOR_LOWER="$(printf '%s' "${VENDOR}" | tr '[:upper:]' '[:lower:]')"
TARGETS=()
case "${VENDOR_LOWER}" in
  all|quickapp)
    TARGETS=(alliance huawei)
    ;;
  alliance|quickapp-alliance|xiaomi|oppo|vivo|honor)
    TARGETS=(alliance)
    ;;
  huawei|quickapp-huawei)
    TARGETS=(huawei)
    ;;
  *)
    TARGETS=("${VENDOR_LOWER}")
    ;;
esac

if [ "${SHELL_ONLY}" -eq 0 ]; then
  build_shared_wasm_host "${RELEASE_MODE}"
fi

emit_quickapp_project() {
  local v="$1"
  local pkg_id="$2"
  local min_ver="$3"
  local out_dir="${OUT_BASE}/${v}"

  mkdir -p "${out_dir}/src/Index" "${out_dir}/src/Common"

  cat > "${out_dir}/package.json" <<EOF
{
  "name": "euv-quickapp-${v}",
  "version": "0.48.10",
  "description": "Euv Native Rust UI QuickApp Host (${v})",
  "scripts": {
    "build": "hap build",
    "release": "hap release"
  }
}
EOF

  cat > "${out_dir}/src/manifest.json" <<EOF
{
  "package": "${pkg_id}",
  "name": "Euv Studio",
  "versionName": "0.48.10",
  "versionCode": 4809,
  "minPlatformVersion": ${min_ver},
  "icon": "/Common/logo.png",
  "features": [
    { "name": "system.router" },
    { "name": "system.storage" },
    { "name": "system.clipboard" },
    { "name": "system.device" },
    { "name": "system.network" },
    { "name": "system.vibrator" },
    { "name": "system.prompt" },
    { "name": "system.share" },
    { "name": "system.sensor" }
  ],
  "config": {
    "logLevel": "off",
    "designWidth": 750
  },
  "router": {
    "entry": "Index",
    "pages": {
      "Index": {
        "component": "index"
      }
    }
  },
  "display": {
    "titleBar": false,
    "fullScreen": true,
    "statusBarImmersive": true,
    "statusBarTextStyle": "light",
    "backgroundColor": "#09090B"
  }
}
EOF

  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/Common/logo.png" 192 "${EUV_APP_ICON:-}" || true
  fi

  cat > "${out_dir}/src/Common/euv-bridge.js" <<EOF
const QUICKAPP_VENDOR = '${v}';
const DESIGN_WIDTH = 750;

function createQuickAppBridge(services, wasmGlue) {
  const state = {
    page: null,
    canvas: null,
    ctx: null,
    imgData: null,
    imgW: 0,
    imgH: 0,
    wasmApi: null,
    wasmMemory: null,
    running: false,
    rafId: 0,
    rafIsTimeout: false,
    metrics: {
      screenWidthPx: 1080,
      screenHeightPx: 2400,
      density: 3.0,
      logicalWidth: 360,
      logicalHeight: 800,
      statusBarDp: 36,
      navBarDp: 24,
      designWidth: DESIGN_WIDTH,
      isDark: false
    },
    lastAccel: [0, 9.80665, 0],
    lastGyro: [0, 0, 0]
  };

  function installOffscreenFontFactory() {
    const g = typeof globalThis !== 'undefined' ? globalThis : null;
    if (!g) return;
    g.__EUV_HOST_MODE = 'quickapp';
    if (typeof g.__euvCreateOffscreenCanvas !== 'function') {
      g.__euvCreateOffscreenCanvas = function (width, height) {
        const w = Math.max(1, Math.round(width || 128));
        const h = Math.max(1, Math.round(height || 128));
        if (typeof OffscreenCanvas !== 'undefined') {
          try {
            return new OffscreenCanvas(w, h);
          } catch (_e) {}
        }
        if (typeof document !== 'undefined' && typeof document.createElement === 'function') {
          const c = document.createElement('canvas');
          c.width = w;
          c.height = h;
          return c;
        }
        return null;
      };
    }
  }

  function applyDeviceInfo(info) {
    if (!info) return state.metrics;
    const sw = Math.max(240, Math.round(Number(info.screenWidth || info.windowWidth || 1080)));
    const sh = Math.max(240, Math.round(Number(info.screenHeight || info.windowHeight || 2400)));
    const density = Math.min(4.5, Math.max(0.75, Number(info.screenDensity || info.pixelRatio || 3.0)));
    const lw = Math.max(120, Math.round(sw / density));
    const lh = Math.max(120, Math.round(sh / density));
    const statusBarPx = Number(info.statusBarHeight || Math.round(36 * density));
    const navBarPx = Number(info.navBarHeight || Math.round(24 * density));
    state.metrics = {
      screenWidthPx: sw,
      screenHeightPx: sh,
      density,
      logicalWidth: lw,
      logicalHeight: lh,
      statusBarDp: Math.max(0, statusBarPx / density),
      navBarDp: Math.max(0, navBarPx / density),
      designWidth: DESIGN_WIDTH,
      isDark: info.theme === 'dark' || info.themeMode === 1
    };
    return state.metrics;
  }

  function designPxToDp(designVal) {
    const dw = Math.max(1, Number(state.metrics.designWidth || DESIGN_WIDTH));
    return (Number(designVal || 0) * state.metrics.logicalWidth) / dw;
  }

  function executeHostCommand(cmd) {
    if (!cmd) return;
    const s = services || {};
    switch (cmd.kind) {
      case 'routerPush':
      case 'navigateTo':
        if (s.router && typeof s.router.push === 'function') s.router.push({ uri: cmd.uri || cmd.url || '' });
        break;
      case 'routerBack':
      case 'navigateBack':
        if (s.router && typeof s.router.back === 'function') s.router.back();
        break;
      case 'storageSet':
      case 'setStorageSync':
        if (s.storage && typeof s.storage.set === 'function') s.storage.set({ key: cmd.key, value: cmd.value });
        break;
      case 'storageDelete':
      case 'removeStorageSync':
        if (s.storage && typeof s.storage.delete === 'function') s.storage.delete({ key: cmd.key });
        break;
      case 'storageClear':
      case 'clearStorageSync':
        if (s.storage && typeof s.storage.clear === 'function') s.storage.clear();
        break;
      case 'clipboardSet':
      case 'setClipboardData':
        if (s.clipboard && typeof s.clipboard.set === 'function') s.clipboard.set({ text: cmd.text || cmd.value || '' });
        break;
      case 'setTitleBar':
      case 'setTitle':
        if (state.page && state.page.\$page && typeof state.page.\$page.setTitleBar === 'function') {
          state.page.\$page.setTitleBar({ text: cmd.value || '' });
        }
        break;
      case 'vibrateShort':
        if (s.vibrator && typeof s.vibrator.vibrate === 'function') s.vibrator.vibrate({ mode: 'short' });
        break;
      case 'showToast':
        if (s.prompt && typeof s.prompt.showToast === 'function') s.prompt.showToast({ message: cmd.message || '' });
        break;
      case 'showKeyboard':
        if (state.page && typeof state.page.setImeFocus === 'function') {
          state.page.setImeFocus(Boolean(cmd.enabled));
        }
        break;
      case 'openUrl':
        if (s.router && typeof s.router.push === 'function') {
          s.router.push({ uri: cmd.url || '' });
        }
        break;
      default:
        break;
    }
  }

  function drainCommands() {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_drain_commands_json !== 'function') return [];
    const raw = state.wasmApi.euv_host_drain_commands_json();
    if (!raw || raw === '[]') return [];
    try {
      const list = JSON.parse(raw);
      if (Array.isArray(list)) {
        for (let i = 0; i < list.length; i += 1) {
          executeHostCommand(list[i]);
        }
        return list;
      }
    } catch (_ignored) {}
    return [];
  }

  function ensureImageData(pw, ph) {
    if (state.imgData && state.imgW === pw && state.imgH === ph) return state.imgData;
    if (state.ctx && typeof state.ctx.createImageData === 'function') {
      state.imgData = state.ctx.createImageData(pw, ph);
    } else if (typeof ImageData !== 'undefined') {
      state.imgData = new ImageData(pw, ph);
    } else {
      state.imgData = { width: pw, height: ph, data: new Uint8ClampedArray(pw * ph * 4) };
    }
    state.imgW = pw;
    state.imgH = ph;
    return state.imgData;
  }

  function blitFrame(forceFull) {
    if (!state.wasmApi || !state.wasmMemory || !state.ctx || !state.canvas) return false;
    const ptr = state.wasmApi.euv_host_framebuffer_ptr();
    const len = state.wasmApi.euv_host_framebuffer_len();
    const pw = state.wasmApi.euv_host_framebuffer_width();
    const ph = state.wasmApi.euv_host_framebuffer_height();
    if (!ptr || !len || !pw || !ph) return false;
    if (state.canvas.width !== pw) state.canvas.width = pw;
    if (state.canvas.height !== ph) state.canvas.height = ph;
    const dx = forceFull ? 0 : state.wasmApi.euv_host_dirty_x();
    const dy = forceFull ? 0 : state.wasmApi.euv_host_dirty_y();
    const dw = forceFull ? pw : state.wasmApi.euv_host_dirty_w();
    const dh = forceFull ? ph : state.wasmApi.euv_host_dirty_h();
    if (!dw || !dh) return false;
    const rgba = new Uint8ClampedArray(state.wasmMemory.buffer, ptr, len);
    const imgData = ensureImageData(pw, ph);
    if (dx === 0 && dy === 0 && dw === pw && dh === ph) {
      imgData.data.set(rgba);
      state.ctx.putImageData(imgData, 0, 0);
    } else {
      const dst = imgData.data;
      const stride = pw * 4;
      const rowBytes = dw * 4;
      for (let row = 0; row < dh; row += 1) {
        const off = (dy + row) * stride + dx * 4;
        dst.set(rgba.subarray(off, off + rowBytes), off);
      }
      state.ctx.putImageData(imgData, 0, 0, dx, dy, dw, dh);
    }
    return true;
  }

  function stepNow(dtSecs, forceRender) {
    if (!state.wasmApi) return false;
    const rendered = state.wasmApi.euv_host_step(dtSecs, Boolean(forceRender));
    drainCommands();
    if (rendered) return blitFrame(Boolean(forceRender));
    return false;
  }

  function scheduleNextFrame(cb) {
    if (typeof requestAnimationFrame === 'function') {
      state.rafIsTimeout = false;
      state.rafId = requestAnimationFrame(cb);
    } else {
      state.rafIsTimeout = true;
      state.rafId = setTimeout(() => cb(Date.now()), 16);
    }
  }

  function startLoop() {
    if (state.running || !state.canvas) return;
    state.running = true;
    let lastTs = 0;
    const tick = (ts) => {
      if (!state.running) return;
      const now = typeof ts === 'number' && ts > 0 ? ts : Date.now();
      const dt = lastTs > 0 ? Math.min(0.05, Math.max(0.002, (now - lastTs) / 1000)) : (1 / 60);
      lastTs = now;
      stepNow(dt, false);
      if (state.running) scheduleNextFrame(tick);
    };
    scheduleNextFrame(tick);
  }

  function stopLoop() {
    state.running = false;
    if (!state.rafId) return;
    if (state.rafIsTimeout) clearTimeout(state.rafId);
    else if (typeof cancelAnimationFrame === 'function') cancelAnimationFrame(state.rafId);
    state.rafId = 0;
  }

  async function mount(page, canvas, deviceInfo) {
    state.page = page;
    state.canvas = canvas;
    state.ctx = canvas && typeof canvas.getContext === 'function' ? canvas.getContext('2d') : null;
    applyDeviceInfo(deviceInfo);
    installOffscreenFontFactory();
    const glue = wasmGlue || (typeof globalThis !== 'undefined' && globalThis.__euvWasmBindgen) || null;
    if (!glue || typeof glue.__euvInitHost !== 'function') return false;
    const wasmSource = (typeof globalThis !== 'undefined' && globalThis.__EUV_WASM_SOURCE) || '/Common/euv_app.wasm';
    const initialized = await glue.__euvInitHost(wasmSource);
    state.wasmApi = initialized.api;
    state.wasmMemory = initialized.memory;
    state.wasmApi.euv_host_init(
      2,
      QUICKAPP_VENDOR,
      state.metrics.logicalWidth,
      state.metrics.logicalHeight,
      state.metrics.density,
      state.metrics.statusBarDp,
      state.metrics.navBarDp
    );
    if (state.metrics.isDark) {
      state.wasmApi.euv_host_theme(true);
      state.wasmApi.euv_host_step(1 / 60, true);
    }
    blitFrame(true);
    drainCommands();
    startLoop();
    return true;
  }

  function dispatchDesignTouch(phase, event) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_touch !== 'function') return;
    const touches = (event && (event.changedTouches || event.touches)) || [];
    const phaseTag = phase === 'down' ? 0 : phase === 'move' ? 1 : phase === 'up' ? 2 : 3;
    for (let i = 0; i < touches.length; i += 1) {
      const t = touches[i];
      const rawX = Number(typeof t.offsetX === 'number' ? t.offsetX : (typeof t.clientX === 'number' ? t.clientX : (t.x || 0)));
      const rawY = Number(typeof t.offsetY === 'number' ? t.offsetY : (typeof t.clientY === 'number' ? t.clientY : (t.y || 0)));
      state.wasmApi.euv_host_touch(phaseTag, Number(t.identifier || 0), designPxToDp(rawX), designPxToDp(rawY));
    }
    stepNow(1 / 60, false);
  }

  function dispatchLifecycle(tag, payload) {
    if (tag === 3 || tag === 4) {
      stopLoop();
    } else if (tag === 2 && state.canvas && state.wasmApi) {
      startLoop();
    }
    if (!state.wasmApi || typeof state.wasmApi.euv_host_lifecycle !== 'function') return false;
    const consumed = Boolean(state.wasmApi.euv_host_lifecycle(tag, String(payload || '')));
    if (tag === 2 || tag === 5) stepNow(1 / 60, tag === 2);
    return consumed;
  }

  function dispatchIme(text, confirmed) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_ime !== 'function') return;
    state.wasmApi.euv_host_ime(String(text || ''), Boolean(confirmed));
    stepNow(1 / 60, false);
  }

  function dispatchTheme(isDark) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_theme !== 'function') return;
    state.wasmApi.euv_host_theme(Boolean(isDark));
    stepNow(1 / 60, true);
  }

  function dispatchNetwork(status) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_network !== 'function') return;
    state.wasmApi.euv_host_network(String(status || 'wifi'));
  }

  function dispatchSensor(accel, gyro) {
    if (accel) state.lastAccel = accel;
    if (gyro) state.lastGyro = gyro;
    if (!state.wasmApi || typeof state.wasmApi.euv_host_device_motion !== 'function') return;
    state.wasmApi.euv_host_device_motion(
      state.lastAccel[0], state.lastAccel[1], state.lastAccel[2],
      state.lastGyro[0], state.lastGyro[1], state.lastGyro[2]
    );
  }

  function navigate(route) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_navigate !== 'function') return 0;
    const hash = state.wasmApi.euv_host_navigate(String(route || '/'));
    blitFrame(true);
    drainCommands();
    return hash;
  }

  function getStats() {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_stats_json !== 'function') return null;
    try {
      return JSON.parse(state.wasmApi.euv_host_stats_json());
    } catch (_e) {
      return null;
    }
  }

  function destroy() {
    stopLoop();
    if (state.wasmApi && typeof state.wasmApi.euv_host_destroy === 'function') {
      state.wasmApi.euv_host_destroy();
    }
    state.canvas = null;
    state.ctx = null;
    state.imgData = null;
  }

  return {
    QUICKAPP_VENDOR,
    DESIGN_WIDTH,
    designPxToDp,
    mount,
    stepNow,
    drainCommands,
    executeHostCommand,
    dispatchDesignTouch,
    dispatchLifecycle,
    dispatchIme,
    dispatchTheme,
    dispatchNetwork,
    dispatchSensor,
    navigate,
    getStats,
    destroy
  };
}

export { QUICKAPP_VENDOR, DESIGN_WIDTH, createQuickAppBridge };
export default createQuickAppBridge;
EOF

  cat > "${out_dir}/src/app.ux" <<'EOF'
<script>
import device from '@system.device';
import network from '@system.network';

export default {
  euvDeviceInfo: null,
  euvNetworkType: 'wifi',
  onCreate() {
    device.getInfo({
      success: (info) => {
        this.euvDeviceInfo = info;
      }
    });
    network.subscribe({
      callback: (status) => {
        this.euvNetworkType = status && status.type ? status.type : 'unknown';
      }
    });
  },
  onDestroy() {
    network.unsubscribe();
  }
};
</script>
EOF

  cat > "${out_dir}/src/Index/index.ux" <<EOF
<template>
  <div class="euv-root">
    <canvas
      id="euv-canvas"
      class="euv-canvas"
      ontouchstart="onTouchStart"
      ontouchmove="onTouchMove"
      ontouchend="onTouchEnd"
      ontouchcancel="onTouchCancel"
    ></canvas>
    <input
      id="euv-ime-proxy"
      class="euv-ime-proxy"
      type="text"
      value="{{imeValue}}"
      onchange="onImeChange"
      onenterkeyclick="onImeConfirm"
    />
  </div>
</template>

<style>
  .euv-root {
    width: 750px;
    height: 100%;
    flex-direction: column;
    background-color: #09090b;
  }
  .euv-canvas {
    width: 750px;
    height: 100%;
  }
  .euv-ime-proxy {
    position: fixed;
    left: -9999px;
    top: -9999px;
    width: 1px;
    height: 1px;
    opacity: 0;
  }
</style>

<script>
import router from '@system.router';
import storage from '@system.storage';
import clipboard from '@system.clipboard';
import device from '@system.device';
import network from '@system.network';
import vibrator from '@system.vibrator';
import prompt from '@system.prompt';
import sensor from '@system.sensor';
import euvWasmGlue from '../Common/euv_wasm_glue.js';
import createQuickAppBridge from '../Common/euv-bridge.js';

export default {
  private: {
    imeValue: '',
    bridge: null
  },
  onReady() {
    const canvas = this.\$element('euv-canvas');
    this.bridge = createQuickAppBridge(
      { router, storage, clipboard, device, network, vibrator, prompt, sensor },
      euvWasmGlue
    );
    const boot = (info) => {
      this.bridge.mount(this, canvas, info || { screenWidth: 1080, screenHeight: 2400, screenDensity: 3.0 });
    };
    if (device && typeof device.getInfo === 'function') {
      device.getInfo({ success: boot, fail: () => boot(null) });
    } else {
      boot(null);
    }
    if (network && typeof network.subscribe === 'function') {
      network.subscribe({
        callback: (status) => {
          if (this.bridge) this.bridge.dispatchNetwork((status && status.type) || 'wifi');
        }
      });
    }
    if (sensor && typeof sensor.subscribeAccelerometer === 'function') {
      sensor.subscribeAccelerometer({
        interval: 'game',
        callback: (ev) => {
          if (this.bridge && ev) {
            this.bridge.dispatchSensor([Number(ev.x || 0), Number(ev.y || 0), Number(ev.z || 0)], null);
          }
        }
      });
    }
  },
  onShow() {
    if (this.bridge) this.bridge.dispatchLifecycle(2, '');
  },
  onHide() {
    if (this.bridge) this.bridge.dispatchLifecycle(3, '');
  },
  onDestroy() {
    if (sensor && typeof sensor.unsubscribeAccelerometer === 'function') {
      sensor.unsubscribeAccelerometer();
    }
    if (this.bridge) {
      this.bridge.dispatchLifecycle(4, '');
      this.bridge.destroy();
      this.bridge = null;
    }
  },
  onBackPress() {
    return this.bridge ? this.bridge.dispatchLifecycle(5, '') : false;
  },
  onConfigurationChanged(params) {
    if (this.bridge && params && typeof params.themeMode !== 'undefined') {
      this.bridge.dispatchTheme(params.themeMode === 1 || params.themeMode === 'dark');
    }
  },
  setImeFocus(enabled) {
    const el = this.\$element('euv-ime-proxy');
    if (el && typeof el.focus === 'function') {
      el.focus({ focus: Boolean(enabled) });
    }
  },
  onTouchStart(e) {
    if (this.bridge) this.bridge.dispatchDesignTouch('down', e);
  },
  onTouchMove(e) {
    if (this.bridge) this.bridge.dispatchDesignTouch('move', e);
  },
  onTouchEnd(e) {
    if (this.bridge) this.bridge.dispatchDesignTouch('up', e);
  },
  onTouchCancel(e) {
    if (this.bridge) this.bridge.dispatchDesignTouch('cancel', e);
  },
  onImeChange(e) {
    const val = (e && e.value) || '';
    if (this.bridge && val) this.bridge.dispatchIme(val, false);
    this.imeValue = '';
  },
  onImeConfirm(e) {
    const val = (e && e.value) || this.imeValue || '';
    if (this.bridge) this.bridge.dispatchIme(val, true);
    this.imeValue = '';
  }
};
</script>
EOF

  if [ "${HAS_WASM_HOST}" -eq 1 ]; then
    cp "${WASM_HOST_BIN}" "${out_dir}/src/Common/euv_app.wasm"
    cp "${WASM_HOST_GLUE_ESM}" "${out_dir}/src/Common/euv_wasm_glue.js"
    cp "${WASM_HOST_GLUE_CJS}" "${out_dir}/src/Common/euv_wasm_glue.cjs.js"
  fi

  if [ "${SHELL_ONLY}" -eq 0 ] && command -v hap >/dev/null 2>&1; then
    log_info "Building QuickApp .rpk bundle (${v}) via hap-toolkit..."
    (cd "${out_dir}" && hap release) || log_warn "hap release skipped for ${v}; source project generated in ${out_dir}"
  else
    log_info "Generated QuickApp project (${v}, package=${pkg_id}, wasm=${HAS_WASM_HOST}) in ${out_dir}"
  fi
}

for target in "${TARGETS[@]}"; do
  case "${target}" in
    alliance)
      emit_quickapp_project "alliance" "vip.ltpp.euv.quickapp" 1100
      ;;
    huawei)
      emit_quickapp_project "huawei" "vip.ltpp.euv.huawei.quickapp" 1100
      ;;
    *)
      log_error "Unsupported QuickApp vendor: ${target} (expected alliance|huawei|all)"
      exit 1
      ;;
  esac
done
