#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

VENDOR="${EUV_WEARABLE_VENDOR:-all}"
SHELL_ONLY=0
INSTALL_PKG=0
RELEASE_MODE=0
OUT_BASE="${REPO_ROOT}/dist/wearable"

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
    --install)
      INSTALL_PKG=1
      shift
      ;;
    --release)
      RELEASE_MODE=1
      shift
      ;;
    --out-dir)
      OUT_BASE="${2:-${REPO_ROOT}/dist/wearable}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

ALL_VENDORS=(wearos watchos harmony-watch vela vivo-watch oppo-watch garmin zeppos)
VENDOR_LOWER="$(printf '%s' "${VENDOR}" | tr '[:upper:]' '[:lower:]')"
TARGETS=()
case "${VENDOR_LOWER}" in
  all|wearable|generic|generic-wearable)
    TARGETS=("${ALL_VENDORS[@]}")
    ;;
  vivo|vivo-watch|blueos|blueos-watch|vivo-blueos)
    TARGETS=("vivo-watch")
    ;;
  oppo|oppo-watch|coloros-watch)
    TARGETS=("oppo-watch")
    ;;
  harmony-watch|harmony-wearable)
    TARGETS=("harmony-watch")
    ;;
  vela|hyperos-vela)
    TARGETS=("vela")
    ;;
  zeppos|amazfit)
    TARGETS=("zeppos")
    ;;
  *)
    TARGETS=("${VENDOR_LOWER}")
    ;;
esac

WASM_STAGE="${REPO_ROOT}/target/mobile-hosts/wearable-wasm"
WASM_ARTIFACT=""
HAS_WASM=0

build_wearable_wasm() {
  if [ "${HAS_WASM}" -eq 1 ] || [ "${SHELL_ONLY}" -eq 1 ]; then
    return
  fi
  mkdir -p "${WASM_STAGE}"
  if command -v wasm-pack >/dev/null 2>&1; then
    local wp_profile="--dev"
    if [ "${RELEASE_MODE}" -eq 1 ]; then
      wp_profile="--release"
    fi
    log_info "Building WebAssembly core (${wp_profile}) for Wearable WASM hosts..."
    (
      cd "${REPO_ROOT}/example"
      wasm-pack build --target web "${wp_profile}" --out-dir "${WASM_STAGE}"
    )
    if [ -f "${WASM_STAGE}/euv_example_bg.wasm" ]; then
      WASM_ARTIFACT="${WASM_STAGE}/euv_example_bg.wasm"
      if [ "${RELEASE_MODE}" -eq 1 ]; then
        local wasm_schema
        wasm_schema="$(strings "${WASM_ARTIFACT}" | grep -c "euv.ai.schema.v1" || true)"
        log_info "Wearable WASM built ($(du -h "${WASM_ARTIFACT}" | cut -f1)), release ai-schema=${wasm_schema}"
        [ "${wasm_schema}" -eq 0 ]
      else
        log_info "Wearable WASM built ($(du -h "${WASM_ARTIFACT}" | cut -f1))"
      fi
      HAS_WASM=1
    fi
  elif command -v cargo >/dev/null 2>&1; then
    local cargo_profile="debug"
    local cargo_flags=()
    if [ "${RELEASE_MODE}" -eq 1 ]; then
      cargo_profile="release"
      cargo_flags=(--release)
    fi
    log_info "Building cargo wasm32-unknown-unknown (${cargo_profile}) for Wearable WASM hosts..."
    (
      cd "${REPO_ROOT}"
      cargo build -p euv-example --lib --target wasm32-unknown-unknown "${cargo_flags[@]}"
    )
    local built_wasm="${REPO_ROOT}/target/wasm32-unknown-unknown/${cargo_profile}/euv_example.wasm"
    if [ -f "${built_wasm}" ]; then
      WASM_ARTIFACT="${built_wasm}"
      HAS_WASM=1
    fi
  fi
}

