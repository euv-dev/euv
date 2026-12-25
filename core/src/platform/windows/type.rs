#[cfg(target_os = "windows")]
use super::*;

/// Dynamic `ImmGetContext` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32Imm32GetContextEntryPointFn =
    unsafe extern "system" fn(window_hwnd: isize) -> isize;

/// Dynamic `ImmReleaseContext` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32Imm32ReleaseContextEntryPointFn =
    unsafe extern "system" fn(window_hwnd: isize, himc: isize) -> i32;

/// Dynamic `ImmSetCompositionWindow` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32ImmSetCompositionWindowFn =
    unsafe extern "system" fn(isize, *const Win32CompositionForm) -> i32;

/// Dynamic `ImmSetCandidateWindow` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32ImmSetCandidateWindowFn =
    unsafe extern "system" fn(isize, *const Win32CandidateForm) -> i32;

/// Dynamic `ImmSetCompositionFontW` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32ImmSetCompositionFontWFn =
    unsafe extern "system" fn(isize, *const Win32LogFontW) -> i32;

/// Dynamic `ImmGetCompositionStringW` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32ImmGetCompositionStringWFn =
    unsafe extern "system" fn(isize, u32, *mut c_void, u32) -> i32;

/// Dynamic `ImmNotifyIME` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32Imm32NotifyImeEntryPointFn =
    unsafe extern "system" fn(himc: isize, action: u32, index: u32, value: u32) -> i32;

/// COM `IUnknown::Release` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32ComUnknownReleaseVtableFn = unsafe extern "C" fn(*mut c_void) -> u32;

/// COM `IUnknown::QueryInterface` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32ComQueryInterfaceVtableFn =
    unsafe extern "system" fn(*mut c_void, *const [u8; 16], *mut *mut c_void) -> i32;

/// Dynamic `D3DCompile` HLSL shader compiler entry-point ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3dCompileEntryPointFn = unsafe extern "C" fn(
    *const c_void,
    usize,
    *const u8,
    *const c_void,
    *const c_void,
    *const u8,
    *const u8,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> i32;

/// COM `ID3DBlob::GetBufferPointer` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3dBlobGetBufferPointerVtableFn =
    unsafe extern "system" fn(*mut c_void) -> *mut c_void;

/// COM `ID3DBlob::GetBufferSize` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3dBlobGetBufferSizeVtableFn = unsafe extern "C" fn(*mut c_void) -> usize;

/// COM `ID3D11Device::CreateTexture2D` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateTexture2dVtableFn = unsafe extern "C" fn(
    *mut c_void,
    *const D3d11Texture2dDesc,
    *const D3d11SubresourceData,
    *mut *mut c_void,
) -> i32;

/// COM `ID3D11Device::CreateShaderResourceView` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateSrvVtableFn =
    unsafe extern "C" fn(*mut c_void, *mut c_void, *const D3d11SrvDesc, *mut *mut c_void) -> i32;

/// COM `IDXGISwapChain::GetBuffer` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiGetBufferVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, *const [u8; 16], *mut *mut c_void) -> i32;

/// COM `ID3D11Device::CreateRenderTargetView` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateRtvVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> i32;

/// Dynamic `D3D11CreateDevice` entry-point ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateDeviceEntryPointFn = unsafe extern "C" fn(
    *mut c_void,
    u32,
    isize,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> i32;

/// Dynamic `CreateDXGIFactory1` entry-point ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32CreateDxgiFactory1EntryPointFn =
    unsafe extern "system" fn(*const [u8; 16], *mut *mut c_void) -> i32;

/// COM `IDXGIFactory2::CreateSwapChainForHwnd` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiCreateSwapChainForHwndVtableFn = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    isize,
    *const DxgiSwapChainDesc1,
    *const c_void,
    *mut c_void,
    *mut *mut c_void,
) -> i32;

/// COM `IDXGISwapChain2::SetMaximumFrameLatency` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiSetMaximumFrameLatencyVtableFn =
    unsafe extern "system" fn(*mut c_void, u32) -> i32;

/// COM `IDXGISwapChain2::GetFrameLatencyWaitableObject` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiGetFrameLatencyWaitableVtableFn =
    unsafe extern "system" fn(*mut c_void) -> isize;

/// COM `ID3D11Device::CreateVertexShader` and `CreatePixelShader` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateShaderVtableFn =
    unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_void, *mut *mut c_void) -> i32;

/// COM `ID3D11Device::CreateBuffer` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateBufferVtableFn = unsafe extern "C" fn(
    *mut c_void,
    *const D3d11BufferDesc,
    *const D3d11SubresourceData,
    *mut *mut c_void,
) -> i32;

/// COM `ID3D11Device::CreateBlendState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateBlendStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *const D3d11BlendDesc, *mut *mut c_void) -> i32;

/// COM `ID3D11Device::CreateRasterizerState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateRasterizerStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *const D3d11RasterizerDesc, *mut *mut c_void) -> i32;

