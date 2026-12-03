#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

DEVICE_TYPE="${EUV_HARMONY_DEVICE:-phone}"
ABI_MODE="${EUV_HARMONY_ABI:-auto}"
SHELL_ONLY=0
INSTALL_HAP=0
OUT_DIR_OVERRIDE=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --device|--form-factor)
      DEVICE_TYPE="${2:-phone}"
      shift 2
      ;;
    --abi)
      ABI_MODE="${2:-auto}"
      shift 2
      ;;
    --release)
      shift
      ;;
    --shell-only)
      SHELL_ONLY=1
      shift
      ;;
    --install)
      INSTALL_HAP=1
      shift
      ;;
    --out-dir)
      OUT_DIR_OVERRIDE="${2:-}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

IS_PC_TARGET=0
SUPPORT_WINDOW_MODES_JSON='["fullscreen"]'
MODULE_DEVICE_TYPES_JSON='"phone"'
WINDOW_LIMITS_JSON=""

case "${DEVICE_TYPE}" in
  phone)
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Phone"
    MODULE_DEVICE_TYPES_JSON='"phone"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen", "split", "floating"]'
    ;;
  tablet)
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Tablet"
    MODULE_DEVICE_TYPES_JSON='"tablet"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen", "split", "floating"]'
    WINDOW_LIMITS_JSON='
        "minWindowWidth": 520,
        "minWindowHeight": 400,'
    ;;
  2in1|pc|harmony-pc|desktop)
    DEVICE_TYPE="2in1"
    IS_PC_TARGET=1
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Pc2In1"
    MODULE_DEVICE_TYPES_JSON='"2in1"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen", "split", "floating"]'
    WINDOW_LIMITS_JSON='
        "minWindowWidth": 640,
        "minWindowHeight": 480,
        "maxWindowWidth": 4096,
        "maxWindowHeight": 2560,'
    ;;
  universal)
    DEVICE_TYPE="universal"
    IS_PC_TARGET=1
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Pc2In1"
    MODULE_DEVICE_TYPES_JSON='"phone", "tablet", "2in1"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen", "split", "floating"]'
    WINDOW_LIMITS_JSON='
        "minWindowWidth": 360,
        "minWindowHeight": 480,
        "maxWindowWidth": 4096,
        "maxWindowHeight": 2560,'
    ;;
  foldable)
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Foldable"
    MODULE_DEVICE_TYPES_JSON='"phone", "tablet"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen", "split", "floating"]'
    ;;
  wearable|watch)
    DEVICE_TYPE="wearable"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Watch"
    MODULE_DEVICE_TYPES_JSON='"wearable"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen"]'
    ;;
  tv|vision)
    DEVICE_TYPE="tv"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Tv"
    MODULE_DEVICE_TYPES_JSON='"tv"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen"]'
    ;;
  car|automotive)
    DEVICE_TYPE="car"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Automotive"
    MODULE_DEVICE_TYPES_JSON='"car"'
    SUPPORT_WINDOW_MODES_JSON='["fullscreen", "split"]'
    ;;
  *)
    log_error "Unsupported HarmonyOS device type: ${DEVICE_TYPE} (expected phone|tablet|2in1|pc|universal|foldable|wearable|tv|car)"
    exit 1
    ;;
esac

if [ "${ABI_MODE}" = "auto" ]; then
  if [ "${IS_PC_TARGET}" -eq 1 ]; then
    ABI_LIST=(arm64-v8a x86_64)
  else
    ABI_LIST=(arm64-v8a)
  fi
elif [ "${ABI_MODE}" = "all" ]; then
  ABI_LIST=(arm64-v8a x86_64)
else
  ABI_LIST=("${ABI_MODE}")
fi

OUT_DIR="${OUT_DIR_OVERRIDE:-${REPO_ROOT}/dist/harmony/${DEVICE_TYPE}}"
BUILD_DIR="${REPO_ROOT}/target/mobile-hosts/harmony-${DEVICE_TYPE}"
mkdir -p \
  "${OUT_DIR}/hvigor" \
  "${OUT_DIR}/AppScope/resources/base/element" \
  "${OUT_DIR}/AppScope/resources/base/media" \
  "${OUT_DIR}/entry/src/main/ets/entryability" \
  "${OUT_DIR}/entry/src/main/ets/pages" \
  "${OUT_DIR}/entry/src/main/resources/base/profile" \
  "${OUT_DIR}/entry/src/main/cpp/types/libeuv_harmony_host" \
  "${OUT_DIR}/entry/libs/arm64-v8a" \
  "${BUILD_DIR}/rust/src"

cat > "${OUT_DIR}/oh-package.json5" <<'EOF'
{
  "modelVersion": "5.0.0",
  "name": "euv-harmony-showcase",
  "version": "0.49.4",
  "description": "Euv Native Rust UI HarmonyOS / OpenHarmony Stage-Model App & PC Host",
  "dependencies": {}
}
EOF

cat > "${OUT_DIR}/hvigorfile.ts" <<'EOF'
import { appTasks } from '@ohos/hvigor-ohos-plugin';

export default {
  system: appTasks,
  plugins: []
};
EOF

cat > "${OUT_DIR}/hvigor/hvigor-config.json5" <<'EOF'
{
  "modelVersion": "5.0.0",
  "dependencies": {}
}
EOF

cat > "${OUT_DIR}/build-profile.json5" <<'EOF'
{
  "app": {
    "signingConfigs": [],
    "products": [
      {
        "name": "default",
        "signingConfig": "default",
        "compatibleSdkVersion": "5.0.0(12)",
        "runtimeOS": "HarmonyOS"
      }
    ],
    "buildModeSet": [
      { "name": "debug" },
      { "name": "release" }
    ]
  },
  "modules": [
    {
      "name": "entry",
      "srcPath": "./entry",
      "targets": [
        {
          "name": "default",
          "applyToProducts": ["default"]
        }
      ]
    }
  ]
}
EOF

cat > "${OUT_DIR}/entry/oh-package.json5" <<'EOF'
{
  "name": "entry",
  "version": "0.49.4",
  "description": "Euv Native Rust ArkUI XComponent Entry Module",
  "main": "",
  "dependencies": {
    "libeuv_harmony_host.so": "file:./src/main/cpp/types/libeuv_harmony_host"
  }
}
EOF

cat > "${OUT_DIR}/entry/hvigorfile.ts" <<'EOF'
import { hapTasks } from '@ohos/hvigor-ohos-plugin';

export default {
  system: hapTasks,
  plugins: []
};
EOF

cat > "${OUT_DIR}/entry/build-profile.json5" <<'EOF'
{
  "apiType": "stageMode",
  "buildOption": {
    "externalNativeOptions": {
      "path": "./src/main/cpp/CMakeLists.txt",
      "arguments": "",
      "cppFlags": "-O3 -std=c++17"
    }
  },
  "targets": [
    {
      "name": "default"
    }
  ]
}
EOF

cat > "${OUT_DIR}/entry/src/main/cpp/types/libeuv_harmony_host/oh-package.json5" <<'EOF'
{
  "name": "libeuv_harmony_host.so",
  "types": "./index.d.ts",
  "version": "0.49.4",
  "description": "Euv Native Rust XComponent & N-API Host Bridge"
}
EOF

cat > "${OUT_DIR}/AppScope/app.json5" <<'EOF'
{
  "app": {
    "bundleName": "vip.ltpp.euv.showcase",
    "vendor": "ltpp",
    "versionCode": 49040,
    "versionName": "0.49.4",
    "icon": "$media:app_icon",
    "label": "$string:app_name"
  }
}
EOF

cat > "${OUT_DIR}/AppScope/resources/base/element/string.json" <<'EOF'
{
  "string": [
    {
      "name": "app_name",
      "value": "Euv Studio"
    }
  ]
}
EOF

if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
  python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
    "${OUT_DIR}/AppScope/resources/base/media/app_icon.png" 192 "${EUV_APP_ICON:-}" || true
fi

cat > "${OUT_DIR}/entry/src/main/module.json5" <<EOF
{
  "module": {
    "name": "entry",
    "type": "entry",
    "description": "Euv Native Rust XComponent Entry Module",
    "mainElement": "EntryAbility",
    "deviceTypes": [
      ${MODULE_DEVICE_TYPES_JSON}
    ],
    "deliveryWithInstall": true,
    "installationFree": false,
    "pages": "\$profile:main_pages",
    "abilities": [
      {
        "name": "EntryAbility",
        "srcEntry": "./ets/entryability/EntryAbility.ets",
        "description": "Euv Native UIAbility",
        "icon": "\$media:app_icon",
        "label": "\$string:app_name",
        "startWindowIcon": "\$media:app_icon",
        "startWindowBackground": "#09090B",
        "supportWindowMode": ${SUPPORT_WINDOW_MODES_JSON},${WINDOW_LIMITS_JSON}
        "exported": true,
        "skills": [
          {
            "entities": ["entity.system.home"],
            "actions": ["action.system.home"]
          },
          {
            "actions": ["ohos.want.action.viewData"],
            "uris": [{ "scheme": "euv" }]
          }
        ]
      }
    ],
    "requestPermissions": [
      { "name": "ohos.permission.INTERNET" },
      { "name": "ohos.permission.VIBRATE" },
      { "name": "ohos.permission.GET_NETWORK_INFO" }
    ]
  }
}
EOF

cat > "${OUT_DIR}/entry/src/main/resources/base/profile/main_pages.json" <<'EOF'
{
  "src": [
    "pages/Index"
  ]
}
EOF

cat > "${OUT_DIR}/entry/src/main/cpp/types/libeuv_harmony_host/index.d.ts" <<'EOF'
export const euvHarmonyCreate: (
  deviceType: string,
  widthPx: number,
  heightPx: number,
  density: number
) => number;
export const euvHarmonyDestroy: (handle: number) => void;
export const euvHarmonyOnLifecycle: (handle: number, hook: string, payload?: string) => void;
export const euvHarmonySetAvoidArea: (
  handle: number,
  topVp: number,
  rightVp: number,
  bottomVp: number,
  leftVp: number,
  immersive: boolean
) => void;
export const euvHarmonyResize: (
  handle: number,
  widthPx: number,
  heightPx: number,
  density: number
) => void;
export const euvHarmonyOnMemoryLevel: (handle: number, level: number) => void;
export const euvHarmonyOnConfigUpdate: (
  handle: number,
  isDark: boolean,
  locale: string,
  density: number,
  foldStatus: number
) => void;
export const euvHarmonyOnKeyboardHeight: (handle: number, heightVp: number) => void;
export const euvHarmonyTextInput: (handle: number, text: string) => void;
export const euvHarmonyBackPress: (handle: number) => boolean;
export const euvHarmonyOnDeviceMotion: (
  handle: number,
  gx: number,
  gy: number,
  gz: number,
  lx: number,
  ly: number,
  lz: number,
  wx: number,
  wy: number,
  wz: number,
  timestampNs: number
) => void;
export const euvHarmonyOnMouse: (
  handle: number,
  action: number,
  button: number,
  xPx: number,
  yPx: number
) => void;
export const euvHarmonyOnScroll: (
  handle: number,
  deltaX: number,
  deltaY: number
) => void;
export const euvHarmonyOnKey: (
  handle: number,
  keyCode: number,
  isDown: boolean,
  shift: boolean,
  ctrl: boolean,
  alt: boolean,
  meta: boolean,
  repeat: boolean
) => void;
export const euvHarmonyOnCrown: (handle: number, delta: number) => void;
export const euvHarmonyOnWindowMode: (handle: number, modeTag: number) => void;
export const euvHarmonyOnNetwork: (handle: number, statusTag: number) => void;
export const euvHarmonyDrainHostCommands: (handle: number) => string;
export const euvHarmonyStepFrame: (handle: number, dtSec: number) => number;
EOF