emit_watchos_shell() {
  local out_dir="${OUT_BASE}/watchos"
  mkdir -p "${out_dir}/EuvWatchApp"
  cat > "${out_dir}/EuvWatchApp/EuvWatchApp.swift" <<'EOF'
import SwiftUI
import WatchKit

@main
struct EuvWatchApp: App {
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.isLuminanceReduced) private var isLuminanceReduced
    @State private var crownValue: Double = 0.0

    var body: some Scene {
        WindowGroup {
            EuvWatchMetalHostView(
                crownDelta: $crownValue,
                isAmbient: isLuminanceReduced
            )
            .focusable(true)
            .digitalCrownRotation(
                $crownValue,
                from: -10000.0,
                through: 10000.0,
                by: 1.0,
                sensitivity: .medium,
                isContinuous: true,
                isHapticFeedbackEnabled: true
            )
            .ignoresSafeArea()
            .onChange(of: scenePhase) { _, phase in
                switch phase {
                case .active:
                    EuvWatchBridge.onLifecycle(tag: 1)
                case .inactive:
                    EuvWatchBridge.onLifecycle(tag: 2)
                case .background:
                    EuvWatchBridge.onLifecycle(tag: 3)
                @unknown default:
                    break
                }
            }
            .onChange(of: isLuminanceReduced) { _, ambient in
                EuvWatchBridge.onAmbientChanged(ambient: ambient)
            }
        }
    }
}

struct EuvWatchMetalHostView: View {
    @Binding var crownDelta: Double
    let isAmbient: Bool

    var body: some View {
        TimelineView(.periodic(from: .now, by: isAmbient ? 1.0 : (1.0 / 60.0))) { _ in
            Canvas { _, size in
                EuvWatchBridge.stepFrame(width: Float(size.width), height: Float(size.height), ambient: isAmbient)
            }
        }
    }
}

enum EuvWatchBridge {
    static func onLifecycle(tag: Int32) { _ = tag }
    static func onAmbientChanged(ambient: Bool) { _ = ambient }
    static func stepFrame(width: Float, height: Float, ambient: Bool) {
        _ = (width, height, ambient)
    }
}
EOF
  cat > "${out_dir}/EuvWatchApp/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key>
  <string>vip.ltpp.euv.showcase.watchkitapp</string>
  <key>CFBundleDisplayName</key>
  <string>Euv Watch</string>
  <key>CFBundleShortVersionString</key>
  <string>0.47.0</string>
  <key>WKApplication</key>
  <true/>
  <key>WKRunsIndependentlyOfCompanionApp</key>
  <true/>
</dict>
</plist>
EOF
  mkdir -p "${out_dir}/EuvWatchApp/Assets.xcassets/AppIcon.appiconset"
  cat > "${out_dir}/EuvWatchApp/Assets.xcassets/AppIcon.appiconset/Contents.json" <<'EOF'
{
  "images": [
    { "filename": "AppIcon.png", "idiom": "watch", "scale": "1x", "size": "1024x1024" }
  ],
  "info": { "author": "euv", "version": 1 }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/EuvWatchApp/Assets.xcassets/AppIcon.appiconset/AppIcon.png" 1024 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Apple watchOS SwiftUI + Digital Crown + Always-On host shell in ${out_dir}"
}

emit_vela_shell() {
  local out_dir="${OUT_BASE}/vela"
  mkdir -p "${out_dir}/src/pages/index" "${out_dir}/src/common"
  cat > "${out_dir}/src/manifest.json" <<'EOF'
{
  "package": "vip.ltpp.euv.vela.watch",
  "name": "Euv Watch",
  "versionName": "0.47.0",
  "versionCode": 470,
  "minPlatformVersion": 1000,
  "icon": "/common/logo.png",
  "config": {
    "designWidth": 466
  },
  "deviceTypeList": ["watch"],
  "features": [
    { "name": "system.vibrator" },
    { "name": "system.storage" },
    { "name": "system.router" }
  ],
  "router": {
    "entry": "pages/index",
    "pages": {
      "pages/index": {
        "component": "index"
      }
    }
  }
}
EOF
  cat > "${out_dir}/src/pages/index/index.ux" <<'EOF'
<template>
  <div class="watch-root">
    <canvas id="euv-watch-canvas" class="watch-canvas"></canvas>
  </div>
</template>
<style>
  .watch-root {
    width: 466px;
    height: 466px;
    background-color: #09090b;
  }
  .watch-canvas {
    width: 466px;
    height: 466px;
  }
</style>
<script>
export default {
  onShow() {},
  onHide() {},
  onDestroy() {}
};
</script>
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/common/logo.png" 192 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Xiaomi HyperOS / Vela Watch host shell in ${out_dir}"
}

