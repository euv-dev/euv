#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

VENDOR="${EUV_WEARABLE_VENDOR:-all}"
SHELL_ONLY=0
INSTALL_PKG=0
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
    --out-dir)
      OUT_BASE="${2:-${REPO_ROOT}/dist/wearable}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

ALL_VENDORS=(wearos watchos harmony-watch vela zeppos)
TARGETS=()
if [ "${VENDOR}" = "all" ]; then
  TARGETS=("${ALL_VENDORS[@]}")
else
  TARGETS=("${VENDOR}")
fi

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
  <string>0.46.0</string>
  <key>WKApplication</key>
  <true/>
  <key>WKRunsIndependentlyOfCompanionApp</key>
  <true/>
</dict>
</plist>
EOF
  log_info "Generated Apple watchOS SwiftUI + Digital Crown + Always-On host shell in ${out_dir}"
}

emit_vela_shell() {
  local out_dir="${OUT_BASE}/vela"
  mkdir -p "${out_dir}/src/pages/index"
  cat > "${out_dir}/src/manifest.json" <<'EOF'
{
  "package": "vip.ltpp.euv.vela.watch",
  "name": "Euv Watch",
  "versionName": "0.46.0",
  "versionCode": 460,
  "minPlatformVersion": 1000,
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
  log_info "Generated Xiaomi HyperOS / Vela Watch host shell in ${out_dir}"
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
    "version": { "code": 460, "name": "0.46.0" },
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
    zeppos)
      emit_zeppos_shell
      ;;
    *)
      log_error "Unsupported Wearable vendor: ${target} (expected wearos|watchos|harmony-watch|vela|zeppos|all)"
      exit 1
      ;;
  esac
done