/// COM `ID3D11Device::CreateSamplerState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateSamplerStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *const D3d11SamplerDesc, *mut *mut c_void) -> i32;

/// COM `ID3D11DeviceContext::OMSetRenderTargets` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11OmSetRenderTargetsVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *mut c_void);

/// COM `IDXGISwapChain::ResizeBuffers` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiResizeBuffersVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32, u32) -> i32;

/// COM `ID3D11DeviceContext::UpdateSubresource` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11UpdateSubresourceVtableFn =
    unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *const c_void, *const c_void, u32, u32);

/// COM `ID3D11DeviceContext::Map` vtable method ABI signature (64-bit Windows ABI).
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11ContextMapVtableFn = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
    *mut D3d11MappedSubresource,
) -> i32;

/// COM `ID3D11DeviceContext::Unmap` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11ContextUnmapResourceVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32);

/// COM `ID3D11DeviceContext::ClearRenderTargetView` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11ClearRenderTargetViewVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const [f32; 4]);

/// COM `ID3D11DeviceContext::RSSetViewports` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11RsSetViewportsVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, *const D3d11Viewport);

/// COM `ID3D11DeviceContext::RSSetState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11RsSetRasterizerStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void);

/// COM `ID3D11DeviceContext::OMSetBlendState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11OmSetBlendStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const [f32; 4], u32);

/// COM `ID3D11DeviceContext::IASetPrimitiveTopology` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11IaSetPrimitiveTopologyVtableFn =
    unsafe extern "system" fn(*mut c_void, u32);

/// COM `ID3D11DeviceContext::VSSetShader` and `PSSetShader` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11SetStageShaderVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const *mut c_void, u32);

/// COM `ID3D11DeviceContext::VSSetConstantBuffers`, `VSSetShaderResources`, `PSSetShaderResources`, and `PSSetSamplers` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11SetStageBindingsVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void);

/// COM `ID3D11DeviceContext::RSSetScissorRects` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11RsSetScissorRectsVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, *const Win32Rect);

/// COM `ID3D11DeviceContext::Draw` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11ContextDrawVtableFn = unsafe extern "system" fn(*mut c_void, u32, u32);

/// COM `ID3D11Device::CreateDepthStencilView` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateDsvVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> i32;

/// COM `ID3D11Device::CreateDepthStencilState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11CreateDepthStencilStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *const D3d11DepthStencilDesc, *mut *mut c_void) -> i32;

/// COM `ID3D11DeviceContext::OMSetDepthStencilState` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11OmSetDepthStencilStateVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32);

/// COM `ID3D11DeviceContext::ClearDepthStencilView` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11ClearDepthStencilViewVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, f32, u8);

/// COM `IDXGIFactory5::CheckFeatureSupport` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiFactory5CheckFeatureSupportVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> i32;

/// COM `ID3D11DeviceContext::DrawInstanced` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32D3d11ContextDrawInstancedVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32);

/// COM `IDXGISwapChain::Present` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiSwapChainPresentVtableFn =
    unsafe extern "system" fn(*mut c_void, u32, u32) -> i32;

/// COM `IDXGISwapChain::GetFrameStatistics` vtable method ABI signature.
#[cfg(target_os = "windows")]
pub(crate) type Win32DxgiGetFrameStatisticsVtableFn =
    unsafe extern "system" fn(*mut c_void, *mut DxgiFrameStatistics) -> i32;

/// Dynamic `user32.dll!SetProcessDpiAwarenessContext` ABI signature (Win10 1703+).
#[cfg(target_os = "windows")]
pub(crate) type Win32SetProcessDpiAwarenessContextEntryPointFn =
    unsafe extern "system" fn(isize) -> i32;

/// Dynamic `shcore.dll!SetProcessDpiAwareness` ABI signature (Win8.1+).
#[cfg(target_os = "windows")]
pub(crate) type Win32ShcoreSetProcessDpiAwarenessEntryPointFn =
    unsafe extern "system" fn(i32) -> i32;

/// Dynamic `user32.dll!SetProcessDPIAware` ABI signature (WinVista+).
#[cfg(target_os = "windows")]
pub(crate) type Win32User32SetProcessDpiAwareLegacyEntryPointFn =
    unsafe extern "system" fn() -> i32;

/// Dynamic `user32.dll!GetDpiForWindow` ABI signature (Win10 1607+).
#[cfg(target_os = "windows")]
pub(crate) type Win32User32GetDpiForWindowDynamicEntryPointFn =
    unsafe extern "system" fn(isize) -> u32;

/// Dynamic `shcore.dll!GetDpiForMonitor` ABI signature (Win8.1+).
#[cfg(target_os = "windows")]
pub(crate) type Win32GetDpiForMonitorEntryPointFn =
    unsafe extern "system" fn(isize, i32, *mut u32, *mut u32) -> i32;