cat > "${OUT_DIR}/entry/src/main/ets/entryability/EntryAbility.ets" <<EOF
import UIAbility from '@ohos.app.ability.UIAbility';
import AbilityConstant from '@ohos.app.ability.AbilityConstant';
import Want from '@ohos.app.ability.Want';
import Configuration from '@ohos.app.ability.Configuration';
import window from '@ohos.window';
import display from '@ohos.display';
import sensor from '@ohos.sensor';
import pasteboard from '@ohos.pasteboard';
import vibrator from '@ohos.vibrator';
import pointer from '@ohos.multimodalInput.pointer';
import deviceInfo from '@ohos.deviceInfo';
import euvNative from 'libeuv_harmony_host.so';

const DEFAULT_DEVICE_TYPE: string = '${DEVICE_TYPE}';

function resolveRuntimeDeviceType(): string {
  try {
    const dt: string = (deviceInfo.deviceType || '').toLowerCase();
    if (dt === '2in1' || dt === 'pc') return '2in1';
    if (dt === 'tablet') return 'tablet';
    if (dt === 'wearable' || dt === 'litewearable') return 'wearable';
    if (dt === 'tv') return 'tv';
    if (dt === 'car') return 'car';
    if (dt === 'phone' && display.isFoldable()) return 'foldable';
    if (dt.length > 0) return dt;
  } catch (_e) {}
  return DEFAULT_DEVICE_TYPE;
}

export default class EntryAbility extends UIAbility {
  private nativeHandle: number = 0;
  private runtimeDeviceType: string = DEFAULT_DEVICE_TYPE;
  private density: number = 3.0;
  private mainWindow: window.Window | null = null;
  private commandTimer: number = -1;
  private motionActive: boolean = false;
  private gravDev: number[] = [0.0, 9.80665, 0.0];
  private linDev: number[] = [0.0, 0.0, 0.0];
  private gyroDev: number[] = [0.0, 0.0, 0.0];

  private isPcDesktop(): boolean {
    return this.runtimeDeviceType === '2in1' || this.runtimeDeviceType === 'pc';
  }

  onCreate(want: Want, _launchParam: AbilityConstant.LaunchParam): void {
    this.runtimeDeviceType = resolveRuntimeDeviceType();
    const defaultDisplay = display.getDefaultDisplaySync();
    this.density = Math.max(1.0, defaultDisplay.densityPixels || (this.isPcDesktop() ? 2.0 : 3.0));
    const initW: number = this.isPcDesktop()
      ? Math.min(defaultDisplay.width, Math.round(1440 * this.density))
      : defaultDisplay.width;
    const initH: number = this.isPcDesktop()
      ? Math.min(defaultDisplay.height, Math.round(900 * this.density))
      : defaultDisplay.height;
    this.nativeHandle = euvNative.euvHarmonyCreate(
      this.runtimeDeviceType,
      initW,
      initH,
      this.density
    );
    const wantUri: string = want.uri ?? '';
    euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onCreate', wantUri);
  }

  onNewWant(want: Want, _launchParam: AbilityConstant.LaunchParam): void {
    if (this.nativeHandle !== 0 && want.uri) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onNewWant', want.uri);
    }
  }

  onWindowStageCreate(windowStage: window.WindowStage): void {
    windowStage.on('windowStageEvent', (eventType: window.WindowStageEventType) => {
      if (this.nativeHandle === 0) return;
      if (eventType === window.WindowStageEventType.ACTIVE || eventType === window.WindowStageEventType.RESUMED) {
        euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onWindowActive', '');
      } else if (eventType === window.WindowStageEventType.INACTIVE || eventType === window.WindowStageEventType.PAUSED) {
        euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onWindowInactive', '');
      }
    });

    windowStage.getMainWindow((err, win) => {
      if (err.code || !win) return;
      this.mainWindow = win;
      if (this.isPcDesktop()) {
        try {
          win.setWindowDecorVisible(true);
          win.setWindowTitle('Euv Studio');
        } catch (_e) {}
        try {
          win.on('windowStatusChange', (status: window.WindowStatusType) => {
            if (this.nativeHandle === 0) return;
            let modeTag: number = 1;
            if (status === window.WindowStatusType.FULL_SCREEN) modeTag = 0;
            else if (status === window.WindowStatusType.FLOATING) modeTag = 1;
            else if (status === window.WindowStatusType.MAXIMIZE) modeTag = 2;
            else if (status === window.WindowStatusType.MINIMIZE) modeTag = 3;
            else if (status === window.WindowStatusType.SPLIT_SCREEN) modeTag = 4;
            euvNative.euvHarmonyOnWindowMode(this.nativeHandle, modeTag);
          });
        } catch (_e) {}
      } else {
        win.setWindowLayoutFullScreen(true);
      }
      this.pushAvoidArea(win);
      win.on('avoidAreaChange', () => this.pushAvoidArea(win));
      win.on('windowSizeChange', (size) => {
        if (this.nativeHandle !== 0) {
          euvNative.euvHarmonyResize(this.nativeHandle, size.width, size.height, this.density);
        }
      });
      win.on('keyboardHeightChange', (heightPx: number) => {
        if (this.nativeHandle !== 0) {
          euvNative.euvHarmonyOnKeyboardHeight(this.nativeHandle, heightPx / this.density);
        }
      });
    });

    AppStorage.setOrCreate('euvNativeHandle', this.nativeHandle);
    AppStorage.setOrCreate('euvDensity', this.density);
    AppStorage.setOrCreate('euvDeviceType', this.runtimeDeviceType);
    this.startHostCommandPump();
    windowStage.loadContent('pages/Index');
  }

  private startHostCommandPump(): void {
    if (this.commandTimer >= 0) return;
    this.commandTimer = setInterval(() => {
      this.drainHostCommands();
    }, 32);
  }

  private stopHostCommandPump(): void {
    if (this.commandTimer >= 0) {
      clearInterval(this.commandTimer);
      this.commandTimer = -1;
    }
  }

  private drainHostCommands(): void {
    if (this.nativeHandle === 0) return;
    const raw: string = euvNative.euvHarmonyDrainHostCommands(this.nativeHandle);
    if (!raw || raw === '[]') return;
    try {
      const cmds: Array<Record<string, Object>> = JSON.parse(raw);
      for (let i = 0; i < cmds.length; i += 1) {
        this.executeHostCommand(cmds[i]);
      }
    } catch (_e) {}
  }

  private executeHostCommand(cmd: Record<string, Object>): void {
    const kind: string = String(cmd['kind'] || '');
    const arg1: string = String(cmd['arg1'] || '');
    const arg2: string = String(cmd['arg2'] || '');
    if (kind === 'harmony_window_title' && this.mainWindow) {
      try { this.mainWindow.setWindowTitle(arg1); } catch (_e) {}
    } else if (kind === 'harmony_decorations' && this.mainWindow) {
      try { this.mainWindow.setWindowDecorVisible(arg1 === 'on'); } catch (_e) {}
    } else if (kind === 'harmony_always_on_top' && this.mainWindow) {
      try { this.mainWindow.setWindowTopmost(arg1 === 'on'); } catch (_e) {}
    } else if ((kind === 'fullscreen' || kind === 'harmony_window_mode') && this.mainWindow) {
      try {
        if (arg1 === 'on' || arg1 === 'fullscreen') {
          this.mainWindow.setWindowLayoutFullScreen(true);
          if (!this.isPcDesktop()) {
            this.mainWindow.setWindowSystemBarEnable([]);
          }
        } else if (arg1 === 'maximize') {
          this.mainWindow.maximize();
        } else if (arg1 === 'minimize') {
          this.mainWindow.minimize();
        } else if (this.isPcDesktop()) {
          this.mainWindow.setWindowLayoutFullScreen(false);
        } else {
          this.mainWindow.setWindowLayoutFullScreen(true);
          this.mainWindow.setWindowSystemBarEnable(['status', 'navigation']);
        }
      } catch (_e) {}
    } else if (kind === 'harmony_cursor' && this.mainWindow) {
      try {
        const winId: number = this.mainWindow.getWindowProperties().id;
        const styleId: number = Number(arg1) || 0;
        pointer.setPointerStyleSync(winId, styleId);
      } catch (_e) {}
    } else if (kind === 'clipboard') {
      try {
        const text: string = arg2.length > 0 ? arg2 : arg1;
        const data = pasteboard.createData(pasteboard.MIMETYPE_TEXT_PLAIN, text);
        pasteboard.getSystemPasteboard().setData(data);
      } catch (_e) {}
    } else if (kind === 'haptic') {
      try {
        vibrator.startVibration({ type: 'time', duration: 15 }, { id: 0, usage: 'touch' });
      } catch (_e) {}
    } else if (kind === 'open_url' && arg1.length > 0) {
      try {
        this.context.startAbility({ action: 'ohos.want.action.viewData', uri: arg1 });
      } catch (_e) {}
    } else if (kind === 'webview') {
      if (arg1 === 'close') {
        AppStorage.setOrCreate('euvWebViewVisible', false);
        AppStorage.setOrCreate('euvWebViewUrl', '');
      } else if (arg1 === 'frame') {
        AppStorage.setOrCreate('euvWebViewFrame', arg2);
      } else if (arg1 === 'reload') {
        const seq: number = (AppStorage.get<number>('euvWebViewReloadSeq') ?? 0) + 1;
        AppStorage.setOrCreate('euvWebViewReloadSeq', seq);
      } else if (arg1.length > 0) {
        AppStorage.setOrCreate('euvWebViewUrl', arg1);
        AppStorage.setOrCreate('euvWebViewTitle', arg2);
        AppStorage.setOrCreate('euvWebViewVisible', true);
      }
    } else if (kind === 'ime') {
      AppStorage.setOrCreate('euvImeActive', arg1 === 'show');
    }
  }

  private pushAvoidArea(win: window.Window): void {
    if (this.nativeHandle === 0) return;
    if (this.isPcDesktop()) {
      euvNative.euvHarmonySetAvoidArea(this.nativeHandle, 0, 0, 0, 0, false);
      return;
    }
    const sys = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_SYSTEM);
    const cutout = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_CUTOUT);
    const nav = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_NAVIGATION_INDICATOR);
    const topPx = Math.max(sys.topRect.height, cutout.topRect.height);
    const bottomPx = Math.max(sys.bottomRect.height, nav.bottomRect.height);
    const leftPx = Math.max(sys.leftRect.width, cutout.leftRect.width);
    const rightPx = Math.max(sys.rightRect.width, cutout.rightRect.width);
    euvNative.euvHarmonySetAvoidArea(
      this.nativeHandle,
      topPx / this.density,
      rightPx / this.density,
      bottomPx / this.density,
      leftPx / this.density,
      false
    );
  }

  private dispatchHarmonyMotion(timestampNs: number): void {
    if (this.nativeHandle === 0) return;
    let rot: number = 0;
    try {
      rot = display.getDefaultDisplaySync().rotation || 0;
    } catch (_e) {
      rot = 0;
    }
    const rGx = this.gravDev[0], rGy = this.gravDev[1], rGz = this.gravDev[2];
    const rLx = this.linDev[0], rLy = this.linDev[1], rLz = this.linDev[2];
    const rWx = this.gyroDev[0], rWy = this.gyroDev[1], rWz = this.gyroDev[2];
    let sGx = rGx, sGy = rGy;
    let sLx = rLx, sLy = rLy;
    let sWx = rWx, sWy = rWy;
    if (rot === 1) {
      sGx = -rGy; sGy = rGx;
      sLx = -rLy; sLy = rLx;
      sWx = -rWy; sWy = rWx;
    } else if (rot === 2) {
      sGx = -rGx; sGy = -rGy;
      sLx = -rLx; sLy = -rLy;
      sWx = -rWx; sWy = -rWy;
    } else if (rot === 3) {
      sGx = rGy; sGy = -rGx;
      sLx = rLy; sLy = -rLx;
      sWx = rWy; sWy = -rWx;
    }
    euvNative.euvHarmonyOnDeviceMotion(
      this.nativeHandle,
      -sGx,
      sGy,
      -rGz,
      sLx,
      -sLy,
      rLz,
      sWx,
      sWy,
      rWz,
      timestampNs
    );
  }

  private startMotionSensors(): void {
    if (this.motionActive || this.nativeHandle === 0 || this.isPcDesktop()) return;
    this.motionActive = true;
    try {
      sensor.on(sensor.SensorId.GRAVITY, (data: sensor.GravityResponse) => {
        this.gravDev = [data.x, data.y, data.z];
        this.dispatchHarmonyMotion(data.timestamp || 0);
      }, { interval: 16_000_000 });
    } catch (_e) {
      try {
        sensor.on(sensor.SensorId.ACCELEROMETER, (data: sensor.AccelerometerResponse) => {
          const a = 0.22;
          this.gravDev = [
            this.gravDev[0] * (1.0 - a) + data.x * a,
            this.gravDev[1] * (1.0 - a) + data.y * a,
            this.gravDev[2] * (1.0 - a) + data.z * a
          ];
          this.linDev = [data.x - this.gravDev[0], data.y - this.gravDev[1], data.z - this.gravDev[2]];
          this.dispatchHarmonyMotion(data.timestamp || 0);
        }, { interval: 16_000_000 });
      } catch (_e2) {}
    }
    try {
      sensor.on(sensor.SensorId.LINEAR_ACCELEROMETER, (data: sensor.LinearAccelerometerResponse) => {
        this.linDev = [data.x, data.y, data.z];
      }, { interval: 16_000_000 });
    } catch (_e) {}
    try {
      sensor.on(sensor.SensorId.GYROSCOPE, (data: sensor.GyroscopeResponse) => {
        this.gyroDev = [data.x, data.y, data.z];
      }, { interval: 16_000_000 });
    } catch (_e) {}
  }

  private stopMotionSensors(): void {
    if (!this.motionActive) return;
    this.motionActive = false;
    try { sensor.off(sensor.SensorId.GRAVITY); } catch (_e) {}
    try { sensor.off(sensor.SensorId.ACCELEROMETER); } catch (_e) {}
    try { sensor.off(sensor.SensorId.LINEAR_ACCELEROMETER); } catch (_e) {}
    try { sensor.off(sensor.SensorId.GYROSCOPE); } catch (_e) {}
  }

  onForeground(): void {
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onForeground', '');
      if (this.mainWindow) {
        this.pushAvoidArea(this.mainWindow);
      }
      this.startMotionSensors();
      this.startHostCommandPump();
    }
  }

  onBackground(): void {
    this.stopMotionSensors();
    this.stopHostCommandPump();
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onBackground', '');
    }
  }

  onWindowStageDestroy(): void {
    this.stopHostCommandPump();
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onWindowStageDestroy', '');
    }
    this.mainWindow = null;
  }

  onDestroy(): void {
    this.stopMotionSensors();
    this.stopHostCommandPump();
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onDestroy', '');
      euvNative.euvHarmonyDestroy(this.nativeHandle);
      this.nativeHandle = 0;
    }
  }

  onMemoryLevel(level: AbilityConstant.MemoryLevel): void {
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnMemoryLevel(this.nativeHandle, level);
    }
  }

  onConfigurationUpdate(newConfig: Configuration): void {
    if (this.nativeHandle === 0) return;
    try {
      const curDisplay = display.getDefaultDisplaySync();
      this.density = Math.max(1.0, curDisplay.densityPixels || this.density);
      AppStorage.setOrCreate('euvDensity', this.density);
    } catch (_e) {}
    const isDark = newConfig.colorMode === 0;
    const locale = newConfig.language ?? 'en-US';
    const foldStatus = display.isFoldable() ? display.getFoldStatus() : 0;
    euvNative.euvHarmonyOnConfigUpdate(
      this.nativeHandle,
      isDark,
      locale,
      this.density,
      foldStatus
    );
    if (this.mainWindow) {
      this.pushAvoidArea(this.mainWindow);
    }
  }
}
EOF