emit_vivo_blueos_shell() {
  local out_dir="${OUT_BASE}/vivo-watch"
  mkdir -p "${out_dir}/src/pages/index" "${out_dir}/src/common"

  cat > "${out_dir}/blueos.config.json" <<'EOF'
{
  "appId": "vip.ltpp.euv.blueos.watch",
  "projectName": "euv-vivo-blueos-watch",
  "appType": "watch",
  "versionName": "0.47.0",
  "versionCode": 470,
  "minBlueOsVersion": "1.0.0",
  "designWidth": 466,
  "profiles": [
    { "name": "vivo-watch-round", "shape": "round", "width": 466, "height": 466, "dpr": 2.0 },
    { "name": "vivo-watch-gt", "shape": "squircle", "width": 390, "height": 450, "dpr": 2.0 }
  ],
  "wasmRuntime": {
    "module": "src/common/euv_app.wasm",
    "entry": "euv_blueos_entry"
  }
}
EOF

  cat > "${out_dir}/src/manifest.json" <<'EOF'
{
  "package": "vip.ltpp.euv.blueos.watch",
  "name": "Euv Watch",
  "versionName": "0.47.0",
  "versionCode": 470,
  "minPlatformVersion": 1100,
  "icon": "/common/logo.png",
  "deviceTypeList": ["watch"],
  "config": {
    "logLevel": "off",
    "designWidth": 466
  },
  "features": [
    { "name": "blueos.rotary" },
    { "name": "blueos.vibrator" },
    { "name": "blueos.display" },
    { "name": "system.storage" },
    { "name": "system.router" }
  ],
  "router": {
    "entry": "pages/index",
    "pages": {
      "pages/index": {
        "component": "index"
      }
    }
  },
  "display": {
    "titleBar": false,
    "fullScreen": true,
    "backgroundColor": "#09090B"
  }
}
EOF

  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/common/logo.png" 192 "${EUV_APP_ICON:-}" || true
  fi

  cat > "${out_dir}/src/app.ux" <<'EOF'
<script>
import display from '@blueos.display';
import storage from '@system.storage';

export default {
  euvBlueOsState: {
    ambient: false,
    active: false,
    wasmExports: null
  },
  onCreate() {
    this.euvBlueOsState.active = true;
    if (display && typeof display.getInfo === 'function') {
      display.getInfo({
        success: (info) => {
          this.euvBlueOsState.displayInfo = info;
        }
      });
    }
    if (storage && typeof storage.get === 'function') {
      storage.get({ key: 'euv_theme', success: () => {} });
    }
  },
  onDestroy() {
    this.euvBlueOsState.active = false;
    this.euvBlueOsState.wasmExports = null;
  }
};
</script>
EOF

  cat > "${out_dir}/src/pages/index/index.ux" <<'EOF'
<template>
  <div class="watch-root">
    <canvas
      id="euv-blueos-canvas"
      class="watch-canvas"
      ontouchstart="onTouchStart"
      ontouchmove="onTouchMove"
      ontouchend="onTouchEnd"
      ontouchcancel="onTouchCancel"
    ></canvas>
  </div>
</template>

<style>
  .watch-root {
    width: 466px;
    height: 466px;
    background-color: #09090b;
  }
  .watch-canvas {
    width: 466px;
    height: 466px;
  }
</style>

<script>
import rotary from '@blueos.rotary';
import vibrator from '@blueos.vibrator';
import display from '@blueos.display';
import storage from '@system.storage';
import router from '@system.router';

export default {
  private: {
    running: false,
    isAmbient: false,
    canvasCtx: null,
    wasmExports: null,
    frameTimer: null
  },
  onReady() {
    const canvas = this.$element('euv-blueos-canvas');
    if (canvas && typeof canvas.getContext === 'function') {
      this.canvasCtx = canvas.getContext('2d');
    }
    this.initWasmRuntime();
    this.subscribeRotaryCrown();
    this.subscribeAmbientMode();
    this.startFrameLoop();
  },
  onShow() {
    this.running = true;
    this.dispatchLifecycle(1);
    this.startFrameLoop();
  },
  onHide() {
    this.running = false;
    this.stopFrameLoop();
    this.dispatchLifecycle(2);
  },
  onDestroy() {
    this.running = false;
    this.stopFrameLoop();
    if (rotary && typeof rotary.unsubscribe === 'function') {
      rotary.unsubscribe();
    }
    this.dispatchLifecycle(3);
    this.canvasCtx = null;
    this.wasmExports = null;
  },
  initWasmRuntime() {
    if (typeof WebAssembly === 'undefined' || typeof WebAssembly.instantiate !== 'function') {
      return;
    }
    try {
      Promise.resolve(WebAssembly.instantiate('/common/euv_app.wasm', {}))
        .then((res) => {
          const exports = (res && res.instance && res.instance.exports) || null;
          this.wasmExports = exports;
          if (exports && typeof exports.euv_blueos_entry === 'function') {
            exports.euv_blueos_entry();
          }
        })
        .catch(() => {});
    } catch (_ignored) {}
  },
  subscribeRotaryCrown() {
    if (!rotary || typeof rotary.subscribe !== 'function') {
      return;
    }
    rotary.subscribe({
      callback: (ev) => {
        const delta = Number((ev && (ev.delta || ev.step)) || 0);
        if (delta !== 0 && vibrator && typeof vibrator.vibrate === 'function') {
          vibrator.vibrate({ mode: 'short' });
        }
        if (this.wasmExports && typeof this.wasmExports.euv_blueos_crown === 'function') {
          this.wasmExports.euv_blueos_crown(delta);
        }
      }
    });
  },
  subscribeAmbientMode() {
    if (!display || typeof display.onAmbientModeChange !== 'function') {
      return;
    }
    display.onAmbientModeChange({
      callback: (ev) => {
        const ambient = Boolean(ev && ev.ambient);
        this.isAmbient = ambient;
        if (this.wasmExports && typeof this.wasmExports.euv_blueos_ambient === 'function') {
          this.wasmExports.euv_blueos_ambient(ambient ? 1 : 0);
        }
        this.stopFrameLoop();
        if (this.running) {
          this.startFrameLoop();
        }
      }
    });
  },
  startFrameLoop() {
    if (this.frameTimer !== null) {
      return;
    }
    this.running = true;
    const intervalMs = this.isAmbient ? 1000 : 16;
    this.frameTimer = setInterval(() => {
      if (!this.running) {
        return;
      }
      if (this.wasmExports && typeof this.wasmExports.euv_blueos_step === 'function') {
        this.wasmExports.euv_blueos_step(this.isAmbient ? 1.0 : 0.016667);
      }
    }, intervalMs);
  },
  stopFrameLoop() {
    if (this.frameTimer !== null) {
      clearInterval(this.frameTimer);
      this.frameTimer = null;
    }
  },
  dispatchLifecycle(tag) {
    if (this.wasmExports && typeof this.wasmExports.euv_blueos_lifecycle === 'function') {
      this.wasmExports.euv_blueos_lifecycle(tag);
    }
  },
  dispatchTouch(phase, event) {
    const touches = (event && (event.changedTouches || event.touches)) || [];
    if (this.wasmExports && typeof this.wasmExports.euv_blueos_touch === 'function') {
      for (let i = 0; i < touches.length; i += 1) {
        const t = touches[i];
        this.wasmExports.euv_blueos_touch(
          phase,
          Number(t.identifier || 0),
          Number(t.clientX || t.x || 0),
          Number(t.clientY || t.y || 0)
        );
      }
    }
  },
  onTouchStart(e) {
    this.dispatchTouch(0, e);
  },
  onTouchMove(e) {
    this.dispatchTouch(1, e);
  },
  onTouchEnd(e) {
    this.dispatchTouch(2, e);
  },
  onTouchCancel(e) {
    this.dispatchTouch(3, e);
  },
  persistValue(key, value) {
    if (storage && typeof storage.set === 'function') {
      storage.set({ key, value });
    }
  },
  navigate(uri) {
    if (router && typeof router.push === 'function') {
      router.push({ uri });
    }
  }
};
</script>
EOF

  build_wearable_wasm
  if [ "${HAS_WASM}" -eq 1 ] && [ -n "${WASM_ARTIFACT}" ]; then
    cp "${WASM_ARTIFACT}" "${out_dir}/src/common/euv_app.wasm"
  fi
  log_info "Generated vivo BlueOS Watch Studio project (466x466 round + GT profile, euv_blueos_entry) in ${out_dir}"
}

