#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

DEVICE_TYPE="${EUV_HARMONY_DEVICE:-phone}"
SHELL_ONLY=0
INSTALL_HAP=0
OUT_DIR_OVERRIDE=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --device)
      DEVICE_TYPE="${2:-phone}"
      shift 2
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

case "${DEVICE_TYPE}" in
  phone)
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Phone"
    OHOS_MODULE_DEVICE_TYPE="phone"
    ;;
  tablet)
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Tablet"
    OHOS_MODULE_DEVICE_TYPE="tablet"
    ;;
  2in1|pc)
    DEVICE_TYPE="2in1"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Pc2In1"
    OHOS_MODULE_DEVICE_TYPE="2in1"
    ;;
  foldable)
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Foldable"
    OHOS_MODULE_DEVICE_TYPE="phone"
    ;;
  wearable|watch)
    DEVICE_TYPE="wearable"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Watch"
    OHOS_MODULE_DEVICE_TYPE="wearable"
    ;;
  tv|vision)
    DEVICE_TYPE="tv"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Tv"
    OHOS_MODULE_DEVICE_TYPE="tv"
    ;;
  car|automotive)
    DEVICE_TYPE="car"
    HARMONY_DEVICE_EXPR="HarmonyDeviceType::Automotive"
    OHOS_MODULE_DEVICE_TYPE="car"
    ;;
  *)
    log_error "Unsupported HarmonyOS device type: ${DEVICE_TYPE} (expected phone|tablet|2in1|foldable|wearable|tv|car)"
    exit 1
    ;;
esac

OUT_DIR="${OUT_DIR_OVERRIDE:-${REPO_ROOT}/dist/harmony/${DEVICE_TYPE}}"
BUILD_DIR="${REPO_ROOT}/target/mobile-hosts/harmony-${DEVICE_TYPE}"
mkdir -p \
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
  "version": "0.48.6",
  "description": "Euv Native Rust UI HarmonyOS / OpenHarmony Stage-Model Host",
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
        "runtimeOS": "OpenHarmony"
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

cat > "${OUT_DIR}/AppScope/app.json5" <<'EOF'
{
  "app": {
    "bundleName": "vip.ltpp.euv.showcase",
    "vendor": "ltpp",
    "versionCode": 47100,
    "versionName": "0.48.6",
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
      "${OHOS_MODULE_DEVICE_TYPE}"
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
      { "name": "ohos.permission.VIBRATE" }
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
import euvNative from 'libeuv_harmony_host.so';

const EUV_DEVICE_TYPE: string = '${DEVICE_TYPE}';

export default class EntryAbility extends UIAbility {
  private nativeHandle: number = 0;
  private density: number = 3.0;
  private mainWindow: window.Window | null = null;
  private motionActive: boolean = false;
  private gravDev: number[] = [0.0, 9.80665, 0.0];
  private linDev: number[] = [0.0, 0.0, 0.0];
  private gyroDev: number[] = [0.0, 0.0, 0.0];

  onCreate(want: Want, _launchParam: AbilityConstant.LaunchParam): void {
    const defaultDisplay = display.getDefaultDisplaySync();
    this.density = Math.max(1.0, defaultDisplay.densityPixels || 3.0);
    this.nativeHandle = euvNative.euvHarmonyCreate(
      EUV_DEVICE_TYPE,
      defaultDisplay.width,
      defaultDisplay.height,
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
      if (eventType === window.WindowStageEventType.ACTIVE) {
        euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onWindowActive', '');
      } else if (eventType === window.WindowStageEventType.INACTIVE) {
        euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onWindowInactive', '');
      }
    });

    windowStage.getMainWindow((err, win) => {
      if (err.code || !win) return;
      this.mainWindow = win;
      win.setWindowLayoutFullScreen(true);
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
    windowStage.loadContent('pages/Index');
  }

  private pushAvoidArea(win: window.Window): void {
    if (this.nativeHandle === 0) return;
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
    if (this.motionActive || this.nativeHandle === 0) return;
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
    }
  }

  onBackground(): void {
    this.stopMotionSensors();
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onBackground', '');
    }
  }

  onWindowStageDestroy(): void {
    if (this.nativeHandle !== 0) {
      euvNative.euvHarmonyOnLifecycle(this.nativeHandle, 'onWindowStageDestroy', '');
    }
    this.mainWindow = null;
  }

  onDestroy(): void {
    this.stopMotionSensors();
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
        .expandSafeArea([SafeAreaType.SYSTEM], [SafeAreaEdge.TOP, SafeAreaEdge.BOTTOM])
        .backgroundColor('#09090B')
    }
    .width('100%')
    .height('100%')
    .backgroundColor('#09090B')
  }
}
EOF

cat > "${BUILD_DIR}/rust/Cargo.toml" <<EOF
[workspace]

[package]
name = "euv-harmony-host"
version = "0.48.6"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
euv = { path = "${REPO_ROOT}" }
euv-example = { path = "${REPO_ROOT}/example" }

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
panic = "abort"
strip = "symbols"
EOF

cat > "${BUILD_DIR}/rust/src/host_config.rs" <<EOF
use euv::HarmonyDeviceType;

pub const HOST_HARMONY_DEVICE: HarmonyDeviceType = ${HARMONY_DEVICE_EXPR};
EOF

