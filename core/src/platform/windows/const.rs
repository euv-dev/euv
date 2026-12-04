/// Win32 window class name registered for euv native windows.
pub(crate) const WIN32_CLASS_NAME: &str = "EuvNativeWindowClass";

/// Win32 `user32.dll` module name for dynamic Per-Monitor DPI awareness lookup.
pub(crate) const WIN32_DLL_USER32: &str = "user32.dll";

/// Win32 dynamic symbol name for `SetProcessDpiAwarenessContext`.
pub(crate) const WIN32_SYM_SET_DPI_CONTEXT: &str = "SetProcessDpiAwarenessContext\0";

/// Win32 `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2` sentinel (`(HANDLE)-4`).
pub(crate) const DPI_AWARENESS_CONTEXT_PER_MONITOR_V2: isize = -4;

/// Win32 standard overlapped window style (`WS_OVERLAPPEDWINDOW`).
pub(crate) const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;

/// Win32 popup borderless window style (`WS_POPUP`).
pub(crate) const WS_POPUP: u32 = 0x8000_0000;

/// Win32 `SW_SHOW` command constant.
pub(crate) const SW_SHOW: i32 = 5;

/// Win32 `SW_HIDE` command constant.
pub(crate) const SW_HIDE: i32 = 0;

/// Win32 `HWND_TOPMOST` sentinel.
pub(crate) const HWND_TOPMOST: isize = -1;

/// Win32 `HWND_NOTOPMOST` sentinel.
pub(crate) const HWND_NOTOPMOST: isize = -2;

/// Win32 `SWP_NOMOVE | SWP_NOSIZE` flags.
pub(crate) const SWP_NOMOVE_NOSIZE: u32 = 0x0003;

/// Win32 `SWP_NOMOVE | SWP_NOZORDER` flags.
pub(crate) const SWP_NOMOVE_NOZORDER: u32 = 0x0006;

/// Win32 `SWP_NOZORDER | SWP_NOACTIVATE` flags honoring `WM_DPICHANGED` suggested rectangles.
pub(crate) const SWP_NOZORDER_NOACTIVATE: u32 = 0x0014;

/// Win32 `BI_RGB` uncompressed bitmap compression constant.
pub(crate) const BI_RGB: u32 = 0;

/// Win32 `DIB_RGB_COLORS` color table usage constant.
pub(crate) const DIB_RGB_COLORS: u32 = 0;

/// Win32 `SRCCOPY` raster operation code.
pub(crate) const SRCCOPY: u32 = 0x00CC_0020;

/// Win32 `HALFTONE` high-quality stretch blit mode for GDI `SetStretchBltMode`.
pub(crate) const STRETCH_HALFTONE: i32 = 4;

/// Win32 GDI `GetDeviceCaps` index for vertical display refresh rate in Hertz (`VREFRESH`).
pub(crate) const GDI_VREFRESH: i32 = 116;

/// Win32 `PM_REMOVE` flag for `PeekMessageW`.
pub(crate) const PM_REMOVE: u32 = 0x0001;

/// Win32 `WM_DESTROY` message constant.
pub(crate) const WM_DESTROY: u32 = 0x0002;

/// Win32 `WM_SIZE` message constant.
pub(crate) const WM_SIZE: u32 = 0x0005;

/// Win32 `SIZE_MINIMIZED` `w_param` value for `WM_SIZE`.
pub(crate) const SIZE_MINIMIZED: usize = 1;

/// Win32 `WM_SETFOCUS` message constant.
pub(crate) const WM_SETFOCUS: u32 = 0x0007;

/// Win32 `WM_KILLFOCUS` message constant.
pub(crate) const WM_KILLFOCUS: u32 = 0x0008;

/// Win32 `WM_PAINT` message constant.
pub(crate) const WM_PAINT: u32 = 0x000F;

/// Win32 `WM_CLOSE` message constant.
pub(crate) const WM_CLOSE: u32 = 0x0010;

/// Win32 `WM_SETTINGCHANGE` message constant.
pub(crate) const WM_SETTINGCHANGE: u32 = 0x001A;

/// Win32 `WM_ACTIVATEAPP` message constant.
pub(crate) const WM_ACTIVATEAPP: u32 = 0x001C;

/// Win32 `WM_CANCELMODE` message constant sent when OS dialogs or mode transitions cancel active pointer drags.
pub(crate) const WM_CANCELMODE: u32 = 0x001F;

/// Win32 `WM_CAPTURECHANGED` message constant sent when mouse capture is lost during a drag.
pub(crate) const WM_CAPTURECHANGED: u32 = 0x0215;

/// Win32 `WM_POWERBROADCAST` message constant.
pub(crate) const WM_POWERBROADCAST: u32 = 0x0218;

/// Win32 `PBT_POWERSTATUSCHANGE` `w_param` value for `WM_POWERBROADCAST`.
pub(crate) const PBT_POWERSTATUSCHANGE: usize = 0x000A;

/// Win32 `WM_THEMECHANGED` message constant.
pub(crate) const WM_THEMECHANGED: u32 = 0x031A;

/// Win32 `WM_CLIPBOARDUPDATE` message constant.
pub(crate) const WM_CLIPBOARDUPDATE: u32 = 0x031D;

/// Win32 `WM_KEYDOWN` message constant.
pub(crate) const WM_KEYDOWN: u32 = 0x0100;

/// Win32 `WM_KEYUP` message constant.
pub(crate) const WM_KEYUP: u32 = 0x0101;

/// Win32 `WM_CHAR` message constant.
pub(crate) const WM_CHAR: u32 = 0x0102;

/// Win32 `WM_MOUSEMOVE` message constant.
pub(crate) const WM_MOUSEMOVE: u32 = 0x0200;

/// Win32 `WM_LBUTTONDOWN` message constant.
pub(crate) const WM_LBUTTONDOWN: u32 = 0x0201;

/// Win32 `WM_LBUTTONUP` message constant.
pub(crate) const WM_LBUTTONUP: u32 = 0x0202;

/// Win32 `WM_RBUTTONDOWN` message constant.
pub(crate) const WM_RBUTTONDOWN: u32 = 0x0204;

/// Win32 `WM_RBUTTONUP` message constant.
pub(crate) const WM_RBUTTONUP: u32 = 0x0205;

/// Win32 `WM_MBUTTONDOWN` message constant.
pub(crate) const WM_MBUTTONDOWN: u32 = 0x0207;

/// Win32 `WM_MBUTTONUP` message constant.
pub(crate) const WM_MBUTTONUP: u32 = 0x0208;

/// Win32 `WM_MOUSEWHEEL` message constant.
pub(crate) const WM_MOUSEWHEEL: u32 = 0x020A;

/// Win32 `WM_DPICHANGED` message constant.
pub(crate) const WM_DPICHANGED: u32 = 0x02E0;

/// Win32 `VK_SHIFT` virtual key code.
pub(crate) const VK_SHIFT: i32 = 0x10;

/// Win32 `VK_CONTROL` virtual key code.
pub(crate) const VK_CONTROL: i32 = 0x11;

/// Win32 `VK_MENU` (Alt) virtual key code.
pub(crate) const VK_MENU: i32 = 0x12;

/// Win32 `VK_LWIN` virtual key code.
pub(crate) const VK_LWIN: i32 = 0x5B;

/// Win32 `VK_RWIN` virtual key code.
pub(crate) const VK_RWIN: i32 = 0x5C;

/// Win32 default 96 DPI baseline.
pub(crate) const WIN32_DEFAULT_DPI: f32 = 96.0;

/// Win32 `dxgi.dll` module name for dynamic DXGI 1.5/1.6 waitable swapchain & tearing probe.
pub(crate) const WIN32_DLL_DXGI: &str = "dxgi.dll";

/// Win32 dynamic symbol name for `CreateDXGIFactory1` in `dxgi.dll`.
pub(crate) const WIN32_SYM_CREATE_DXGI_FACTORY1: &str = "CreateDXGIFactory1\0";