emit_oppo_watch_shell() {
  local out_dir="${OUT_BASE}/oppo-watch"
  mkdir -p "${out_dir}/src/main/java/vip/ltpp/euv/oppowatch"

  cat > "${out_dir}/oppo-watch.config.json" <<'EOF'
{
  "vendor": "oppo-watch",
  "ecosystem": "OPPO ColorOS Watch / Wear OS Hybrid",
  "versionName": "0.47.0",
  "versionCode": 470,
  "display": {
    "shape": "squircle",
    "width": 402,
    "height": 476,
    "dpr": 2.0,
    "hasRotaryCrown": true,
    "supportsAod": true
  },
  "wearOsApkScript": "scripts/build/build-android-apk.sh --wearos"
}
EOF

  cat > "${out_dir}/AndroidManifest.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="vip.ltpp.euv.oppowatch"
    android:versionCode="470"
    android:versionName="0.47.0">
  <uses-sdk android:minSdkVersion="30" android:targetSdkVersion="35" />
  <uses-feature android:name="android.hardware.type.watch" />
  <uses-permission android:name="android.permission.WAKE_LOCK" />
  <application
      android:icon="@mipmap/ic_launcher"
      android:label="Euv Watch (OPPO)"
      android:theme="@android:style/Theme.DeviceDefault">
    <meta-data android:name="com.google.android.wearable.standalone" android:value="true" />
    <activity
        android:name=".EuvOppoWatchActivity"
        android:exported="true"
        android:launchMode="singleTask">
      <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
      </intent-filter>
    </activity>
  </application>
</manifest>
EOF

  cat > "${out_dir}/src/main/java/vip/ltpp/euv/oppowatch/EuvOppoWatchActivity.java" <<'EOF'
package vip.ltpp.euv.oppowatch;

import android.app.Activity;
import android.os.Bundle;
import android.view.InputDevice;
import android.view.MotionEvent;

public final class EuvOppoWatchActivity extends Activity {
    private boolean ambientMode = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
    }

    @Override
    protected void onResume() {
        super.onResume();
        ambientMode = false;
    }

    @Override
    protected void onPause() {
        super.onPause();
        ambientMode = true;
    }

    @Override
    public boolean onGenericMotionEvent(MotionEvent event) {
        if (event != null
                && event.getAction() == MotionEvent.ACTION_SCROLL
                && event.isFromSource(InputDevice.SOURCE_ROTARY_ENCODER)) {
            float delta = -event.getAxisValue(MotionEvent.AXIS_SCROLL);
            return delta != 0.0f || ambientMode;
        }
        return super.onGenericMotionEvent(event);
    }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/main/res/mipmap-xxhdpi/ic_launcher.png" 144 "${EUV_APP_ICON:-}" || true
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/main/res/mipmap-xxxhdpi/ic_launcher.png" 192 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated OPPO ColorOS Watch / Wear OS host shell in ${out_dir}"
}