cat > "${OUT_DIR}/entry/src/main/ets/pages/Index.ets" <<'EOF'
import euvNative from 'libeuv_harmony_host.so';

@Entry
@Component
struct Index {
  @StorageLink('euvNativeHandle') nativeHandle: number = 0;
  @StorageLink('euvDensity') density: number = 2.0;
  @StorageLink('euvDeviceType') deviceType: string = 'phone';
  @StorageLink('euvImeActive') imeActive: boolean = false;
  @State imeBuffer: string = '';

  onBackPress(): boolean {
    if (this.nativeHandle !== 0) {
      return euvNative.euvHarmonyBackPress(this.nativeHandle);
    }
    return false;
  }

  build() {
    Stack() {
      XComponent({
        id: 'euv_xcomponent',
        type: XComponentType.SURFACE,
        libraryname: 'euv_harmony_host'
      })
        .width('100%')
        .height('100%')
        .focusable(true)
        .defaultFocus(true)
        .expandSafeArea([SafeAreaType.SYSTEM], [SafeAreaEdge.TOP, SafeAreaEdge.BOTTOM])
        .backgroundColor('#09090B')
        .onMouse((event: MouseEvent) => {
          if (this.nativeHandle === 0) return;
          let action: number = 3;
          if (event.action === MouseAction.Press) action = 1;
          else if (event.action === MouseAction.Release) action = 2;
          else if (event.action === MouseAction.Move) action = 3;
          let button: number = 0;
          if (event.button === MouseButton.Left) button = 1;
          else if (event.button === MouseButton.Right) button = 2;
          else if (event.button === MouseButton.Middle) button = 4;
          euvNative.euvHarmonyOnMouse(
            this.nativeHandle,
            action,
            button,
            event.x * this.density,
            event.y * this.density
          );
        })
        .onAxisEvent((event: AxisEvent) => {
          if (this.nativeHandle === 0) return;
          const dx: number = event.getHorizontalAxisValue ? event.getHorizontalAxisValue() : 0;
          const dy: number = event.getVerticalAxisValue ? event.getVerticalAxisValue() : 0;
          if (Math.abs(dx) > 0.001 || Math.abs(dy) > 0.001) {
            euvNative.euvHarmonyOnScroll(this.nativeHandle, dx, dy);
          }
        })
        .onKeyEvent((event: KeyEvent) => {
          if (this.nativeHandle === 0) return;
          const isDown: boolean = event.type === KeyType.Down;
          const shift: boolean = event.getModifierKeyState ? event.getModifierKeyState(['Shift']) : false;
          const ctrl: boolean = event.getModifierKeyState ? event.getModifierKeyState(['Ctrl']) : false;
          const alt: boolean = event.getModifierKeyState ? event.getModifierKeyState(['Alt']) : false;
          const meta: boolean = event.getModifierKeyState ? event.getModifierKeyState(['Fn']) : false;
          euvNative.euvHarmonyOnKey(
            this.nativeHandle,
            event.keyCode,
            isDown,
            shift,
            ctrl,
            alt,
            meta,
            false
          );
          if (isDown && !ctrl && !alt && !meta && event.keyText && event.keyText.length === 1) {
            euvNative.euvHarmonyTextInput(this.nativeHandle, event.keyText);
          }
        })
        .onDigitalCrown((event: CrownEvent) => {
          if (this.nativeHandle === 0) return;
          const detents: number = (event.degree || 0) / 15.0;
          if (Math.abs(detents) > 0.001) {
            euvNative.euvHarmonyOnCrown(this.nativeHandle, detents);
          }
        })

      if (this.imeActive) {
        TextInput({ text: this.imeBuffer })
          .width(1)
          .height(1)
          .opacity(0.01)
          .onChange((val: string) => {
            if (val.length > 0 && this.nativeHandle !== 0) {
              euvNative.euvHarmonyTextInput(this.nativeHandle, val);
              this.imeBuffer = '';
            }
          })
      }
    }
    .width('100%')
    .height('100%')
    .backgroundColor('#09090B')
  }
}
EOF