/// Win32 `SWP_NOOWNERZORDER | SWP_FRAMECHANGED` flags for borderless fullscreen transition.
pub(crate) const SWP_FULLSCREEN_ENTER: u32 = 0x0220;

/// Win32 `SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED` flags for fullscreen restore.
pub(crate) const SWP_FULLSCREEN_EXIT: u32 = 0x0227;

/// Win32 `GWL_STYLE` index (`-16`).
pub(crate) const GWL_STYLE: i32 = -16;

/// Win32 `MONITOR_DEFAULTTONEAREST` flag (`2`) for `MonitorFromWindow`.
pub(crate) const MONITOR_DEFAULTTONEAREST: u32 = 2;

/// Win32 `ENUM_CURRENT_SETTINGS` sentinel (`u32::MAX`) for `EnumDisplaySettingsW`.
pub(crate) const ENUM_CURRENT_SETTINGS: u32 = u32::MAX;

/// Win32 `WM_DISPLAYCHANGE` message constant (`0x007E`).
pub(crate) const WM_DISPLAYCHANGE: u32 = 0x007E;

/// Win32 `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` flag (`0x0000_0002`, Windows 10 1803+) breaking the 15.625ms sleep cap.
pub(crate) const CREATE_WAITABLE_TIMER_HIGH_RESOLUTION: u32 = 0x0000_0002;

/// Win32 `TIMER_ALL_ACCESS` desired access mask (`0x001F_0003`) for `CreateWaitableTimerExW`.
pub(crate) const TIMER_ALL_ACCESS: u32 = 0x001F_0003;

/// Win32 `INFINITE` wait timeout (`u32::MAX`) for `WaitForSingleObject`.
pub(crate) const WIN32_WAIT_INFINITE: u32 = u32::MAX;

/// DXGI `DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT` (`0x0040`).
pub(crate) const DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT: u32 = 0x0040;

/// DXGI `DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING` (`0x0800`).
pub(crate) const DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING: u32 = 0x0800;

/// DXGI `DXGI_PRESENT_ALLOW_TEARING` (`0x0200`) flag for low-latency VRR / unlocked high-Hz presentation.
pub(crate) const DXGI_PRESENT_ALLOW_TEARING: u32 = 0x0200;

/// Win32 `CW_USEDEFAULT` position sentinel.
pub(crate) const CW_USEDEFAULT: i32 = -2_147_483_648;

/// Win32 `QS_ALLINPUT` wake mask (`0x04FF`) for blocking `MsgWaitForMultipleObjects`.
pub(crate) const WIN32_QS_ALLINPUT: u32 = 0x04FF;

/// Null-terminated ASCII `dxgi.dll` library name for `LoadLibraryA`.
pub(crate) const WIN32_DLL_DXGI_ASCII: &str = "dxgi.dll\0";

/// Null-terminated ASCII `d3d11.dll` library name for `LoadLibraryA`.
pub(crate) const WIN32_DLL_D3D11_ASCII: &str = "d3d11.dll\0";

/// Null-terminated ASCII `d3dcompiler_47.dll` library name for `LoadLibraryA`.
pub(crate) const WIN32_DLL_D3DCOMPILER_ASCII: &str = "d3dcompiler_47.dll\0";

/// Null-terminated ASCII symbol name for `D3D11CreateDevice`.
pub(crate) const WIN32_SYM_D3D11_CREATE_DEVICE: &str = "D3D11CreateDevice\0";

/// Null-terminated ASCII symbol name for `D3DCompile`.
pub(crate) const WIN32_SYM_D3D_COMPILE: &str = "D3DCompile\0";

/// Null-terminated HLSL vertex shader entry point matching `HLSL_UI_SHADER`.
pub(crate) const WIN32_HLSL_ENTRY_VS: &str = "VSMain\0";

/// Null-terminated HLSL pixel shader entry point matching `HLSL_UI_SHADER`.
pub(crate) const WIN32_HLSL_ENTRY_PS: &str = "PSMain\0";

/// Null-terminated HLSL shader model 5.0 vertex profile.
pub(crate) const WIN32_HLSL_TARGET_VS: &str = "vs_5_0\0";

/// Null-terminated HLSL shader model 5.0 pixel profile.
pub(crate) const WIN32_HLSL_TARGET_PS: &str = "ps_5_0\0";

/// Null-terminated HLSL fullscreen scene triangle vertex entry point.
pub(crate) const WIN32_HLSL_ENTRY_SCENE_FS_VS: &str = "SceneFsVS\0";

/// Null-terminated HLSL optical ocean pixel entry point.
pub(crate) const WIN32_HLSL_ENTRY_OCEAN_PS: &str = "OceanPS\0";

/// Null-terminated HLSL origami boat vertex entry point.
pub(crate) const WIN32_HLSL_ENTRY_BOAT_VS: &str = "BoatVS\0";

/// Null-terminated HLSL origami boat pixel entry point.
pub(crate) const WIN32_HLSL_ENTRY_BOAT_PS: &str = "BoatPS\0";

/// Null-terminated HLSL 3D atmospheric sky pixel entry point.
pub(crate) const WIN32_HLSL_ENTRY_SKY3D_PS: &str = "Sky3dPS\0";

/// Null-terminated HLSL instanced 3D PBR mesh vertex entry point.
pub(crate) const WIN32_HLSL_ENTRY_MESH3D_VS: &str = "Mesh3dVS\0";

/// Null-terminated HLSL instanced 3D PBR mesh pixel entry point.
pub(crate) const WIN32_HLSL_ENTRY_MESH3D_PS: &str = "Mesh3dPS\0";

/// `DXGI_FORMAT_D24_UNORM_S8_UINT` (`45`) for 3D offscreen depth-stencil buffers.
pub(crate) const DXGI_FORMAT_D24_UNORM_S8_UINT: u32 = 45;

/// `DXGI_FEATURE_PRESENT_ALLOW_TEARING` (`0`) queried on `IDXGIFactory5::CheckFeatureSupport`.
pub(crate) const DXGI_FEATURE_PRESENT_ALLOW_TEARING: u32 = 0;

/// `D3D11_BIND_RENDER_TARGET` (`0x0020`).
pub(crate) const D3D11_BIND_RENDER_TARGET: u32 = 0x0020;

/// `D3D11_BIND_DEPTH_STENCIL` (`0x0040`).
pub(crate) const D3D11_BIND_DEPTH_STENCIL: u32 = 0x0040;

/// `D3D11_CLEAR_DEPTH` (`1`) clear flag for `ClearDepthStencilView`.
pub(crate) const D3D11_CLEAR_DEPTH: u32 = 1;

/// `D3D11_DEPTH_WRITE_MASK_ZERO` (`0`).
pub(crate) const D3D11_DEPTH_WRITE_MASK_ZERO: u32 = 0;

/// `D3D11_DEPTH_WRITE_MASK_ALL` (`1`).
pub(crate) const D3D11_DEPTH_WRITE_MASK_ALL: u32 = 1;

/// `D3D11_COMPARISON_LESS` (`2`).
pub(crate) const D3D11_COMPARISON_LESS: u32 = 2;

/// `D3D11_COMPARISON_ALWAYS` (`8`).
pub(crate) const D3D11_COMPARISON_ALWAYS: u32 = 8;

/// `D3D11_STENCIL_OP_KEEP` (`1`).
pub(crate) const D3D11_STENCIL_OP_KEEP: u32 = 1;

/// `DXGI_FORMAT_UNKNOWN` (`0`) for structured buffer SRVs.
pub(crate) const DXGI_FORMAT_UNKNOWN: u32 = 0;

/// `DXGI_FORMAT_R8G8B8A8_UNORM` (`28`) for swapchain backbuffers and RGBA8 textures.
pub(crate) const DXGI_FORMAT_R8G8B8A8_UNORM: u32 = 28;

