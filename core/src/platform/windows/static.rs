use super::*;

/// Process-wide initialization guard enabling `timeBeginPeriod(1)` once on Windows.
pub(crate) static WIN32_HIGH_RES_TIMER_INIT: OnceLock<bool> = OnceLock::new();

/// Process-wide cached D3D12 / DXGI waitable swapchain & tearing capability probe.
pub(crate) static WIN32_DXGI_SWAPCHAIN_CONFIG: OnceLock<Win32DxgiSwapChainConfig> = OnceLock::new();

/// Process-wide dynamically loaded `dxgi.dll`, `d3d11.dll`, and `d3dcompiler_47.dll` symbol table.
pub(crate) static WIN32_D3D11_SYMS: OnceLock<Win32D3d11Syms> = OnceLock::new();

/// Process-wide dynamically loaded `imm32.dll` symbol table for native Windows IME positioning and composition.
pub(crate) static WIN32_IMM32_SYMS: OnceLock<Win32Imm32Syms> = OnceLock::new();

/// Process-wide cached `user32.dll!GetDpiForWindow` address (`0` when running on pre-Win10-1607).
pub(crate) static WIN32_GET_DPI_FOR_WINDOW_FN: OnceLock<usize> = OnceLock::new();

/// Process-wide cached `shcore.dll!GetDpiForMonitor` address (`0` when running on pre-Win8.1).
pub(crate) static WIN32_GET_DPI_FOR_MONITOR_FN: OnceLock<usize> = OnceLock::new();

/// Process-wide cached `dwmapi.dll!DwmSetWindowAttribute` address (`0` when unavailable).
pub(crate) static WIN32_DWM_SET_ATTR_FN: OnceLock<usize> = OnceLock::new();

thread_local! {
    /// Thread-local Win32 event queue populated synchronously by `win32_wnd_proc`.
    pub(crate) static WIN32_EVENT_QUEUE: RefCell<Vec<Win32QueuedEvent>> = const { RefCell::new(Vec::new()) };
    /// Thread-local cached high-resolution Win32 waitable timer handle breaking the 15.625ms sleep cap.
    pub(crate) static WIN32_WAITABLE_TIMER: Cell<isize> = const { Cell::new(0) };
    /// Thread-local pending UTF-16 high surrogate carried across consecutive Win32 `WM_CHAR` messages for supplementary-plane emoji.
    pub(crate) static WIN32_PENDING_HIGH_SURROGATE: Cell<Option<u16>> = const { Cell::new(None) };
    /// Thread-local active Win32 predefined `IDC_*` cursor resource identifier restored on `WM_SETCURSOR`.
    pub(crate) static WIN32_ACTIVE_CURSOR_ID: Cell<usize> = const { Cell::new(WIN32_IDC_ARROW) };
    /// Thread-local per-HWND cached GDI solid background brush table (`hwnd -> (colorref, hbrush)`) painted on `WM_ERASEBKGND`.
    pub(crate) static WIN32_WINDOW_BG_BRUSHES: RefCell<HashMap<isize, (u32, isize)>> = RefCell::new(HashMap::new());
}