cat > "${OUT_DIR}/entry/src/main/cpp/CMakeLists.txt" <<'EOF'
cmake_minimum_required(VERSION 3.16.0)
project(euv_harmony_host LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(euv_harmony_host SHARED
    napi_init.cpp
)

set(EUV_RUST_CORE "${CMAKE_CURRENT_SOURCE_DIR}/../../libs/${OHOS_ARCH}/libeuv_harmony_core.a")
if(EXISTS "${EUV_RUST_CORE}")
    target_link_libraries(euv_harmony_host PUBLIC
        -Wl,--whole-archive "${EUV_RUST_CORE}" -Wl,--no-whole-archive
    )
endif()

target_link_libraries(euv_harmony_host PUBLIC
    ace_napi.z
    ace_ndk.z
    native_window
    native_vsync
    EGL
    GLESv3
    hilog_ndk.z
)
EOF

cat > "${OUT_DIR}/entry/src/main/cpp/napi_init.cpp" <<'EOF'
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <ace/xcomponent/native_interface_xcomponent.h>
#include <ace/xcomponent/native_xcomponent_key_event.h>
#include <napi/native_api.h>
#include <native_vsync/native_vsync.h>
#include <native_window/external_window.h>

#include <atomic>
#include <cstdint>
#include <cstring>
#include <mutex>
#include <string>

struct EuvHarmonyHost;

extern "C" {
EuvHarmonyHost *euv_harmony_host_create(const char *device_type, uint32_t phys_w, uint32_t phys_h, float density);
void euv_harmony_host_destroy(EuvHarmonyHost *ptr);
void euv_harmony_host_attach_surface(EuvHarmonyHost *ptr, void *native_window, void *xcomponent, uint32_t phys_w, uint32_t phys_h);
void euv_harmony_host_detach_surface(EuvHarmonyHost *ptr);
void euv_harmony_host_lifecycle(EuvHarmonyHost *ptr, int32_t hook_tag, const char *payload);
int32_t euv_harmony_host_back_press(EuvHarmonyHost *ptr);
void euv_harmony_host_resize(EuvHarmonyHost *ptr, uint32_t phys_w, uint32_t phys_h, float density);
void euv_harmony_host_set_avoid_area(EuvHarmonyHost *ptr, float top_vp, float right_vp, float bottom_vp, float left_vp, int32_t immersive);
void euv_harmony_host_config_update(EuvHarmonyHost *ptr, int32_t is_dark, const char *locale, float density, int32_t fold_tag);
void euv_harmony_host_memory_level(EuvHarmonyHost *ptr, int32_t level);
void euv_harmony_host_keyboard_height(EuvHarmonyHost *ptr, float height_vp);
void euv_harmony_host_text_input(EuvHarmonyHost *ptr, const char *text);
void euv_harmony_host_touch(EuvHarmonyHost *ptr, int32_t touch_type, int32_t pointer_id, float phys_x, float phys_y);
void euv_harmony_host_mouse(EuvHarmonyHost *ptr, int32_t action, int32_t button, float phys_x, float phys_y);
void euv_harmony_host_scroll(EuvHarmonyHost *ptr, float dx, float dy);
void euv_harmony_host_key(EuvHarmonyHost *ptr, int32_t key_code, int32_t is_down, int32_t shift, int32_t ctrl, int32_t alt, int32_t meta, int32_t repeat);
void euv_harmony_host_crown(EuvHarmonyHost *ptr, float delta);
void euv_harmony_host_window_mode(EuvHarmonyHost *ptr, int32_t mode_tag);
void euv_harmony_host_network(EuvHarmonyHost *ptr, int32_t status_tag);
void euv_harmony_host_device_motion(
    EuvHarmonyHost *ptr,
    float gx, float gy, float gz,
    float lx, float ly, float lz,
    float wx, float wy, float wz,
    uint64_t timestamp_ns);
int32_t euv_harmony_host_render_rgba(
    EuvHarmonyHost *ptr,
    float dt_sec,
    const uint8_t **out_pixels,
    uint32_t *out_w,
    uint32_t *out_h,
    uint32_t *out_dx,
    uint32_t *out_dy,
    uint32_t *out_dw,
    uint32_t *out_dh);
int32_t euv_harmony_host_step_frame(EuvHarmonyHost *ptr, float dt_sec);
const char *euv_harmony_host_drain_commands_json(EuvHarmonyHost *ptr);
int32_t euv_harmony_host_is_paused(EuvHarmonyHost *ptr);
}

namespace {

struct HarmonyEglState {
    EGLDisplay display = EGL_NO_DISPLAY;
    EGLContext context = EGL_NO_CONTEXT;
    EGLSurface surface = EGL_NO_SURFACE;
    GLuint program = 0;
    GLuint vao = 0;
    GLuint texture = 0;
    uint32_t tex_w = 0;
    uint32_t tex_h = 0;
    bool ready = false;
};

static std::mutex g_host_mutex;
static EuvHarmonyHost *g_active_host = nullptr;
static void *g_active_window = nullptr;
static OH_NativeXComponent *g_active_xcomponent = nullptr;
static OH_NativeVSync *g_vsync = nullptr;
static std::atomic<bool> g_vsync_armed{false};
static int64_t g_last_vsync_ns = 0;
static HarmonyEglState g_egl;

static const char *kBlitVs =
    "#version 300 es\n"
    "out vec2 v_uv;\n"
    "void main() {\n"
    "  vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? -3.0 : 1.0);\n"
    "  v_uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);\n"
    "  gl_Position = vec4(p, 0.0, 1.0);\n"
    "}\n";

static const char *kBlitFs =
    "#version 300 es\n"
    "precision mediump float;\n"
    "in vec2 v_uv;\n"
    "uniform sampler2D u_tex;\n"
    "out vec4 o_color;\n"
    "void main() {\n"
    "  o_color = texture(u_tex, v_uv);\n"
    "}\n";

static GLuint compileShader(GLenum type, const char *src) {
    GLuint shader = glCreateShader(type);
    glShaderSource(shader, 1, &src, nullptr);
    glCompileShader(shader);
    GLint ok = 0;
    glGetShaderiv(shader, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        glDeleteShader(shader);
        return 0;
    }
    return shader;
}

static void destroyEglLocked() {
    if (g_egl.display != EGL_NO_DISPLAY) {
        eglMakeCurrent(g_egl.display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
        if (g_egl.texture) glDeleteTextures(1, &g_egl.texture);
        if (g_egl.vao) glDeleteVertexArrays(1, &g_egl.vao);
        if (g_egl.program) glDeleteProgram(g_egl.program);
        if (g_egl.surface != EGL_NO_SURFACE) eglDestroySurface(g_egl.display, g_egl.surface);
        if (g_egl.context != EGL_NO_CONTEXT) eglDestroyContext(g_egl.display, g_egl.context);
        eglTerminate(g_egl.display);
    }
    g_egl = HarmonyEglState{};
}

static bool initEglLocked(void *native_window) {
    destroyEglLocked();
    if (!native_window) return false;
    EGLDisplay dpy = eglGetDisplay(EGL_DEFAULT_DISPLAY);
    if (dpy == EGL_NO_DISPLAY || !eglInitialize(dpy, nullptr, nullptr)) return false;
    const EGLint cfg_attribs[] = {
        EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
        EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT,
        EGL_RED_SIZE, 8,
        EGL_GREEN_SIZE, 8,
        EGL_BLUE_SIZE, 8,
        EGL_ALPHA_SIZE, 8,
        EGL_NONE
    };
    EGLConfig cfg = nullptr;
    EGLint count = 0;
    if (!eglChooseConfig(dpy, cfg_attribs, &cfg, 1, &count) || count < 1) {
        eglTerminate(dpy);
        return false;
    }
    const EGLint ctx_attribs[] = { EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE };
    EGLContext ctx = eglCreateContext(dpy, cfg, EGL_NO_CONTEXT, ctx_attribs);
    EGLSurface surf = eglCreateWindowSurface(dpy, cfg, reinterpret_cast<EGLNativeWindowType>(native_window), nullptr);
    if (ctx == EGL_NO_CONTEXT || surf == EGL_NO_SURFACE || !eglMakeCurrent(dpy, surf, surf, ctx)) {
        if (surf != EGL_NO_SURFACE) eglDestroySurface(dpy, surf);
        if (ctx != EGL_NO_CONTEXT) eglDestroyContext(dpy, ctx);
        eglTerminate(dpy);
        return false;
    }
    eglSwapInterval(dpy, 1);
    GLuint vs = compileShader(GL_VERTEX_SHADER, kBlitVs);
    GLuint fs = compileShader(GL_FRAGMENT_SHADER, kBlitFs);
    GLuint prog = glCreateProgram();
    glAttachShader(prog, vs);
    glAttachShader(prog, fs);
    glLinkProgram(prog);
    glDeleteShader(vs);
    glDeleteShader(fs);
    GLint linked = 0;
    glGetProgramiv(prog, GL_LINK_STATUS, &linked);
    if (!linked) {
        glDeleteProgram(prog);
        eglMakeCurrent(dpy, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
        eglDestroySurface(dpy, surf);
        eglDestroyContext(dpy, ctx);
        eglTerminate(dpy);
        return false;
    }
    GLuint vao = 0;
    GLuint tex = 0;
    glGenVertexArrays(1, &vao);
    glGenTextures(1, &tex);
    glBindTexture(GL_TEXTURE_2D, tex);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    g_egl.display = dpy;
    g_egl.context = ctx;
    g_egl.surface = surf;
    g_egl.program = prog;
    g_egl.vao = vao;
    g_egl.texture = tex;
    g_egl.ready = true;
    return true;
}

static bool presentEglLocked(const uint8_t *pixels, uint32_t w, uint32_t h, uint32_t dx, uint32_t dy, uint32_t dw, uint32_t dh) {
    if (!g_egl.ready || !pixels || w == 0 || h == 0) return false;
    if (!eglMakeCurrent(g_egl.display, g_egl.surface, g_egl.surface, g_egl.context)) return false;
    glBindTexture(GL_TEXTURE_2D, g_egl.texture);
    glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
    if (g_egl.tex_w != w || g_egl.tex_h != h) {
        glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, static_cast<GLsizei>(w), static_cast<GLsizei>(h), 0, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
        g_egl.tex_w = w;
        g_egl.tex_h = h;
    } else if (dw > 0 && dh > 0 && dx + dw <= w && dy + dh <= h && !(dx == 0 && dy == 0 && dw == w && dh == h)) {
        glPixelStorei(GL_UNPACK_ROW_LENGTH, static_cast<GLint>(w));
        const uint8_t *sub = pixels + (static_cast<size_t>(dy) * static_cast<size_t>(w) + static_cast<size_t>(dx)) * 4u;
        glTexSubImage2D(GL_TEXTURE_2D, 0, static_cast<GLint>(dx), static_cast<GLint>(dy), static_cast<GLsizei>(dw), static_cast<GLsizei>(dh), GL_RGBA, GL_UNSIGNED_BYTE, sub);
        glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
    } else {
        glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
        glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, static_cast<GLsizei>(w), static_cast<GLsizei>(h), GL_RGBA, GL_UNSIGNED_BYTE, pixels);
    }
    glViewport(0, 0, static_cast<GLsizei>(w), static_cast<GLsizei>(h));
    glUseProgram(g_egl.program);
    glBindVertexArray(g_egl.vao);
    glActiveTexture(GL_TEXTURE0);
    glBindTexture(GL_TEXTURE_2D, g_egl.texture);
    glDrawArrays(GL_TRIANGLES, 0, 3);
    return eglSwapBuffers(g_egl.display, g_egl.surface) == EGL_TRUE;
}

static void onVsyncCallback(long long timestamp_ns, void *data);

static void armVsyncLocked() {
    if (!g_vsync || g_vsync_armed.load() || !g_active_host || !g_active_window) return;
    if (euv_harmony_host_is_paused(g_active_host) != 0) return;
    g_vsync_armed.store(true);
    OH_NativeVSync_RequestFrame(g_vsync, onVsyncCallback, nullptr);
}

static void onVsyncCallback(long long timestamp_ns, void * /*data*/) {
    std::lock_guard<std::mutex> lock(g_host_mutex);
    g_vsync_armed.store(false);
    if (!g_active_host || !g_active_window || euv_harmony_host_is_paused(g_active_host) != 0) {
        return;
    }
    float dt = 1.0f / 60.0f;
    if (g_last_vsync_ns > 0 && timestamp_ns > g_last_vsync_ns) {
        dt = static_cast<float>(timestamp_ns - g_last_vsync_ns) / 1.0e9f;
        if (dt < 0.002f) dt = 0.002f;
        if (dt > 0.05f) dt = 0.05f;
    }
    g_last_vsync_ns = timestamp_ns;
    if (g_egl.ready) {
        const uint8_t *px = nullptr;
        uint32_t w = 0, h = 0, dx = 0, dy = 0, dw = 0, dh = 0;
        int32_t rendered = euv_harmony_host_render_rgba(g_active_host, dt, &px, &w, &h, &dx, &dy, &dw, &dh);
        if (rendered > 0 && px != nullptr) {
            presentEglLocked(px, w, h, dx, dy, dw, dh);
        }
    } else {
        euv_harmony_host_step_frame(g_active_host, dt);
    }
    armVsyncLocked();
}

static void onSurfaceCreatedCB(OH_NativeXComponent *component, void *window) {
    std::lock_guard<std::mutex> lock(g_host_mutex);
    g_active_xcomponent = component;
    g_active_window = window;
    uint64_t w = 0, h = 0;
    OH_NativeXComponent_GetXComponentSize(component, window, &w, &h);
    initEglLocked(window);
    if (g_active_host) {
        euv_harmony_host_attach_surface(g_active_host, window, component, static_cast<uint32_t>(w), static_cast<uint32_t>(h));
    }
    if (!g_vsync) {
        const char *name = "euv_harmony_vsync";
        g_vsync = OH_NativeVSync_Create(name, static_cast<unsigned int>(std::strlen(name)));
    }
    armVsyncLocked();
}

static void onSurfaceChangedCB(OH_NativeXComponent *component, void *window) {
    std::lock_guard<std::mutex> lock(g_host_mutex);
    g_active_window = window;
    uint64_t w = 0, h = 0;
    OH_NativeXComponent_GetXComponentSize(component, window, &w, &h);
    if (g_active_host) {
        euv_harmony_host_attach_surface(g_active_host, window, component, static_cast<uint32_t>(w), static_cast<uint32_t>(h));
    }
    armVsyncLocked();
}

static void onSurfaceDestroyedCB(OH_NativeXComponent * /*component*/, void * /*window*/) {
    std::lock_guard<std::mutex> lock(g_host_mutex);
    g_active_window = nullptr;
    destroyEglLocked();
    if (g_active_host) {
        euv_harmony_host_detach_surface(g_active_host);
    }
}

static void dispatchTouchEventCB(OH_NativeXComponent *component, void *window) {
    OH_NativeXComponent_TouchEvent ev{};
    if (OH_NativeXComponent_GetTouchEvent(component, window, &ev) != OH_NATIVEXCOMPONENT_RESULT_SUCCESS) {
        return;
    }
    std::lock_guard<std::mutex> lock(g_host_mutex);
    if (!g_active_host) return;
    if (ev.numPoints > 0) {
        uint32_t count = ev.numPoints < OH_MAX_TOUCH_POINTS_NUMBER ? ev.numPoints : OH_MAX_TOUCH_POINTS_NUMBER;
        for (uint32_t i = 0; i < count; ++i) {
            const auto &pt = ev.touchPoints[i];
            euv_harmony_host_touch(g_active_host, static_cast<int32_t>(pt.type), pt.id, pt.x, pt.y);
        }
    } else {
        euv_harmony_host_touch(g_active_host, static_cast<int32_t>(ev.type), ev.id, ev.x, ev.y);
    }
    armVsyncLocked();
}

static void dispatchMouseEventCB(OH_NativeXComponent *component, void *window) {
    OH_NativeXComponent_MouseEvent ev{};
    if (OH_NativeXComponent_GetMouseEvent(component, window, &ev) != OH_NATIVEXCOMPONENT_RESULT_SUCCESS) {
        return;
    }
    std::lock_guard<std::mutex> lock(g_host_mutex);
    if (!g_active_host) return;
    euv_harmony_host_mouse(g_active_host, static_cast<int32_t>(ev.action), static_cast<int32_t>(ev.button), ev.x, ev.y);
    armVsyncLocked();
}

static void dispatchHoverEventCB(OH_NativeXComponent * /*component*/, bool /*isHover*/) {}

static void dispatchKeyEventCB(OH_NativeXComponent *component, void * /*window*/) {
    OH_NativeXComponent_KeyEvent *keyEvent = nullptr;
    if (OH_NativeXComponent_GetKeyEvent(component, &keyEvent) != OH_NATIVEXCOMPONENT_RESULT_SUCCESS || !keyEvent) {
        return;
    }
    OH_NativeXComponent_KeyAction action = OH_NATIVEXCOMPONENT_KEY_ACTION_UNKNOWN;
    OH_NativeXComponent_KeyCode code = KEY_UNKNOWN;
    OH_NativeXComponent_GetKeyEventAction(keyEvent, &action);
    OH_NativeXComponent_GetKeyEventCode(keyEvent, &code);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    if (!g_active_host) return;
    bool is_down = (action == OH_NATIVEXCOMPONENT_KEY_ACTION_DOWN);
    euv_harmony_host_key(g_active_host, static_cast<int32_t>(code), is_down ? 1 : 0, 0, 0, 0, 0, 0);
    armVsyncLocked();
}

static OH_NativeXComponent_Callback g_xc_callbacks = {
    onSurfaceCreatedCB,
    onSurfaceChangedCB,
    onSurfaceDestroyedCB,
    dispatchTouchEventCB
};

static OH_NativeXComponent_MouseEvent_Callback g_mouse_callbacks = {
    dispatchMouseEventCB,
    dispatchHoverEventCB
};

static std::string getNapiString(napi_env env, napi_value val) {
    size_t len = 0;
    if (napi_get_value_string_utf8(env, val, nullptr, 0, &len) != napi_ok || len == 0) {
        return {};
    }
    std::string out(len, '\0');
    napi_get_value_string_utf8(env, val, out.data(), len + 1, &len);
    return out;
}

static EuvHarmonyHost *getHostFromArg(napi_env env, napi_value val) {
    int64_t raw = 0;
    if (napi_get_value_int64(env, val, &raw) != napi_ok || raw == 0) return nullptr;
    return reinterpret_cast<EuvHarmonyHost *>(static_cast<uintptr_t>(raw));
}

static napi_value napiCreate(napi_env env, napi_callback_info info) {
    size_t argc = 4;
    napi_value argv[4];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::string dev = argc >= 1 ? getNapiString(env, argv[0]) : "phone";
    uint32_t w = 1080, h = 2340;
    double d = 3.0;
    if (argc >= 2) napi_get_value_uint32(env, argv[1], &w);
    if (argc >= 3) napi_get_value_uint32(env, argv[2], &h);
    if (argc >= 4) napi_get_value_double(env, argv[3], &d);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = euv_harmony_host_create(dev.c_str(), w, h, static_cast<float>(d));
    g_active_host = host;
    if (host && g_active_window && g_active_xcomponent) {
        uint64_t sw = w, sh = h;
        OH_NativeXComponent_GetXComponentSize(g_active_xcomponent, g_active_window, &sw, &sh);
        euv_harmony_host_attach_surface(host, g_active_window, g_active_xcomponent, static_cast<uint32_t>(sw), static_cast<uint32_t>(sh));
        armVsyncLocked();
    }
    napi_value res = nullptr;
    napi_create_int64(env, static_cast<int64_t>(reinterpret_cast<uintptr_t>(host)), &res);
    return res;
}

static napi_value napiDestroy(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    if (host == g_active_host) g_active_host = nullptr;
    if (g_vsync) {
        OH_NativeVSync_Destroy(g_vsync);
        g_vsync = nullptr;
    }
    destroyEglLocked();
    euv_harmony_host_destroy(host);
    return nullptr;
}

static napi_value napiOnLifecycle(napi_env env, napi_callback_info info) {
    size_t argc = 3;
    napi_value argv[3];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    std::string hook = argc >= 2 ? getNapiString(env, argv[1]) : "";
    std::string payload = argc >= 3 ? getNapiString(env, argv[2]) : "";
    int32_t tag = 0;
    if (hook == "onCreate") tag = 1;
    else if (hook == "onForeground") tag = 2;
    else if (hook == "onWindowActive") tag = 3;
    else if (hook == "onWindowInactive") tag = 4;
    else if (hook == "onBackground") tag = 5;
    else if (hook == "onWindowStageDestroy") tag = 6;
    else if (hook == "onDestroy") tag = 7;
    else if (hook == "onBackPress") tag = 8;
    else if (hook == "onNewWant") tag = 9;
    if (host && tag != 0) {
        euv_harmony_host_lifecycle(host, tag, payload.c_str());
        if (tag == 2 || tag == 3) armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiSetAvoidArea(napi_env env, napi_callback_info info) {
    size_t argc = 6;
    napi_value argv[6];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    double top = 0, right = 0, bottom = 0, left = 0;
    bool imm = false;
    if (argc >= 2) napi_get_value_double(env, argv[1], &top);
    if (argc >= 3) napi_get_value_double(env, argv[2], &right);
    if (argc >= 4) napi_get_value_double(env, argv[3], &bottom);
    if (argc >= 5) napi_get_value_double(env, argv[4], &left);
    if (argc >= 6) napi_get_value_bool(env, argv[5], &imm);
    if (host) {
        euv_harmony_host_set_avoid_area(host, static_cast<float>(top), static_cast<float>(right), static_cast<float>(bottom), static_cast<float>(left), imm ? 1 : 0);
    }
    return nullptr;
}

static napi_value napiResize(napi_env env, napi_callback_info info) {
    size_t argc = 4;
    napi_value argv[4];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    uint32_t w = 1, h = 1;
    double d = 2.0;
    if (argc >= 2) napi_get_value_uint32(env, argv[1], &w);
    if (argc >= 3) napi_get_value_uint32(env, argv[2], &h);
    if (argc >= 4) napi_get_value_double(env, argv[3], &d);
    if (host) {
        euv_harmony_host_resize(host, w, h, static_cast<float>(d));
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiOnMemoryLevel(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    int32_t lvl = 0;
    if (argc >= 2) napi_get_value_int32(env, argv[1], &lvl);
    if (host) euv_harmony_host_memory_level(host, lvl);
    return nullptr;
}

static napi_value napiOnConfigUpdate(napi_env env, napi_callback_info info) {
    size_t argc = 5;
    napi_value argv[5];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    bool is_dark = false;
    std::string locale = argc >= 3 ? getNapiString(env, argv[2]) : "en-US";
    double d = 2.0;
    int32_t fold = 0;
    if (argc >= 2) napi_get_value_bool(env, argv[1], &is_dark);
    if (argc >= 4) napi_get_value_double(env, argv[3], &d);
    if (argc >= 5) napi_get_value_int32(env, argv[4], &fold);
    if (host) {
        euv_harmony_host_config_update(host, is_dark ? 1 : 0, locale.c_str(), static_cast<float>(d), fold);
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiOnKeyboardHeight(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    double h = 0.0;
    if (argc >= 2) napi_get_value_double(env, argv[1], &h);
    if (host) euv_harmony_host_keyboard_height(host, static_cast<float>(h));
    return nullptr;
}

static napi_value napiTextInput(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    std::string text = argc >= 2 ? getNapiString(env, argv[1]) : "";
    if (host && !text.empty()) {
        euv_harmony_host_text_input(host, text.c_str());
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiBackPress(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    bool handled = host ? (euv_harmony_host_back_press(host) != 0) : false;
    napi_value res = nullptr;
    napi_get_boolean(env, handled, &res);
    return res;
}

static napi_value napiOnDeviceMotion(napi_env env, napi_callback_info info) {
    size_t argc = 11;
    napi_value argv[11];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    double v[9] = {0};
    int64_t ts = 0;
    for (size_t i = 0; i < 9 && (i + 1) < argc; ++i) napi_get_value_double(env, argv[i + 1], &v[i]);
    if (argc >= 11) napi_get_value_int64(env, argv[10], &ts);
    if (host) {
        euv_harmony_host_device_motion(
            host,
            static_cast<float>(v[0]), static_cast<float>(v[1]), static_cast<float>(v[2]),
            static_cast<float>(v[3]), static_cast<float>(v[4]), static_cast<float>(v[5]),
            static_cast<float>(v[6]), static_cast<float>(v[7]), static_cast<float>(v[8]),
            static_cast<uint64_t>(ts > 0 ? ts : 0));
    }
    return nullptr;
}

static napi_value napiOnMouse(napi_env env, napi_callback_info info) {
    size_t argc = 5;
    napi_value argv[5];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    int32_t action = 3, button = 0;
    double x = 0.0, y = 0.0;
    if (argc >= 2) napi_get_value_int32(env, argv[1], &action);
    if (argc >= 3) napi_get_value_int32(env, argv[2], &button);
    if (argc >= 4) napi_get_value_double(env, argv[3], &x);
    if (argc >= 5) napi_get_value_double(env, argv[4], &y);
    if (host) {
        euv_harmony_host_mouse(host, action, button, static_cast<float>(x), static_cast<float>(y));
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiOnScroll(napi_env env, napi_callback_info info) {
    size_t argc = 3;
    napi_value argv[3];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    double dx = 0.0, dy = 0.0;
    if (argc >= 2) napi_get_value_double(env, argv[1], &dx);
    if (argc >= 3) napi_get_value_double(env, argv[2], &dy);
    if (host) {
        euv_harmony_host_scroll(host, static_cast<float>(dx), static_cast<float>(dy));
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiOnKey(napi_env env, napi_callback_info info) {
    size_t argc = 8;
    napi_value argv[8];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    int32_t code = 0;
    bool down = false, sh = false, ct = false, al = false, mt = false, rp = false;
    if (argc >= 2) napi_get_value_int32(env, argv[1], &code);
    if (argc >= 3) napi_get_value_bool(env, argv[2], &down);
    if (argc >= 4) napi_get_value_bool(env, argv[3], &sh);
    if (argc >= 5) napi_get_value_bool(env, argv[4], &ct);
    if (argc >= 6) napi_get_value_bool(env, argv[5], &al);
    if (argc >= 7) napi_get_value_bool(env, argv[6], &mt);
    if (argc >= 8) napi_get_value_bool(env, argv[7], &rp);
    if (host) {
        euv_harmony_host_key(host, code, down ? 1 : 0, sh ? 1 : 0, ct ? 1 : 0, al ? 1 : 0, mt ? 1 : 0, rp ? 1 : 0);
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiOnCrown(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    double delta = 0.0;
    if (argc >= 2) napi_get_value_double(env, argv[1], &delta);
    if (host) {
        euv_harmony_host_crown(host, static_cast<float>(delta));
        armVsyncLocked();
    }
    return nullptr;
}

static napi_value napiOnWindowMode(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    int32_t mode = 0;
    if (argc >= 2) napi_get_value_int32(env, argv[1], &mode);
    if (host) euv_harmony_host_window_mode(host, mode);
    return nullptr;
}

static napi_value napiOnNetwork(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    int32_t st = 1;
    if (argc >= 2) napi_get_value_int32(env, argv[1], &st);
    if (host) euv_harmony_host_network(host, st);
    return nullptr;
}

static napi_value napiDrainHostCommands(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    const char *json = host ? euv_harmony_host_drain_commands_json(host) : "[]";
    napi_value res = nullptr;
    napi_create_string_utf8(env, json ? json : "[]", NAPI_AUTO_LENGTH, &res);
    return res;
}

static napi_value napiStepFrame(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2];
    napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
    std::lock_guard<std::mutex> lock(g_host_mutex);
    EuvHarmonyHost *host = argc >= 1 ? getHostFromArg(env, argv[0]) : nullptr;
    double dt = 1.0 / 60.0;
    if (argc >= 2) napi_get_value_double(env, argv[1], &dt);
    int32_t rc = 0;
    if (host) {
        if (g_egl.ready) {
            const uint8_t *px = nullptr;
            uint32_t w = 0, h = 0, dx = 0, dy = 0, dw = 0, dh = 0;
            rc = euv_harmony_host_render_rgba(host, static_cast<float>(dt), &px, &w, &h, &dx, &dy, &dw, &dh);
            if (rc > 0 && px != nullptr) presentEglLocked(px, w, h, dx, dy, dw, dh);
        } else {
            rc = euv_harmony_host_step_frame(host, static_cast<float>(dt));
        }
    }
    napi_value res = nullptr;
    napi_create_int32(env, rc, &res);
    return res;
}

static napi_value Init(napi_env env, napi_value exports) {
    napi_property_descriptor desc[] = {
        { "euvHarmonyCreate", nullptr, napiCreate, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyDestroy", nullptr, napiDestroy, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnLifecycle", nullptr, napiOnLifecycle, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonySetAvoidArea", nullptr, napiSetAvoidArea, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyResize", nullptr, napiResize, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnMemoryLevel", nullptr, napiOnMemoryLevel, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnConfigUpdate", nullptr, napiOnConfigUpdate, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnKeyboardHeight", nullptr, napiOnKeyboardHeight, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyTextInput", nullptr, napiTextInput, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyBackPress", nullptr, napiBackPress, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnDeviceMotion", nullptr, napiOnDeviceMotion, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnMouse", nullptr, napiOnMouse, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnScroll", nullptr, napiOnScroll, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnKey", nullptr, napiOnKey, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnCrown", nullptr, napiOnCrown, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnWindowMode", nullptr, napiOnWindowMode, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyOnNetwork", nullptr, napiOnNetwork, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyDrainHostCommands", nullptr, napiDrainHostCommands, nullptr, nullptr, nullptr, napi_default, nullptr },
        { "euvHarmonyStepFrame", nullptr, napiStepFrame, nullptr, nullptr, nullptr, napi_default, nullptr },
    };
    napi_define_properties(env, exports, sizeof(desc) / sizeof(desc[0]), desc);

    napi_value xc_val = nullptr;
    if (napi_get_named_property(env, exports, OH_NATIVE_XCOMPONENT_OBJ, &xc_val) == napi_ok && xc_val != nullptr) {
        OH_NativeXComponent *xc = nullptr;
        if (napi_unwrap(env, xc_val, reinterpret_cast<void **>(&xc)) == napi_ok && xc != nullptr) {
            OH_NativeXComponent_RegisterCallback(xc, &g_xc_callbacks);
            OH_NativeXComponent_RegisterMouseEventCallback(xc, &g_mouse_callbacks);
            OH_NativeXComponent_RegisterKeyEventCallback(xc, dispatchKeyEventCB);
        }
    }
    return exports;
}

static napi_module g_euv_harmony_module = {
    1,
    0,
    nullptr,
    Init,
    "euv_harmony_host",
    nullptr,
    { nullptr },
};

} // namespace

extern "C" __attribute__((constructor)) void RegisterEuvHarmonyHostModule(void) {
    napi_module_register(&g_euv_harmony_module);
}
EOF

cat > "${BUILD_DIR}/rust/Cargo.toml" <<EOF
[workspace]

[package]
name = "euv-harmony-core"
version = "0.49.4"
edition = "2024"

[lib]
crate-type = ["staticlib"]

[dependencies]
euv = { path = "${REPO_ROOT}" }
euv-example = { path = "${REPO_ROOT}/example" }

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
panic = "abort"
EOF

cat > "${BUILD_DIR}/rust/src/host_config.rs" <<EOF
use euv::HarmonyDeviceType;

pub const HOST_HARMONY_DEVICE: HarmonyDeviceType = ${HARMONY_DEVICE_EXPR};
EOF

cat > "${BUILD_DIR}/rust/src/lib.rs" <<'EOF'
mod host_config;

use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::{Mutex, OnceLock};
use euv::{
    App, DamageRegion, DeviceMotionSample, HarmonyAvoidArea, HarmonyDeviceType, HarmonyFoldState,
    HarmonyHostCommand, HarmonyLifecycleHook, HarmonyPlatform, HarmonyWindowMode, Modifiers,
    NativeSystemFont, NetworkStatus, PlatformBackend, PlatformKind, RenderMode, SystemEvent,
    ThemeMode, WindowConfig, WindowEvent, WindowId, harmony_cursor_to_pointer_style,
    register_native_action_bridge, reset_reactive_runtime,
};
use euv_example::{ShowcaseState, create_showcase_app_for_platform};

static HARMONY_ACTIONS: OnceLock<Mutex<Vec<(String, String, String)>>> = OnceLock::new();

fn harmony_native_action_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
    let queue: &Mutex<Vec<(String, String, String)>> =
        HARMONY_ACTIONS.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut guard) = queue.lock() {
        guard.push((kind.to_string(), arg1.to_string(), arg2.to_string()));
        return true;
    }
    false
}

pub struct EuvHarmonyHost {
    app: App,
    _state: ShowcaseState,
    platform: HarmonyPlatform,
    wid: WindowId,
    native_window: usize,
    last_commands_cstr: CString,
}

fn cstr_or_empty(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn escape_json(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len() + 4);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn drain_platform_events(host: &mut EuvHarmonyHost) {
    let events: Vec<WindowEvent> = host.platform.poll_events();
    for ev in events {
        host.app.dispatch_window_event(ev);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn euv_harmony_host_create(
    device_type: *const c_char,
    phys_width: u32,
    phys_height: u32,
    density: f32,
) -> *mut EuvHarmonyHost {
    register_native_action_bridge(harmony_native_action_bridge);
    reset_reactive_runtime();
    let requested: String = cstr_or_empty(device_type);
    let device: HarmonyDeviceType =
        HarmonyDeviceType::from_str_id(&requested).unwrap_or(host_config::HOST_HARMONY_DEVICE);
    let mut platform: HarmonyPlatform = HarmonyPlatform::for_device_type(device);
    let d: f32 = density.clamp(0.75, 4.5);
    let lw: u32 = ((phys_width.max(1) as f32) / d).round().max(1.0) as u32;
    let lh: u32 = ((phys_height.max(1) as f32) / d).round().max(1.0) as u32;
    let mut cfg: WindowConfig = WindowConfig::default();
    cfg.set_size(lw, lh);
    let Ok(win_state) = platform.create_window(&cfg) else {
        return std::ptr::null_mut();
    };
    let wid: WindowId = win_state.get_id();
    let Ok((mut app, state)) =
        create_showcase_app_for_platform(PlatformKind::HarmonyOs, RenderMode::Software)
    else {
        return std::ptr::null_mut();
    };
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    app.set_exact_physical_viewport(phys_width.max(1), phys_height.max(1), d);
    let boxed: Box<EuvHarmonyHost> = Box::new(EuvHarmonyHost {
        app,
        _state: state,
        platform,
        wid,
        native_window: 0,
        last_commands_cstr: CString::new("[]").unwrap_or_default(),
    });
    Box::into_raw(boxed)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_destroy(ptr: *mut EuvHarmonyHost) {
    if ptr.is_null() {
        return;
    }
    let mut host: Box<EuvHarmonyHost> = unsafe { Box::from_raw(ptr) };
    let _ = host.platform.handle_lifecycle_hook(HarmonyLifecycleHook::OnDestroy);
    drain_platform_events(&mut host);
    drop(host);
    reset_reactive_runtime();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_attach_surface(
    ptr: *mut EuvHarmonyHost,
    native_window: *mut c_void,
    xcomponent: *mut c_void,
    phys_width: u32,
    phys_height: u32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    host.native_window = native_window as usize;
    host.platform.attach_xcomponent(
        native_window as usize,
        xcomponent as usize,
        phys_width.max(1),
        phys_height.max(1),
    );
    let d: f32 = host.platform.get_profile().get_density().clamp(0.75, 4.5);
    if phys_width > 0 && phys_height > 0 {
        host.app.set_exact_physical_viewport(phys_width, phys_height, d);
    }
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_detach_surface(ptr: *mut EuvHarmonyHost) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    host.native_window = 0;
    host.platform.detach_xcomponent();
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_lifecycle(
    ptr: *mut EuvHarmonyHost,
    hook_tag: i32,
    payload: *const c_char,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let text: String = cstr_or_empty(payload);
    let hook: HarmonyLifecycleHook = match hook_tag {
        1 => HarmonyLifecycleHook::OnCreate {
            want_uri: if text.is_empty() { None } else { Some(text) },
        },
        2 => HarmonyLifecycleHook::OnForeground,
        3 => HarmonyLifecycleHook::OnWindowActive,
        4 => HarmonyLifecycleHook::OnWindowInactive,
        5 => HarmonyLifecycleHook::OnBackground,
        6 => HarmonyLifecycleHook::OnWindowStageDestroy,
        7 => HarmonyLifecycleHook::OnDestroy,
        8 => HarmonyLifecycleHook::OnBackPress,
        9 => HarmonyLifecycleHook::OnNewWant(text),
        _ => return,
    };
    let cancel_pointers: bool = matches!(hook_tag, 4 | 5 | 6);
    let _ = host.platform.handle_lifecycle_hook(hook);
    if cancel_pointers {
        host.app
            .dispatch_window_event(WindowEvent::PointerCancel(host.wid, 0));
    }
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_back_press(ptr: *mut EuvHarmonyHost) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let _ = host
        .platform
        .handle_lifecycle_hook(HarmonyLifecycleHook::OnBackPress);
    drain_platform_events(host);
    if host.app.get_running() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_resize(
    ptr: *mut EuvHarmonyHost,
    phys_width: u32,
    phys_height: u32,
    density: f32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let d: f32 = density.clamp(0.75, 4.5);
    host.platform.get_mut_profile().set_density(d);
    host.app
        .set_exact_physical_viewport(phys_width.max(1), phys_height.max(1), d);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_set_avoid_area(
    ptr: *mut EuvHarmonyHost,
    top_vp: f32,
    right_vp: f32,
    bottom_vp: f32,
    left_vp: f32,
    _immersive: i32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let scale: f32 = host.platform.get_profile().get_density().max(0.75);
    let avoid: HarmonyAvoidArea = HarmonyAvoidArea::new(
        (top_vp.max(0.0) * scale).round() as u32,
        (right_vp.max(0.0) * scale).round() as u32,
        (bottom_vp.max(0.0) * scale).round() as u32,
        (left_vp.max(0.0) * scale).round() as u32,
        0,
    );
    host.platform.update_avoid_area(avoid);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_config_update(
    ptr: *mut EuvHarmonyHost,
    is_dark: i32,
    locale: *const c_char,
    density: f32,
    fold_tag: i32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let theme: ThemeMode = if is_dark != 0 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let fold_state: Option<HarmonyFoldState> = match fold_tag {
        1 => Some(HarmonyFoldState::Expanded),
        2 => Some(HarmonyFoldState::Folded),
        3 => Some(HarmonyFoldState::HalfFolded),
        _ => None,
    };
    let _ = host
        .platform
        .handle_lifecycle_hook(HarmonyLifecycleHook::OnConfigurationUpdate {
            theme,
            locale: cstr_or_empty(locale),
            density,
            fold_state,
        });
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_memory_level(ptr: *mut EuvHarmonyHost, level: i32) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let _ = host
        .platform
        .handle_lifecycle_hook(HarmonyLifecycleHook::OnMemoryLevel(level));
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_keyboard_height(ptr: *mut EuvHarmonyHost, height_vp: f32) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let h: f32 = height_vp.max(0.0);
    host.app
        .dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: h > 0.0,
            height: h,
        });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_text_input(ptr: *mut EuvHarmonyHost, text: *const c_char) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let s: String = cstr_or_empty(text);
    host.platform.handle_ime_commit(s);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_touch(
    ptr: *mut EuvHarmonyHost,
    touch_type: i32,
    pointer_id: i32,
    phys_x: f32,
    phys_y: f32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let _ = host
        .platform
        .handle_touch_event(touch_type, pointer_id, phys_x, phys_y);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_mouse(
    ptr: *mut EuvHarmonyHost,
    action: i32,
    button: i32,
    phys_x: f32,
    phys_y: f32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let _ = host
        .platform
        .handle_mouse_event(action, button, phys_x, phys_y);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_scroll(ptr: *mut EuvHarmonyHost, dx: f32, dy: f32) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let _ = host.platform.handle_scroll_event(dx, dy);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_key(
    ptr: *mut EuvHarmonyHost,
    key_code: i32,
    is_down: i32,
    shift: i32,
    ctrl: i32,
    alt: i32,
    meta: i32,
    repeat: i32,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let mut mods: Modifiers = Modifiers::default();
    mods.set_shift(shift != 0);
    mods.set_ctrl(ctrl != 0);
    mods.set_alt(alt != 0);
    mods.set_meta(meta != 0);
    let _ = host
        .platform
        .handle_key_event_with_modifiers(key_code, is_down != 0, mods, repeat != 0);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_crown(ptr: *mut EuvHarmonyHost, delta: f32) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let _ = host.platform.handle_crown_event(delta);
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_window_mode(ptr: *mut EuvHarmonyHost, mode_tag: i32) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let mode: HarmonyWindowMode = match mode_tag {
        0 => HarmonyWindowMode::Fullscreen,
        1 => HarmonyWindowMode::Floating,
        2 => HarmonyWindowMode::Maximized,
        3 => HarmonyWindowMode::Minimized,
        4 => HarmonyWindowMode::SplitPrimary,
        5 => HarmonyWindowMode::SplitSecondary,
        _ => HarmonyWindowMode::Floating,
    };
    let _ = host
        .platform
        .handle_lifecycle_hook(HarmonyLifecycleHook::OnWindowModeChanged(mode));
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_network(ptr: *mut EuvHarmonyHost, status_tag: i32) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let status: NetworkStatus = match status_tag {
        0 => NetworkStatus::Offline,
        2 => NetworkStatus::Cellular,
        _ => NetworkStatus::Wifi,
    };
    let _ = host
        .platform
        .handle_lifecycle_hook(HarmonyLifecycleHook::OnNetworkStatusChanged(status));
    drain_platform_events(host);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_device_motion(
    ptr: *mut EuvHarmonyHost,
    gx: f32,
    gy: f32,
    gz: f32,
    lx: f32,
    ly: f32,
    lz: f32,
    wx: f32,
    wy: f32,
    wz: f32,
    timestamp_ns: u64,
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let roll: f32 = gx.atan2(gy);
    let pitch: f32 = (-gz).atan2(gx.hypot(gy));
    let sample: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [gx, gy, gz],
        [lx, ly, lz],
        [wx, wy, wz],
        [pitch, roll, 0.0],
        timestamp_ns,
        true,
    );
    host.app
        .dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_is_paused(ptr: *mut EuvHarmonyHost) -> i32 {
    if ptr.is_null() {
        return 1;
    }
    let host: &EuvHarmonyHost = unsafe { &*ptr };
    if host.platform.is_frame_pump_paused() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_render_rgba(
    ptr: *mut EuvHarmonyHost,
    dt_sec: f32,
    out_pixels: *mut *const u8,
    out_w: *mut u32,
    out_h: *mut u32,
    out_dx: *mut u32,
    out_dy: *mut u32,
    out_dw: *mut u32,
    out_dh: *mut u32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    if host.platform.is_frame_pump_paused() {
        return 0;
    }
    drain_platform_events(host);
    let Ok(stats) = host.app.step_game_frame(dt_sec.clamp(1.0 / 480.0, 0.05)) else {
        return 0;
    };
    if stats.get_pixels_shaded() == 0 {
        return 0;
    }
    let Some(fb) = host.app.get_renderer().framebuffer() else {
        return 0;
    };
    let w: u32 = fb.get_width();
    let h: u32 = fb.get_height();
    let damage: DamageRegion = host.app.last_frame_damage();
    let (dx, dy, dw, dh): (u32, u32, u32, u32) = if damage.get_full_damage() {
        (0, 0, w, h)
    } else if let Some(r) = damage.bounds_rect() {
        let rx: u32 = (r.get_x().floor().max(0.0) as u32).min(w);
        let ry: u32 = (r.get_y().floor().max(0.0) as u32).min(h);
        let rw: u32 = (r.get_width().ceil().max(1.0) as u32).min(w.saturating_sub(rx));
        let rh: u32 = (r.get_height().ceil().max(1.0) as u32).min(h.saturating_sub(ry));
        (rx, ry, rw, rh)
    } else {
        (0, 0, w, h)
    };
    unsafe {
        if !out_pixels.is_null() {
            *out_pixels = fb.get_pixels().as_ptr();
        }
        if !out_w.is_null() { *out_w = w; }
        if !out_h.is_null() { *out_h = h; }
        if !out_dx.is_null() { *out_dx = dx; }
        if !out_dy.is_null() { *out_dy = dy; }
        if !out_dw.is_null() { *out_dw = dw; }
        if !out_dh.is_null() { *out_dh = dh; }
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_step_frame(
    ptr: *mut EuvHarmonyHost,
    dt_sec: f32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    if host.platform.is_frame_pump_paused() {
        return 0;
    }
    drain_platform_events(host);
    let Ok(stats) = host.app.step_game_frame(dt_sec.clamp(1.0 / 480.0, 0.05)) else {
        return 0;
    };
    if stats.get_pixels_shaded() == 0 || host.native_window == 0 {
        return 0;
    }
    let damage: DamageRegion = host.app.last_frame_damage();
    if let Some(fb) = host.app.get_renderer().framebuffer() {
        match host.platform.present_framebuffer_region(host.wid, fb, damage) {
            Ok(()) => return 1,
            Err(_) => return -1,
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_harmony_host_drain_commands_json(
    ptr: *mut EuvHarmonyHost,
) -> *const c_char {
    if ptr.is_null() {
        return c"[]".as_ptr();
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    let mut items: Vec<String> = Vec::new();
    for cmd in host.platform.drain_host_commands() {
        let (kind, a1, a2): (&str, String, String) = match cmd {
            HarmonyHostCommand::SetWindowTitle(t) => ("harmony_window_title", t, String::new()),
            HarmonyHostCommand::SetWindowMode(m) => {
                let label: &str = match m {
                    HarmonyWindowMode::Fullscreen => "fullscreen",
                    HarmonyWindowMode::Maximized => "maximize",
                    HarmonyWindowMode::Minimized => "minimize",
                    _ => "floating",
                };
                ("harmony_window_mode", label.to_string(), String::new())
            }
            HarmonyHostCommand::SetDecorations(on) => {
                ("harmony_decorations", if on { "on" } else { "off" }.to_string(), String::new())
            }
            HarmonyHostCommand::SetAlwaysOnTop(on) => {
                ("harmony_always_on_top", if on { "on" } else { "off" }.to_string(), String::new())
            }
            HarmonyHostCommand::SetCursor(c) => (
                "harmony_cursor",
                harmony_cursor_to_pointer_style(c).to_string(),
                String::new(),
            ),
            HarmonyHostCommand::SetIme { enabled, .. } => (
                "ime",
                if enabled { "show" } else { "hide" }.to_string(),
                String::new(),
            ),
            HarmonyHostCommand::SetClipboard(txt) => ("clipboard", String::new(), txt),
            HarmonyHostCommand::VibrateShort => ("haptic", "short".to_string(), String::new()),
            HarmonyHostCommand::SetWindowSize { width, height } => (
                "harmony_window_size",
                width.to_string(),
                height.to_string(),
            ),
            HarmonyHostCommand::CloseWindow(id) => (
                "harmony_window_close",
                id.get_value().to_string(),
                String::new(),
            ),
        };
        items.push(format!(
            "{{\"kind\":\"{}\",\"arg1\":\"{}\",\"arg2\":\"{}\"}}",
            escape_json(kind),
            escape_json(&a1),
            escape_json(&a2)
        ));
    }
    if let Some(q) = HARMONY_ACTIONS.get()
        && let Ok(mut guard) = q.lock()
    {
        for (k, a1, a2) in guard.drain(..) {
            items.push(format!(
                "{{\"kind\":\"{}\",\"arg1\":\"{}\",\"arg2\":\"{}\"}}",
                escape_json(&k),
                escape_json(&a1),
                escape_json(&a2)
            ));
        }
    }
    let json: String = format!("[{}]", items.join(","));
    host.last_commands_cstr = CString::new(json).unwrap_or_else(|_| CString::new("[]").unwrap());
    host.last_commands_cstr.as_ptr()
}
EOF

cp "${BUILD_DIR}/rust/Cargo.toml" "${OUT_DIR}/entry/src/main/cpp/Cargo.toml"
cp "${BUILD_DIR}/rust/src/host_config.rs" "${OUT_DIR}/entry/src/main/cpp/host_config.rs"
cp "${BUILD_DIR}/rust/src/lib.rs" "${OUT_DIR}/entry/src/main/cpp/lib.rs"

if [ "${SHELL_ONLY}" -eq 1 ]; then
  log_info "Generated HarmonyOS Stage-Model + N-API + XComponent + EGL/GLES3 project (${DEVICE_TYPE}) in ${OUT_DIR}"
  exit 0
fi

OHOS_SDK="${OHOS_SDK_HOME:-${HOME}/Library/OpenHarmony/sdk-arm64}"
OHOS_CLANG="$(find "${OHOS_SDK}" -maxdepth 5 -path '*/llvm/bin/clang' -type f 2>/dev/null | head -n 1 || true)"
OHOS_CLANGXX="$(find "${OHOS_SDK}" -maxdepth 5 -path '*/llvm/bin/clang++' -type f 2>/dev/null | head -n 1 || true)"
OHOS_SYSROOT="$(find "${OHOS_SDK}" -maxdepth 5 -path '*/native/sysroot' -type d 2>/dev/null | head -n 1 || true)"

build_ohos_abi() {
  local abi="$1"
  local rust_triple="$2"
  local clang_triple="$3"
  local env_triple="$4"
  local env_triple_upper
  env_triple_upper="$(printf '%s' "${env_triple}" | tr '[:lower:]' '[:upper:]')"

  if ! rustup target list --installed 2>/dev/null | grep -q "^${rust_triple}$"; then
    log_warn "Rust target ${rust_triple} not installed; skipping ABI ${abi}"
    return 0
  fi

  local wrapper="${BUILD_DIR}/ohos-${abi}-cc.sh"
  cat > "${wrapper}" <<WRAP
#!/usr/bin/env bash
exec "${OHOS_CLANG}" --target=${clang_triple} --sysroot="${OHOS_SYSROOT}" "\$@"
WRAP
  chmod +x "${wrapper}"

  log_info "Building Release ${rust_triple} staticlib + N-API/XComponent/EGL shared library (${DEVICE_TYPE}/${abi})..."
  (
    cd "${BUILD_DIR}/rust"
    env \
      "CC_${env_triple}=${wrapper}" \
      "CARGO_TARGET_${env_triple_upper}_LINKER=${wrapper}" \
      cargo build --release --target "${rust_triple}"
  )

  local static_lib="${BUILD_DIR}/rust/target/${rust_triple}/release/libeuv_harmony_core.a"
  if [ ! -f "${static_lib}" ]; then
    log_error "Expected Rust staticlib missing: ${static_lib}"
    return 1
  fi

  mkdir -p "${OUT_DIR}/entry/libs/${abi}"
  local out_so="${OUT_DIR}/entry/libs/${abi}/libeuv_harmony_host.so"
  "${OHOS_CLANGXX}" \
    --target="${clang_triple}" \
    --sysroot="${OHOS_SYSROOT}" \
    -O3 -std=c++17 -fPIC -shared \
    "${OUT_DIR}/entry/src/main/cpp/napi_init.cpp" \
    -Wl,--whole-archive "${static_lib}" -Wl,--no-whole-archive \
    -lace_napi.z -lace_ndk.z -lnative_window -lnative_vsync -lEGL -lGLESv3 -lhilog_ndk.z \
    -Wl,-soname,libeuv_harmony_host.so \
    -o "${out_so}"

  local harmony_schema
  harmony_schema="$(strings "${out_so}" | grep -c "euv.ai.schema.v1" || true)"
  log_info "Packaged ${out_so} ($(du -h "${out_so}" | cut -f1)), release ai-schema=${harmony_schema}"
  [ "${harmony_schema}" -eq 0 ]
}

if [ -n "${OHOS_CLANG}" ] && [ -n "${OHOS_CLANGXX}" ] && [ -n "${OHOS_SYSROOT}" ]; then
  for abi in "${ABI_LIST[@]}"; do
    case "${abi}" in
      arm64-v8a)
        build_ohos_abi "arm64-v8a" "aarch64-unknown-linux-ohos" "aarch64-linux-ohos" "aarch64_unknown_linux_ohos"
        ;;
      x86_64)
        build_ohos_abi "x86_64" "x86_64-unknown-linux-ohos" "x86_64-linux-ohos" "x86_64_unknown_linux_ohos"
        ;;
      *)
        log_warn "Skipping unsupported OHOS ABI: ${abi}"
        ;;
    esac
  done
else
  log_warn "OpenHarmony NDK clang/sysroot not found under ${OHOS_SDK}; ArkTS + N-API + Rust host shell generated in ${OUT_DIR}"
fi

if command -v hvigorw >/dev/null 2>&1; then
  log_info "Assembling HarmonyOS HAP via hvigorw..."
  (cd "${OUT_DIR}" && hvigorw assembleHap --mode module -p buildMode=release)
  if [ "${INSTALL_HAP}" -eq 1 ] && command -v hdc >/dev/null 2>&1; then
    HAP_FILE="$(find "${OUT_DIR}/entry/build" -name '*.hap' 2>/dev/null | head -n 1 || true)"
    if [ -n "${HAP_FILE}" ]; then
      log_info "Installing ${HAP_FILE} via hdc..."
      hdc install -r "${HAP_FILE}"
    fi
  fi
else
  log_info "HarmonyOS project ready in ${OUT_DIR} (open in DevEco Studio or run 'hvigorw assembleHap' to produce .hap)"
fi