/// `DXGI_FORMAT_R8_UNORM` (`61`) for monochrome R8 glyph atlases.
pub(crate) const DXGI_FORMAT_R8_UNORM: u32 = 61;

/// `DXGI_USAGE_RENDER_TARGET_OUTPUT` (`0x20`).
pub(crate) const DXGI_USAGE_RENDER_TARGET_OUTPUT: u32 = 0x0020;

/// `DXGI_SWAP_EFFECT_FLIP_DISCARD` (`4`) for modern DXGI 1.6 flip-model presentation.
pub(crate) const DXGI_SWAP_EFFECT_FLIP_DISCARD: u32 = 4;

/// `DXGI_SCALING_NONE` (`1`) preserving exact 1:1 physical pixels without DWM stretch.
pub(crate) const DXGI_SCALING_NONE: u32 = 1;

/// `DXGI_ALPHA_MODE_IGNORE` (`3`).
pub(crate) const DXGI_ALPHA_MODE_IGNORE: u32 = 3;

/// `D3D_DRIVER_TYPE_HARDWARE` (`1`).
pub(crate) const D3D_DRIVER_TYPE_HARDWARE: u32 = 1;

/// `D3D_FEATURE_LEVEL_11_0` (`0xB000`).
pub(crate) const D3D_FEATURE_LEVEL_11_0: u32 = 0xB000;

/// `D3D11_SDK_VERSION` (`7`).
pub(crate) const D3D11_SDK_VERSION: u32 = 7;

/// `D3D11_USAGE_DEFAULT` (`0`).
pub(crate) const D3D11_USAGE_DEFAULT: u32 = 0;

/// `D3D11_USAGE_DYNAMIC` (`2`).
pub(crate) const D3D11_USAGE_DYNAMIC: u32 = 2;

/// `D3D11_BIND_CONSTANT_BUFFER` (`0x0004`).
pub(crate) const D3D11_BIND_CONSTANT_BUFFER: u32 = 0x0004;

/// `D3D11_BIND_SHADER_RESOURCE` (`0x0008`).
pub(crate) const D3D11_BIND_SHADER_RESOURCE: u32 = 0x0008;

/// `D3D11_CPU_ACCESS_WRITE` (`0x0001_0000`).
pub(crate) const D3D11_CPU_ACCESS_WRITE: u32 = 0x0001_0000;

/// `D3D11_RESOURCE_MISC_BUFFER_STRUCTURED` (`0x0040`).
pub(crate) const D3D11_RESOURCE_MISC_BUFFER_STRUCTURED: u32 = 0x0040;

/// `D3D11_MAP_WRITE_DISCARD` (`4`).
pub(crate) const D3D11_MAP_WRITE_DISCARD: u32 = 4;

/// `D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST` (`4`).
pub(crate) const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST: u32 = 4;

/// `D3D11_SRV_DIMENSION_BUFFER` (`1`).
pub(crate) const D3D11_SRV_DIMENSION_BUFFER: u32 = 1;

/// `D3D11_SRV_DIMENSION_TEXTURE2D` (`4`).
pub(crate) const D3D11_SRV_DIMENSION_TEXTURE2D: u32 = 4;

/// `D3D11_FILL_SOLID` (`3`).
pub(crate) const D3D11_FILL_SOLID: u32 = 3;

/// `D3D11_CULL_NONE` (`1`).
pub(crate) const D3D11_CULL_NONE: u32 = 1;

/// `D3D11_BLEND_ONE` (`2`).
pub(crate) const D3D11_BLEND_ONE: u32 = 2;

/// `D3D11_BLEND_SRC_ALPHA` (`5`).
pub(crate) const D3D11_BLEND_SRC_ALPHA: u32 = 5;

/// `D3D11_BLEND_INV_SRC_ALPHA` (`6`).
pub(crate) const D3D11_BLEND_INV_SRC_ALPHA: u32 = 6;

/// `D3D11_BLEND_OP_ADD` (`1`).
pub(crate) const D3D11_BLEND_OP_ADD: u32 = 1;

/// `D3D11_COLOR_WRITE_ENABLE_ALL` (`0x0F`).
pub(crate) const D3D11_COLOR_WRITE_ENABLE_ALL: u8 = 0x0F;

/// `D3D11_FILTER_MIN_MAG_MIP_LINEAR` (`0x15`).
pub(crate) const D3D11_FILTER_MIN_MAG_MIP_LINEAR: u32 = 0x15;

/// `D3D11_TEXTURE_ADDRESS_CLAMP` (`3`).
pub(crate) const D3D11_TEXTURE_ADDRESS_CLAMP: u32 = 3;

/// `D3D11_COMPARISON_NEVER` (`1`).
pub(crate) const D3D11_COMPARISON_NEVER: u32 = 1;

/// COM IID for `IDXGIFactory2` (`{50c83a1c-e072-4c48-87b0-3630fa36a6d0}`).
pub(crate) const IID_IDXGI_FACTORY2: [u8; 16] = [
    0x1C, 0x3A, 0xC8, 0x50, 0x72, 0xE0, 0x48, 0x4C, 0x87, 0xB0, 0x36, 0x30, 0xFA, 0x36, 0xA6, 0xD0,
];

/// COM IID for `IDXGISwapChain2` (`{a8be2ac4-199f-4946-b331-79599fb98de7}`).
pub(crate) const IID_IDXGI_SWAP_CHAIN2: [u8; 16] = [
    0xC4, 0x2A, 0xBE, 0xA8, 0x9F, 0x19, 0x46, 0x49, 0xB3, 0x31, 0x79, 0x59, 0x9F, 0xB9, 0x8D, 0xE7,
];

/// COM IID for `ID3D11Texture2D` (`{6f15aaf2-d208-4e89-9ab4-489535d34f9c}`).
pub(crate) const IID_ID3D11_TEXTURE2D: [u8; 16] = [
    0xF2, 0xAA, 0x15, 0x6F, 0x08, 0xD2, 0x89, 0x4E, 0x9A, 0xB4, 0x48, 0x95, 0x35, 0xD3, 0x4F, 0x9C,
];

/// Error text emitted when Windows D3D11/DXGI direct GPU presentation cannot be initialized.
pub(crate) const ERR_WIN32_D3D11_PRESENT: &str =
    "Windows D3D11/DXGI direct GPU presentation unavailable";

/// Error message when `CreateWindowExW` returns a null `HWND`.
pub(crate) const ERR_WIN32_CREATE_WINDOW: &str = "CreateWindowExW returned null HWND";

/// Error message when native DXGI/D3D11 direct GPU swapchain presentation is requested without DXGI availability.
pub(crate) const ERR_WIN32_DXGI_UNAVAILABLE: &str =
    "Windows direct GPU presentation requires DXGI swapchain availability and live HWND";

/// COM IID for `IDXGIFactory5` (`{7632e1f5-ee65-4dca-87fd-84cd75f8838d}`).
pub(crate) const IID_IDXGI_FACTORY5: [u8; 16] = [
    0xF5, 0xE1, 0x32, 0x76, 0x65, 0xEE, 0xCA, 0x4D, 0x87, 0xFD, 0x84, 0xCD, 0x75, 0xF8, 0x83, 0x8D,
];

/// Error message when GDI software presentation lacks a valid `HWND` or device context (`HDC`).
pub(crate) const ERR_WIN32_GDI_SURFACE_MISSING: &str =
    "Windows GDI software presentation requires a live HWND and device context";