emit_garmin_shell() {
  local out_dir="${OUT_BASE}/garmin"
  mkdir -p "${out_dir}/source"

  cat > "${out_dir}/manifest.xml" <<'EOF'
<?xml version="1.0"?>
<iq:manifest xmlns:iq="http://www.garmin.com/xml/connectiq" version="3">
  <iq:application
      entry="EuvWatchApp"
      id="euv-garmin-connectiq-watch"
      minSdkVersion="4.2.0"
      name="@Strings.AppName"
      type="watch-app"
      version="0.47.0">
    <iq:products>
      <iq:product id="fenix7" />
      <iq:product id="epix2" />
      <iq:product id="venu3" />
      <iq:product id="forerunner965" />
    </iq:products>
    <iq:permissions />
    <iq:languages>
      <iq:language>eng</iq:language>
    </iq:languages>
  </iq:application>
</iq:manifest>
EOF

  cat > "${out_dir}/monkey.jungle" <<'EOF'
project.manifest = manifest.xml
EOF

  cat > "${out_dir}/source/EuvWatchApp.mc" <<'EOF'
import Toybox.Application;
import Toybox.Graphics;
import Toybox.WatchUi;

class EuvWatchView extends WatchUi.View {
    private var mIsAmbient as Boolean = false;

    function initialize() {
        View.initialize();
    }

    function onUpdate(dc as Dc) as Void {
        dc.setColor(Graphics.COLOR_WHITE, Graphics.COLOR_BLACK);
        dc.clear();
        dc.drawText(
            dc.getWidth() / 2,
            dc.getHeight() / 2,
            Graphics.FONT_SMALL,
            mIsAmbient ? "Euv AOD 1Hz" : "Euv Watch",
            Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER
        );
    }

    function onEnterSleep() as Void {
        mIsAmbient = true;
        WatchUi.requestUpdate();
    }

    function onExitSleep() as Void {
        mIsAmbient = false;
        WatchUi.requestUpdate();
    }
}

class EuvWatchDelegate extends WatchUi.BehaviorDelegate {
    function initialize() {
        BehaviorDelegate.initialize();
    }

    function onBack() as Boolean {
        return false;
    }
}

class EuvWatchApp extends Application.AppBase {
    function initialize() {
        AppBase.initialize();
    }

    function getInitialView() as [Views] or [Views, InputDelegates] {
        return [new EuvWatchView(), new EuvWatchDelegate()];
    }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/resources/drawables/launcher_icon.png" 64 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Garmin Connect IQ (Monkey C) host shell in ${out_dir}"
}

emit_zeppos_shell() {
  local out_dir="${OUT_BASE}/zeppos"
  mkdir -p "${out_dir}/page"
  cat > "${out_dir}/app.json" <<'EOF'
{
  "configVersion": "v3",
  "app": {
    "appId": 45000,
    "appName": "Euv Watch",
    "appType": "app",
    "icon": "icon.png",
    "version": { "code": 470, "name": "0.47.0" },
    "vender": "ltpp",
    "description": "Euv Native Rust UI Zepp OS Wearable Host"
  },
  "permissions": ["device:os.local_storage"],
  "runtime": {
    "apiVersion": { "compatible": "3.0.0", "target": "3.0.0", "minVersion": "3.0.0" }
  },
  "targets": {
    "round-480": {
      "module": {
        "page": { "pages": ["page/index"] }
      },
      "platforms": [{ "st": "r" }],
      "designWidth": 480
    }
  }
}
EOF
  cat > "${out_dir}/page/index.js" <<'EOF'
Page({
  build() {
    if (typeof hmUI !== 'undefined' && hmUI.createWidget) {
      hmUI.createWidget(hmUI.widget.CANVAS, { x: 0, y: 0, w: 480, h: 480 });
    }
    if (typeof hmApp !== 'undefined' && hmApp.registerSpinEvent) {
      hmApp.registerSpinEvent((key, degree) => {
        void key;
        void degree;
        return true;
      });
    }
  },
  onDestroy() {}
});
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/assets/icon.png" 100 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Amazfit Zepp OS Wearable host shell in ${out_dir}"
}

for target in "${TARGETS[@]}"; do
  case "${target}" in
    wearos)
      if [ "${SHELL_ONLY}" -eq 1 ]; then
        mkdir -p "${OUT_BASE}/wearos"
        cat > "${OUT_BASE}/wearos/README.txt" <<'EOF'