cat > "${BUILD_DIR}/rust/src/lib.rs" <<'EOF'
mod host_config;

use std::ffi::{CStr, c_char, c_void};
use euv::{
    App, DeviceMotionSample, HarmonyAvoidArea, HarmonyDeviceType, HarmonyFoldState,
    HarmonyLifecycleHook, HarmonyPlatform, PlatformBackend, PlatformHostAdapter, PlatformKind,
    RenderMode, SystemEvent, ThemeMode, WindowConfig, WindowEvent, WindowId,
    reset_reactive_runtime,
};
use euv_example::{ShowcaseState, create_showcase_app_for_platform};

pub struct EuvHarmonyHost {
    app: App,
    _state: ShowcaseState,
    platform: HarmonyPlatform,
    wid: WindowId,
    native_window: usize,
}

fn cstr_or_empty(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn drain_platform_events(host: &mut EuvHarmonyHost) {
    let events: Vec<WindowEvent> = host.platform.poll_events();
    for ev in events {
        host.app.dispatch_window_event(ev);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn euv_harmony_host_create(
    phys_width: u32,
    phys_height: u32,
    density: f32,
) -> *mut EuvHarmonyHost {
    reset_reactive_runtime();
    let device: HarmonyDeviceType = host_config::HOST_HARMONY_DEVICE;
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
        create_showcase_app_for_platform(PlatformKind::HarmonyOs, RenderMode::Auto)
    else {
        return std::ptr::null_mut();
    };
    app.set_exact_physical_viewport(phys_width.max(1), phys_height.max(1), d);
    let boxed: Box<EuvHarmonyHost> = Box::new(EuvHarmonyHost {
        app,
        _state: state,
        platform,
        wid,
        native_window: 0,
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
) {
    if ptr.is_null() {
        return;
    }
    let host: &mut EuvHarmonyHost = unsafe { &mut *ptr };
    host.native_window = native_window as usize;
    let _ = host
        .platform
        .handle_lifecycle_hook(HarmonyLifecycleHook::OnWindowStageCreate {
            native_window: native_window as usize,
            xcomponent: xcomponent as usize,
        });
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
    if let Some(fb) = host.app.get_renderer().framebuffer() {
        match host.platform.present_framebuffer(host.wid, fb) {
            Ok(()) => return 1,
            Err(_) => return -1,
        }
    }
    0
}
EOF

cp "${BUILD_DIR}/rust/Cargo.toml" "${OUT_DIR}/entry/src/main/cpp/Cargo.toml"
cp "${BUILD_DIR}/rust/src/host_config.rs" "${OUT_DIR}/entry/src/main/cpp/host_config.rs"
cp "${BUILD_DIR}/rust/src/lib.rs" "${OUT_DIR}/entry/src/main/cpp/lib.rs"

if [ "${SHELL_ONLY}" -eq 1 ]; then
  log_info "Generated HarmonyOS Stage-Model + Rust XComponent project (${DEVICE_TYPE}) in ${OUT_DIR}"
  exit 0
fi

OHOS_SDK="${OHOS_SDK_HOME:-${HOME}/Library/OpenHarmony/sdk-arm64}"
OHOS_CLANG="$(find "${OHOS_SDK}" -maxdepth 5 -path '*/llvm/bin/clang' -type f 2>/dev/null | head -n 1 || true)"
OHOS_SYSROOT="$(find "${OHOS_SDK}" -maxdepth 5 -path '*/native/sysroot' -type d 2>/dev/null | head -n 1 || true)"

if [ -n "${OHOS_CLANG}" ] && [ -n "${OHOS_SYSROOT}" ] && rustup target list --installed 2>/dev/null | grep -q "^aarch64-unknown-linux-ohos$"; then
  WRAPPER="${BUILD_DIR}/ohos-aarch64-cc.sh"
  cat > "${WRAPPER}" <<WRAP
#!/usr/bin/env bash
exec "${OHOS_CLANG}" --target=aarch64-linux-ohos --sysroot="${OHOS_SYSROOT}" "\$@"
WRAP
  chmod +x "${WRAPPER}"
  log_info "Building Release aarch64-unknown-linux-ohos shared library for HarmonyOS (${DEVICE_TYPE})..."
  (
    cd "${BUILD_DIR}/rust"
    CC_aarch64_unknown_linux_ohos="${WRAPPER}" \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="${WRAPPER}" \
    cargo build --release --target aarch64-unknown-linux-ohos
  )
  SO_PATH="${BUILD_DIR}/rust/target/aarch64-unknown-linux-ohos/release/libeuv_harmony_host.so"
  if [ -f "${SO_PATH}" ]; then
    cp "${SO_PATH}" "${OUT_DIR}/entry/libs/arm64-v8a/libeuv_harmony_host.so"
    HARMONY_SCHEMA="$(strings "${SO_PATH}" | grep -c "euv.ai.schema.v1" || true)"
    log_info "Packaged ${OUT_DIR}/entry/libs/arm64-v8a/libeuv_harmony_host.so ($(du -h "${SO_PATH}" | cut -f1)), release ai-schema=${HARMONY_SCHEMA}"
    [ "${HARMONY_SCHEMA}" -eq 0 ]
  fi
else
  log_warn "OpenHarmony NDK clang/sysroot not found under ${OHOS_SDK}; ArkTS + Rust host shell generated in ${OUT_DIR}"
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