/// Hardware HLSL SM 5.0 8-wave Gerstner-trochoidal Nyquist-AA ocean, storm sky, PBF wake, and hull foam shader.
pub(crate) const HLSL_SCENE_OCEAN_SHADER: &str = r#"
cbuffer OceanUniforms : register(b0) {
    float4 u_time_agit_hor_aspect;
    float4 u_roll_boat_uv;
    float4 u_sun_dir_wake;
    float4 u_pad0;
};
Texture2D<float4> WakeTex : register(t0);
SamplerState LinearSampler : register(s0);
struct FsOut {
    float4 pos : SV_POSITION;
    float2 uv : TEXCOORD0;
};
FsOut SceneFsVS(uint vid : SV_VertexID) {
    float2 p = float2((vid == 1u) ? 3.0 : -1.0, (vid == 2u) ? 3.0 : -1.0);
    FsOut o;
    o.pos = float4(p, 0.0, 1.0);
    o.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}
float3 euv_aces(float3 hdr) {
    float3 x = max(hdr, float3(0.0, 0.0, 0.0));
    float3 num = x * (2.51 * x + 0.03);
    float3 den = x * (2.43 * x + 0.59) + 0.14;
    return pow(clamp(num / max(den, float3(0.0001, 0.0001, 0.0001)), float3(0.0, 0.0, 0.0), float3(1.0, 1.0, 1.0)), float3(1.0 / 2.2, 1.0 / 2.2, 1.0 / 2.2));
}
float euv_hash(float2 cell) {
    float2 p = frac(cell * float2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return frac((p.x + p.y) * p.x);
}
float euv_noise(float2 p) {
    float2 i = floor(p);
    float2 f = frac(p);
    float2 u = f * f * (3.0 - 2.0 * f);
    float a = euv_hash(i);
    float b = euv_hash(i + float2(1.0, 0.0));
    float c = euv_hash(i + float2(0.0, 1.0));
    float d = euv_hash(i + float2(1.0, 1.0));
    return lerp(lerp(a, b, u.x), lerp(c, d, u.x), u.y);
}
float euv_cloud_fbm(float2 p, int octs) {
    float val = 0.0;
    float amp = 0.54;
    float2 q = p;
    [unroll]
    for (int i = 0; i < 4; ++i) {
        if (i >= octs) {
            break;
        }
        val += euv_noise(q) * amp;
        q = float2(q.x * 1.92 - q.y * 0.58 + 3.1, q.x * 0.58 + q.y * 1.92 - 1.7);
        amp *= 0.50;
    }
    return saturate(val);
}
float3 euv_sky(float3 ray, float3 sun_dir, float sim_time, bool high_detail) {
    float ry = max(ray.y, 0.0);
    float sdot = saturate(dot(ray, sun_dir));
    float sp2 = sdot * sdot;
    float sp4 = sp2 * sp2;
    float sp16 = sp4 * sp4 * sp4 * sp4;
    float sp64 = sp16 * sp16 * sp16 * sp16;
    float sun_az_glow = pow(saturate(dot(normalize(float2(ray.x, ray.z)), normalize(float2(sun_dir.x, sun_dir.z)))), 4.0);
    float disk = smoothstep(0.9990, 0.99965, sdot);
    float sky_t = smoothstep(0.0, 0.55, ry);
    float3 horiz = float3(0.22, 0.17, 0.20) + float3(0.95, 0.52, 0.22) * sp16 + float3(1.5, 1.08, 0.62) * sp64;
    float3 zenith = float3(0.012, 0.024, 0.050);
    float3 base_sky = lerp(horiz, zenith, sky_t);
    float strat_y = pow(ry, 0.62) * 3.95;
    float2 base_c = float2(ray.x * (1.68 + 0.42 * (1.0 - min(ry, 1.0))) + sim_time * 0.015, strat_y * 2.28 + sim_time * 0.007);
    float warp_a = euv_noise(base_c * float2(0.62, 0.72) + float2(3.1, -1.4));
    float warp_b = high_detail ? euv_noise(base_c * float2(1.60, 1.85) + float2(-2.3, 5.7)) : 0.5;
    float2 c_uv = base_c + float2((warp_a - 0.5) * 1.15 + (warp_b - 0.5) * 0.42, (warp_a - 0.5) * 0.66 - (warp_b - 0.5) * 0.24);
    float cloud_raw = euv_cloud_fbm(c_uv, high_detail ? 4 : 2);
    float billow = 0.0;
    float wisp_ridge = 0.0;
    if (high_detail) {
        float g1 = euv_noise(c_uv * float2(3.10, 4.40) + float2(8.4, -3.9));
        float r_raw = 1.0 - abs(euv_noise(c_uv * float2(5.2, 8.4) + float2(1.9, -2.6)) * 2.0 - 1.0);
        billow = g1 * 0.16;
        wisp_ridge = r_raw * r_raw * 0.13;
    }
    float cloud_field = high_detail ? saturate(cloud_raw * 0.78 + billow + wisp_ridge) : saturate(cloud_raw * 0.80);
    float overhead = smoothstep(0.035, 0.24, ry);
    float clearing = sun_az_glow * exp(-ry * 7.2) * 0.58;
    float cloud_cov = smoothstep(0.24, 0.66, cloud_field + overhead * 0.36 - clearing);
    float cloud_dark = (0.54 + 0.42 * overhead) * cloud_cov;
    float rim_sample = high_detail ? euv_cloud_fbm(c_uv + float2(sun_dir.x * 0.32, 0.18), 2) : (cloud_field * 0.90);
    float edge_lacy = 1.0 - abs(cloud_cov * 2.0 - 1.0);
    float sun_lit_edge = (saturate((cloud_field - rim_sample) * 3.5 + 0.14) + edge_lacy * edge_lacy * 0.42) * (0.16 + 0.84 * sun_az_glow) * (1.0 - overhead * 0.60);
    float wisp_tex = high_detail ? ((cloud_field - 0.5) * 0.058 + wisp_ridge * 0.18) : 0.0;
    float3 cloud_col = high_detail
        ? max(float3(0.005, 0.009, 0.016), float3(0.010, 0.016, 0.026) + float3(0.042, 0.052, 0.072) * (1.0 - cloud_dark) + float3(0.90, 1.06, 1.24) * wisp_tex + float3(0.86 + 0.58 * sp4, 0.60 + 0.38 * sp4, 0.32 + 0.16 * sp4) * sun_lit_edge)
        : (float3(0.003, 0.018, 0.036) + float3(0.015, 0.056, 0.094) * (1.0 - cloud_dark) + float3(0.40 + 0.28 * sp4, 0.34 + 0.22 * sp4, 0.26 + 0.15 * sp4) * sun_lit_edge);
    float cloud_alpha = clamp(cloud_cov * (0.74 + 0.24 * overhead), 0.0, 0.98);
    float3 sky = lerp(base_sky, cloud_col, cloud_alpha);
    if (high_detail) {
        sky += float3(4.5, 3.6, 2.5) * disk;
    } else if (sdot > 0.988) {
        sky += float3(1.20, 0.98, 0.66) * (sp64 * sp64 * 1.25);
    }
    return sky;
}
float4 OceanPS(FsOut input) : SV_TARGET {
    float2 v_uv = input.uv;
    float sim_time = u_time_agit_hor_aspect.x;
    float agitation = max(u_time_agit_hor_aspect.y, 1.0);
    float horizon_v = u_time_agit_hor_aspect.z;
    float aspect = max(u_time_agit_hor_aspect.w, 0.25);
    float roll_cos = u_roll_boat_uv.x;
    float roll_sin = u_roll_boat_uv.y;
    float2 boat_uv = u_roll_boat_uv.zw;
    float3 sun_dir = normalize(u_sun_dir_wake.xyz);
    float wake_active = u_sun_dir_wake.w;
    float raw_dx = (v_uv.x - 0.5) * 2.0 * aspect;
    float raw_dy = (horizon_v - v_uv.y) * 2.0;
    float rx_u = raw_dx * roll_cos + raw_dy * roll_sin;
    float ry_u = -raw_dx * roll_sin + raw_dy * roll_cos;
    float3 ray = normalize(float3(rx_u, ry_u, 1.62));
    float neg_ry_raw = max(-ray.y, 0.0024);
    float2 wp_grad_ref = ray.xz * clamp(1.42 / neg_ry_raw, 0.6, 240.0);
    float pixel_foot_fw = clamp(length(fwidth(wp_grad_ref)) * 0.68, 0.0, 8.0);
    float3 hdr;
    if (ray.y >= 0.0) {
        hdr = euv_sky(ray, sun_dir, sim_time, true);
    } else {
        float neg_ry = neg_ry_raw;
        float dist = clamp(1.42 / neg_ry, 0.6, 240.0);
        float2 wp0 = ray.xz * dist;
        if (dist < 16.0) {
            float ph0 = dot(wp0, float2(0.18, 0.984)) * 0.62 + sim_time * 0.88;
            float h_p = 0.230 * agitation * (exp(-(1.0 - sin(ph0))) - 0.40);
            dist = clamp((1.42 - h_p) / neg_ry, 0.6, 240.0);
            wp0 = ray.xz * dist;
        }
        float pixel_foot = max(pixel_foot_fw, dist * 0.0012);
        static const float4 waves[8] = {
            float4(0.18, 0.984, 0.62, 0.230),
            float4(-0.36, 0.933, 1.08, 0.160),
            float4(0.52, 0.854, 1.88, 0.098),
            float4(-0.60, 0.800, 3.10, 0.062),
            float4(0.46, 0.888, 5.15, 0.038),
            float4(-0.68, 0.733, 8.40, 0.024),
            float4(0.74, 0.673, 13.80, 0.015),
            float4(-0.76, 0.650, 22.40, 0.009)
        };
        static const float speeds[8] = { 0.88, 1.18, 1.62, 2.08, 2.62, 3.18, 3.85, 4.65 };
        float2 wp = wp0;
        float h = 0.0;
        float2 grad = float2(0.0, 0.0);
        float crest_acc = 0.0;
        for (int wi = 0; wi < 8; ++wi) {
            float freq = waves[wi].z;
            float aa_arg = pixel_foot * freq * 0.62;
            if (aa_arg > 3.6) {
                break;
            }
            float aa_w = 1.0 / (1.0 + aa_arg * aa_arg);
            float amp = waves[wi].w * agitation;
            float ph = dot(wp, waves[wi].xy) * freq + sim_time * speeds[wi];
            float sp = sin(ph);
            float cp = cos(ph);
            float sharp_e = exp(-(1.0 - sp));
            h += amp * (sharp_e - 0.40) * aa_w;
            float slope = amp * freq * sharp_e * cp * aa_w;
            grad += waves[wi].xy * slope;
            crest_acc += sharp_e * amp;
            wp += waves[wi].xy * (cp * amp * 0.92 * aa_w);
        }
        float near_steep = 1.0 + 0.48 * exp(-dist * 0.082);
        grad = float2(grad.x * near_steep, grad.y * near_steep * 1.14);
        if (pixel_foot < 0.28) {
            float cap_aa = 1.0 / (1.0 + (pixel_foot * 15.0) * (pixel_foot * 15.0));
            float c1 = cos(wp0.x * 16.5 + wp0.y * 26.0 + sim_time * 3.8) * 0.068 * cap_aa * agitation;
            float c2 = cos(-wp0.x * 22.0 + wp0.y * 31.0 + sim_time * 4.7) * 0.052 * cap_aa * agitation;
            grad += float2(c1 * 0.56 - c2 * 0.62, c1 * 0.82 + c2 * 0.78);
        }
        float wake_foam = 0.0;
        if (wake_active > 0.5) {
            float4 wk = WakeTex.SampleLevel(LinearSampler, v_uv, 0.0);
            float2 flow = clamp((wk.rg - float2(0.5, 0.5)) * 4.0 * 0.22, float2(-0.20, -0.20), float2(0.20, 0.20));
            grad += flow;
            wake_foam = wk.b;
        }
        float2 raw_bd = float2((v_uv.x - boat_uv.x) * aspect, v_uv.y - boat_uv.y);
        float2 rot_bd = float2(raw_bd.x * roll_cos - raw_bd.y * roll_sin, raw_bd.x * roll_sin + raw_bd.y * roll_cos);
        float2 boat_local = float2(rot_bd.x / 0.145, rot_bd.y / 0.036);
        float boat_ring_d2 = dot(boat_local, boat_local);
        if (boat_ring_d2 > 0.30 && boat_ring_d2 < 12.8) {
            float r_hull = sqrt(boat_ring_d2);
            float rip_env = exp(-max(r_hull - 0.85, 0.0) * 1.08) * smoothstep(0.55, 0.92, r_hull);
            float rip_wave = cos(r_hull * 16.5 - sim_time * 4.2) * 0.36 * rip_env;
            float inv_rh = 1.0 / max(r_hull, 0.1);
            grad += float2(boat_local.x * inv_rh * rip_wave, boat_local.y * inv_rh * rip_wave * 1.38);
        }
        float3 norm = normalize(float3(-grad.x, 1.0, -grad.y));
        float3 view_dir = -ray;
        float ndv = clamp(dot(norm, view_dir), 0.002, 1.0);
        float fresnel = clamp(0.0204 + 0.9796 * pow(1.0 - ndv, 5.0), 0.022, 0.88);
        float3 refl_dir = reflect(ray, norm);
        refl_dir.y = max(refl_dir.y, 0.006);
        float3 sky_refl = euv_sky(normalize(refl_dir), sun_dir, sim_time, false);
        float3 half_vec = normalize(view_dir + sun_dir);
        float ndh = max(dot(norm, half_vec), 0.0);
        float d1 = ndh * ndh * (0.00018 - 1.0) + 1.0;
        float ggx_tight = min(0.00018 / (3.14159265 * d1 * d1), 28.0);
        float d2 = ndh * ndh * (0.00036 - 1.0) + 1.0;
        float ggx_mid = min(0.00036 / (3.14159265 * d2 * d2), 5.2);
        float glint = smoothstep(0.982, 0.9985, ndh);
        float sparkle_boost = 0.86 + 0.52 * smoothstep(2.5, 24.0, dist);
        float3 spec = float3(1.18, 1.02, 0.80) * ((ggx_tight * 0.52 + ggx_mid * 0.10 + glint * 0.48) * sparkle_boost);
        float sss = saturate(h * 1.45 + 0.16) * exp(-dist * 0.048) * (0.35 + 0.65 * pow(saturate(dot(-view_dir, sun_dir)), 3.0));
        float3 deep_body = float3(0.002, 0.046, 0.078) + float3(0.008, 0.34, 0.39) * sss;
        float refl_weight = clamp(fresnel * 0.58 + 0.022, 0.022, 0.70);
        hdr = lerp(deep_body, sky_refl, refl_weight) + spec;
        if (rot_bd.y > -0.01 && rot_bd.y < 0.24 && abs(rot_bd.x) < 0.22) {
            float ripple = sin(rot_bd.y * 95.0 - sim_time * 4.5 + grad.x * 6.0) * 0.012;
            float rx_b = abs(rot_bd.x + ripple);
            float tri_mask = smoothstep(0.14, 0.02, rx_b + max(rot_bd.y, 0.0) * 0.55) * (1.0 - max(rot_bd.y, 0.0) / 0.24);
            hdr = lerp(hdr, float3(0.55, 0.52, 0.48), tri_mask * 0.34);
        }
        float crest_norm = crest_acc / max(agitation, 1.0);
        float steep_foam = smoothstep(0.44, 0.62, crest_norm) * saturate(agitation - 1.02);
        float total_foam = clamp(steep_foam * 0.45 + wake_foam * 0.28, 0.0, 0.54);
        hdr = lerp(hdr, float3(0.78, 0.90, 0.96), total_foam);
        if (boat_ring_d2 < 4.5) {
            if (boat_ring_d2 < 1.12) {
                float contact_ao = (1.0 - smoothstep(0.18, 1.06, boat_ring_d2)) * 0.44;
                hdr *= float3(1.0 - contact_ao, 1.0 - contact_ao * 0.82, 1.0 - contact_ao * 0.72);
            }
            float foam_ny = boat_local.y - 0.16;
            float foam_d2 = boat_local.x * boat_local.x * 1.16 + foam_ny * foam_ny * 1.08;
            float rim_band = smoothstep(0.42, 0.82, foam_d2) * (1.0 - smoothstep(0.88, 1.54, foam_d2)) * smoothstep(-0.45, 0.24, boat_local.y);
            float aft_wake = smoothstep(0.22, 0.82, boat_local.x) * (1.0 - smoothstep(0.88, 1.62, boat_local.x)) * (1.0 - smoothstep(0.18, 1.20, abs(boat_local.y - 0.26))) * 0.46;
            float collar_mask = saturate(rim_band + aft_wake);
            if (collar_mask > 0.02) {
                float lacy_a = euv_noise(wp0 * 8.2 + float2(2.3, -1.7));
                float lacy_b = euv_noise(wp0 * 21.0 + float2(-sim_time * 0.85, 4.1));
                float flecks = euv_noise(wp0 * 42.0 + float2(7.1, -sim_time * 1.35));
                float foam_pat = smoothstep(0.46, 0.78, lacy_a * 0.42 + lacy_b * 0.36 + flecks * 0.22);
                float spray_dots = smoothstep(0.74, 0.88, flecks) * rim_band * 0.72;
                float hull_foam = clamp(collar_mask * foam_pat * 0.78 + spray_dots, 0.0, 0.86);
                hdr = lerp(hdr, float3(0.92, 0.97, 1.0), hull_foam);
            }
        }
        float horiz_fog = exp(-neg_ry * 38.0);
        if (horiz_fog > 0.01) {
            float3 fog_col = euv_sky(normalize(float3(ray.x, 0.01, ray.z)), sun_dir, sim_time, false);
            hdr = lerp(hdr, fog_col, clamp(horiz_fog * 0.82, 0.0, 0.88));
        }
    }
    return float4(euv_aces(hdr), 1.0);
}
"#;

/// Hardware HLSL SM 5.0 origami paper boat overlay shader reading structured `GpuOceanBoatVertex` records.
pub(crate) const HLSL_SCENE_BOAT_SHADER: &str = r#"
struct BoatVert {
    float4 pos_ndc;
    float4 color;
};
StructuredBuffer<BoatVert> BoatVerts : register(t0);
struct BoatOut {
    float4 pos : SV_POSITION;
    float4 color : COLOR0;
};
BoatOut BoatVS(uint vid : SV_VertexID) {
    BoatVert v = BoatVerts[vid];
    BoatOut o;
    o.pos = float4(v.pos_ndc.xy, 0.0, 1.0);
    o.color = v.color;
    return o;
}
float4 BoatPS(BoatOut input) : SV_TARGET {
    return input.color;
}
"#;

/// Hardware HLSL SM 5.0 flagship 3D sky and instanced PBR open-world shader with analytical ray-traced Fresnel reflections, clearcoat, contact AO, multi-bounce GI, and volumetric haze.
pub(crate) const HLSL_SCENE_3D_SHADER: &str = r#"
cbuffer World3dUniforms : register(b0) {
    float4 vp_c0;
    float4 vp_c1;
    float4 vp_c2;
    float4 vp_c3;
    float4 u_camera_pos;
    float4 u_sun_dir_fog;
    float4 u_sun_color_ambient;
    float4 u_sky_horizon_tod;
    float4 u_sky_zenith_aspect;
    uint4 u_draw_offsets;
};
struct World3dVert {
    float4 pos;
    float4 norm;
    float4 submat;
};
struct World3dInst {
    float4 m0;
    float4 m1;
    float4 m2;
    float4 m3;
    float4 albedo_met;
    float4 emissive_rough;
};
StructuredBuffer<World3dVert> Verts : register(t0);
StructuredBuffer<World3dInst> Insts : register(t1);
struct SkyOut {
    float4 pos : SV_POSITION;
    float2 uv : TEXCOORD0;
};
SkyOut SceneFsVS(uint vid : SV_VertexID) {
    float2 p = float2((vid == 1u) ? 3.0 : -1.0, (vid == 2u) ? 3.0 : -1.0);
    SkyOut o;
    o.pos = float4(p, 0.0, 1.0);
    o.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}
float3 euv_aces(float3 hdr) {
    float3 x = max(hdr, float3(0.0, 0.0, 0.0));
    float3 num = x * (2.51 * x + 0.03);
    float3 den = x * (2.43 * x + 0.59) + 0.14;
    return pow(clamp(num / max(den, float3(0.0001, 0.0001, 0.0001)), float3(0.0, 0.0, 0.0), float3(1.0, 1.0, 1.0)), float3(1.0 / 2.2, 1.0 / 2.2, 1.0 / 2.2));
}
float euv_hash(float2 cell) {
    float2 p = frac(cell * float2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return frac((p.x + p.y) * p.x);
}
float euv_noise(float2 p) {
    float2 i = floor(p);
    float2 f = frac(p);
    float2 u = f * f * (3.0 - 2.0 * f);
    float a = euv_hash(i);
    float b = euv_hash(i + float2(1.0, 0.0));
    float c = euv_hash(i + float2(0.0, 1.0));
    float d = euv_hash(i + float2(1.0, 1.0));
    return lerp(lerp(a, b, u.x), lerp(c, d, u.x), u.y);
}
float4 Sky3dPS(SkyOut input) : SV_TARGET {
    float sky_t = saturate(1.0 - input.uv.y * 1.15);
    float3 col = lerp(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, smoothstep(0.0, 0.85, sky_t));
    float sun_glow = pow(saturate(1.0 - abs(input.uv.x - 0.55) * 1.6) * saturate(1.0 - abs(input.uv.y - 0.34) * 2.2), 3.0);
    col += u_sun_color_ambient.rgb * sun_glow * 0.45;
    return float4(euv_aces(col * u_camera_pos.w), 1.0);
}
struct MeshOut {
    float4 pos : SV_POSITION;
    float3 world_pos : TEXCOORD0;
    float3 world_norm : TEXCOORD1;
    float4 base_met : TEXCOORD2;
    float4 emissive_rough : TEXCOORD3;
    float2 modes : TEXCOORD4;
};
MeshOut Mesh3dVS(uint vid : SV_VertexID, uint iid : SV_InstanceID) {
    World3dVert v = Verts[u_draw_offsets.x + vid];
    World3dInst inst = Insts[u_draw_offsets.y + iid];
    float detail_mode = inst.m3.w;
    float4 wp = inst.m0 * v.pos.x + inst.m1 * v.pos.y + inst.m2 * v.pos.z + float4(inst.m3.xyz, 1.0);
    float4 clip_p = vp_c0 * wp.x + vp_c1 * wp.y + vp_c2 * wp.z + vp_c3 * wp.w;
    clip_p.z = clip_p.z * 0.5 + clip_p.w * 0.5;
    float3 c0 = inst.m0.xyz;
    float3 c1 = inst.m1.xyz;
    float3 c2 = inst.m2.xyz;
    float3 cof0 = cross(c1, c2);
    float3 cof1 = cross(c2, c0);
    float3 cof2 = cross(c0, c1);
    MeshOut o;
    o.pos = clip_p;
    o.world_pos = wp.xyz;
    o.world_norm = normalize(cof0 * v.norm.x + cof1 * v.norm.y + cof2 * v.norm.z);
    o.base_met = (v.submat.w > 0.5)
        ? float4(v.submat.rgb, inst.albedo_met.w)
        : float4(inst.albedo_met.rgb * v.submat.rgb, inst.albedo_met.w);
    o.emissive_rough = inst.emissive_rough;
    o.modes = float2(v.submat.w, detail_mode);
    return o;
}
float4 Mesh3dPS(MeshOut input) : SV_TARGET {
    float3 v_world_pos = input.world_pos;
    float3 norm = normalize(input.world_norm);
    float3 view_dir = normalize(u_camera_pos.xyz - v_world_pos);
    float3 sun_dir = normalize(u_sun_dir_fog.xyz);
    float dist = length(u_camera_pos.xyz - v_world_pos);
    float fw_pos = length(fwidth(v_world_pos));
    float fw_xz = length(fwidth(v_world_pos.xz));
    float3 base_col = input.base_met.rgb;
    float metallic = saturate(input.base_met.w);
    float roughness = clamp(input.emissive_rough.w, 0.05, 1.0);
    float submat_mode = input.modes.x;
    float detail_mode = input.modes.y;
    float3 emissive = (submat_mode > 1.5) ? base_col * 1.15 : input.emissive_rough.rgb;
    float env_boost = 0.85;
    if (detail_mode > 0.5 && detail_mode < 1.5 && norm.y > 0.82) {
        float wpx = v_world_pos.x;
        float wpz = v_world_pos.z;
        float abs_x = abs(wpx);
        float edge_aa = clamp(fw_xz * 0.9, 0.035, 0.36);
        float curb_w = smoothstep(9.9 - edge_aa, 9.9 + edge_aa, abs_x);
        float walk_w = smoothstep(10.6 - edge_aa, 10.6 + edge_aa, abs_x);
        float micro_fade = 1.0 - smoothstep(22.0, 70.0, dist);
        float grain_n = euv_hash(floor(float2(wpx * 4.3, wpz * 4.3))) - 0.5;
        float om_curb = 1.0 - curb_w;
        float inner_lin = 1.0 - saturate(abs(abs_x - 3.65) * 0.85);
        float outer_lin = 1.0 - saturate(abs(abs_x - 6.85) * 0.95);
        float tire_wear = saturate(inner_lin * inner_lin + outer_lin * outer_lin) * om_curb;
        float gutter_band = (1.0 - saturate(abs(abs_x - 9.75) * 2.8)) * om_curb;
        float puddle_fade = 1.0 - smoothstep(48.0, 120.0, dist);
        float p_coarse = euv_noise(float2(wpx * 0.14 + 3.1, wpz * 0.08 - 1.7));
        float p_fine = euv_noise(float2(wpx * 0.38 - 5.4, wpz * 0.24 + 2.9));
        float center_crown = (1.0 - saturate(abs_x * 0.65)) * om_curb;
        float puddle_raw = p_coarse * 0.66 + p_fine * 0.34 + tire_wear * 0.14 + gutter_band * 0.16 - center_crown * 0.24;
        float puddle = smoothstep(0.44, 0.90, puddle_raw) * om_curb * puddle_fade;
        float tarmac_scale = (1.0 + grain_n * 0.24 * micro_fade * (1.0 - puddle)) * (1.0 - 0.14 * tire_wear) * (1.0 - 0.38 * puddle) * (1.0 - 0.30 * gutter_band);
        float3 road_col = base_col * tarmac_scale;
        float yellow_w = (1.0 - smoothstep(0.085 - edge_aa, 0.085 + edge_aa, abs(abs_x - 0.22))) * om_curb;
        if (yellow_w > 0.01) {
            float pv = (1.0 - 0.14 * puddle) * (0.92 + grain_n * 0.14 * micro_fade);
            road_col = lerp(road_col, float3(0.88, 0.62, 0.10) * pv, yellow_w * 0.94);
        }
        float dash_on = (frac(wpz * 0.125) < 0.42) ? 1.0 : 0.0;
        float lane_w = (1.0 - smoothstep(0.085 - edge_aa, 0.085 + edge_aa, abs(abs_x - 4.65))) * dash_on * om_curb;
        float shoulder_w = (1.0 - smoothstep(0.10 - edge_aa, 0.10 + edge_aa, abs(abs_x - 8.95))) * om_curb;
        float cross_cell = (wpz + 18.0) - 40.0 * floor((wpz + 18.0) / 40.0) - 20.0;
        float cross_w = (abs(cross_cell) < 1.80 && abs_x < 8.40 && abs_x > 0.55 && frac(wpx * 0.85) < 0.50) ? (0.85 * om_curb) : 0.0;
        float white_w = max(max(shoulder_w, lane_w), cross_w);
        if (white_w > 0.01) {
            float pv = (1.0 - 0.16 * puddle) * (0.90 + grain_n * 0.12 * micro_fade);
            road_col = lerp(road_col, float3(0.78, 0.81, 0.86) * pv, white_w * 0.90);
        }
        float3 curb_col = float3(0.36, 0.38, 0.42) * (1.0 + grain_n * 0.10 * micro_fade);
        float tile_seam = (frac(wpx * 0.45) < 0.045 || frac(wpz * 0.45) < 0.045) ? 0.72 : 1.0;
        float3 walk_col = float3(0.24, 0.26, 0.30) * tile_seam * (1.0 + grain_n * 0.10 * micro_fade);
        base_col = lerp(lerp(road_col, curb_col, curb_w), walk_col, walk_w);
        roughness = lerp(lerp(roughness, 0.06, puddle), 0.78, walk_w);
        env_boost = lerp(0.85, 1.85, puddle);
    } else if (detail_mode > 1.5 && detail_mode < 2.5 && abs(norm.y) < 0.35 && submat_mode < 0.5) {
        float u_coord = (abs(norm.x) > abs(norm.z)) ? v_world_pos.z : v_world_pos.x;
        float world_y = v_world_pos.y;
        float dist_fade = 1.0 - smoothstep(130.0, 320.0, dist);
        float px_sz = max(fw_pos * 0.75, dist * 0.0022);
        if (world_y < 3.45) {
            float su_s = u_coord * 0.26;
            float fx_s = frac(su_s);
            float fy_s = saturate(world_y / 3.45);
            float pane_w = smoothstep(0.08, 0.14, fx_s) * (1.0 - smoothstep(0.86, 0.92, fx_s)) * smoothstep(0.14, 0.22, fy_s) * (1.0 - smoothstep(0.86, 0.92, fy_s)) * dist_fade;
            float sh = euv_hash(float2(floor(su_s), 7.0));
            float3 shop_glow = (sh < 0.40) ? float3(1.18, 0.78, 0.36) : ((sh < 0.62) ? float3(0.28, 0.88, 1.18) : ((sh < 0.80) ? float3(1.12, 0.32, 0.68) : float3(0.0, 0.0, 0.0)));
            base_col = lerp(base_col * 0.64, base_col * 0.40, pane_w);
            emissive += shop_glow * (pane_w * (0.55 + 0.55 * (1.0 - fy_s)) * 0.92);
            roughness = lerp(roughness, 0.12, pane_w);
        } else {
            float su = u_coord * 0.48;
            float sy = world_y * 0.33;
            float fx_win = frac(su);
            float fy_win = frac(sy);
            float aa_u = clamp(px_sz * 0.48, 0.018, 0.32);
            float aa_v = clamp(px_sz * 0.33, 0.018, 0.32);
            float pane_u = smoothstep(0.14 - aa_u, 0.14 + aa_u, fx_win) * (1.0 - smoothstep(0.86 - aa_u, 0.86 + aa_u, fx_win));
            float pane_v = smoothstep(0.18 - aa_v, 0.18 + aa_v, fy_win) * (1.0 - smoothstep(0.84 - aa_v, 0.84 + aa_v, fy_win));
            float pane_w = saturate(pane_u * pane_v * dist_fade);
            float spandrel = (fy_win < 0.14 || fy_win > 0.88) ? 0.70 : 0.84;
            float3 wall_base = base_col * spandrel;
            float ch = euv_hash(float2(floor(su), floor(sy)));
            float room_lvl = 0.68 + frac(ch * 17.3) * 0.45;
            float blind_grad = clamp(0.48 + 0.66 * (1.0 - fy_win), 0.38, 1.14);
            float r_scale = pane_w * room_lvl * blind_grad;
            if (ch < 0.22) {
                base_col = lerp(wall_base, base_col * 0.86, pane_w);
                emissive += float3(1.24, 0.86, 0.42) * r_scale;
            } else if (ch < 0.33) {
                base_col = lerp(wall_base, base_col * 0.84, pane_w);
                emissive += float3(0.28, 0.86, 1.24) * r_scale;
            } else if (ch < 0.42) {
                base_col = lerp(wall_base, base_col * 0.88, pane_w);
                emissive += float3(0.96, 0.94, 0.88) * (r_scale * 0.82);
            } else if (ch < 0.50) {
                base_col = lerp(wall_base, base_col * 0.84, pane_w);
                emissive += float3(1.06, 0.34, 0.72) * (r_scale * 0.86);
            } else {
                float dark_g = clamp(0.36 + 0.22 * fy_win, 0.32, 0.62);
                base_col = lerp(wall_base, base_col * dark_g, pane_w);
            }
            roughness = lerp(roughness, 0.10, pane_w);
            env_boost = lerp(0.85, 1.45, pane_w);
        }
    } else if (detail_mode > 2.5 && norm.y > 0.80) {
        float2 wp = v_world_pos.xz;
        float aa_w = 1.0 / (1.0 + fw_xz * 0.85);
        float w_a = cos(wp.x * 0.42 + wp.y * 0.64 + u_sky_horizon_tod.w * 2.4) * 0.08 * aa_w;
        float w_b = cos(-wp.x * 0.78 + wp.y * 0.52 + u_sky_horizon_tod.w * 3.1) * 0.06 * aa_w;
        norm = normalize(float3(w_a - w_b, 1.0, w_a + w_b));
        base_col = float3(0.015, 0.095, 0.145);
        roughness = 0.08;
        metallic = 0.02;
        env_boost = 1.65;
    }
    float3 half_vec = normalize(view_dir + sun_dir);
    float ndl = max(dot(norm, sun_dir), 0.0);
    float ndv = max(dot(norm, view_dir), 0.002);
    float ndh = max(dot(norm, half_vec), 0.0);
    float hdv = max(dot(half_vec, view_dir), 0.0);
    float a2 = roughness * roughness * roughness * roughness;
    float d_den = ndh * ndh * (a2 - 1.0) + 1.0;
    float ndf = a2 / max(3.14159265 * d_den * d_den, 0.0001);
    float3 f0 = lerp(float3(0.04, 0.04, 0.04), base_col, metallic);
    float3 fresnel = f0 + (float3(1.0, 1.0, 1.0) - f0) * pow(1.0 - hdv, 5.0);
    float k_g = (roughness + 1.0);
    k_g = (k_g * k_g) * 0.125;
    float g_v = ndv / (ndv * (1.0 - k_g) + k_g);
    float g_l = ndl / (ndl * (1.0 - k_g) + k_g);
    float3 spec = (ndf * g_v * g_l * fresnel) / max(4.0 * ndv * ndl, 0.001);
    float clearcoat = (metallic > 0.30 || roughness < 0.22) ? 0.55 : 0.0;
    if (clearcoat > 0.0) {
        float cc_den = ndh * ndh * (0.004 - 1.0) + 1.0;
        float cc_ndf = 0.004 / max(3.14159265 * cc_den * cc_den, 0.0001);
        float cc_f = 0.04 + 0.96 * pow(1.0 - hdv, 5.0);
        float cc_val = cc_ndf * cc_f * clearcoat * 0.32;
        spec += float3(cc_val, cc_val, cc_val);
    }
    float canyon_shadow = 1.0 - smoothstep(10.5, 22.0, abs(v_world_pos.x)) * (1.0 - smoothstep(0.0, 14.0, v_world_pos.y)) * 0.38;
    float contact_ao = (detail_mode > 0.5 && detail_mode < 1.5)
        ? (0.76 + 0.24 * (1.0 - smoothstep(9.2, 13.5, abs(v_world_pos.x)) * 0.45))
        : (0.70 + 0.30 * smoothstep(0.0, 2.4, v_world_pos.y));
    float3 kd = (float3(1.0, 1.0, 1.0) - fresnel) * (1.0 - metallic);
    float3 direct = (kd * base_col / 3.14159265 + spec) * u_sun_color_ambient.rgb * (ndl * 1.48 * canyon_shadow);
    float3 refl_dir = reflect(-view_dir, norm);
    float refl_y = saturate(refl_dir.y * 0.5 + 0.5);
    float3 env_refl = lerp(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, refl_y);
    float sun_refl = pow(max(dot(refl_dir, sun_dir), 0.0), lerp(96.0, 12.0, roughness));
    env_refl += u_sun_color_ambient.rgb * sun_refl * (1.35 - roughness * 0.9);
    float facade_refl_band = smoothstep(0.18, 0.85, abs(refl_dir.x)) * (1.0 - smoothstep(0.05, 0.58, abs(refl_dir.y)));
    if (facade_refl_band > 0.01 && (env_boost > 1.05 || metallic > 0.30 || roughness < 0.28)) {
        float win_u = v_world_pos.z * 0.22 + refl_dir.z * 6.0;
        float win_v = refl_dir.y * 9.0 + v_world_pos.y * 0.18;
        float win_h = euv_hash(floor(float2(win_u, win_v)));
        float3 win_col = (win_h < 0.35) ? float3(1.15, 0.78, 0.38) : ((win_h < 0.62) ? float3(0.28, 0.86, 1.20) : ((win_h < 0.80) ? float3(1.05, 0.32, 0.70) : float3(0.12, 0.16, 0.24)));
        float win_grid = smoothstep(0.12, 0.28, frac(win_u)) * (1.0 - smoothstep(0.72, 0.88, frac(win_u)));
        env_refl += win_col * (facade_refl_band * win_grid * (0.42 + 0.55 * (1.0 - roughness)));
    }
    float lamp_z = abs(frac((v_world_pos.z + 10.0) * 0.05) - 0.5) * 20.0;
    float lamp_x = abs(abs(v_world_pos.x) - 10.2);
    float lamp_pool = exp(-(lamp_x * lamp_x * 0.08 + lamp_z * lamp_z * 0.055)) * smoothstep(-0.2, 0.8, norm.y);
    float3 city_gi = (float3(0.26, 0.34, 0.52) * 0.18 + float3(1.05, 0.72, 0.36) * (lamp_pool * 0.52)) * (1.0 - smoothstep(14.0, 42.0, v_world_pos.y));
    float sky_w = norm.y * 0.5 + 0.5;
    float3 hemi = lerp(u_sky_horizon_tod.rgb * 0.44 + city_gi, u_sky_zenith_aspect.rgb * 0.92 + u_sky_horizon_tod.rgb * 0.36, sky_w);
    float one_minus_r = 1.0 - roughness;
    float3 f_env = f0 + (max(float3(one_minus_r, one_minus_r, one_minus_r), f0) - f0) * pow(1.0 - ndv, 5.0);
    float3 ambient = (base_col * (1.0 - metallic * 0.65) * hemi + env_refl * f_env * env_boost) * (0.46 + u_sun_color_ambient.w) * contact_ao;
    float3 hdr = direct + ambient + emissive;
    float fog_t = 1.0 - exp(-dist * u_sun_dir_fog.w);
    float sun_scatter = pow(max(dot(-view_dir, sun_dir), 0.0), 6.0);
    float3 fog_color = u_sky_horizon_tod.rgb + u_sun_color_ambient.rgb * (sun_scatter * 0.36);
    hdr = lerp(hdr, fog_color, clamp(fog_t, 0.0, 0.86));
    return float4(euv_aces(hdr * u_camera_pos.w), 1.0);
}
"#;