Wear OS APK target delegates directly to:
  scripts/build/build-android-apk.sh --wearos [--install]
Output APK: dist/wearos/EuvShowcaseWearOS.apk (AVD: euv_wearos_watch)
EOF
        log_info "Wear OS target configured via scripts/build/build-android-apk.sh --wearos"
      else
        if [ "${INSTALL_PKG}" -eq 1 ]; then
          "${REPO_ROOT}/scripts/build/build-android-apk.sh" --wearos --install
        else
          "${REPO_ROOT}/scripts/build/build-android-apk.sh" --wearos
        fi
      fi
      ;;
    watchos)
      emit_watchos_shell
      ;;
    harmony-watch)
      if [ "${SHELL_ONLY}" -eq 1 ]; then
        "${REPO_ROOT}/scripts/build/build-harmony.sh" --device wearable --shell-only --out-dir "${OUT_BASE}/harmony-watch"
      else
        "${REPO_ROOT}/scripts/build/build-harmony.sh" --device wearable --out-dir "${OUT_BASE}/harmony-watch"
      fi
      ;;
    vela)
      emit_vela_shell
      ;;
    vivo-watch)
      emit_vivo_blueos_shell
      ;;
    oppo-watch)
      emit_oppo_watch_shell
      ;;
    garmin)
      emit_garmin_shell
      ;;
    zeppos)
      emit_zeppos_shell
      ;;
    *)
      log_error "Unsupported Wearable vendor: ${target} (expected wearos|watchos|harmony-watch|vela|vivo-watch|oppo-watch|garmin|zeppos|all)"
      exit 1
      ;;
  esac
done
