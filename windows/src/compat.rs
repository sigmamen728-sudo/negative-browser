//! Cross-architecture (x86 32-bit / x64 / ARM64) and Windows 7-compatible Win32 shims.

use windows::{
    core::{s, w},
    Win32::{
        Foundation::HWND,
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
        UI::WindowsAndMessaging::{SetProcessDPIAware, WINDOW_LONG_PTR_INDEX},
    },
};

#[cfg(target_pointer_width = "64")]
pub unsafe fn set_window_long_ptr(hwnd: HWND, index: WINDOW_LONG_PTR_INDEX, value: isize) -> isize {
    windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(hwnd, index, value)
}

#[cfg(target_pointer_width = "32")]
pub unsafe fn set_window_long_ptr(hwnd: HWND, index: WINDOW_LONG_PTR_INDEX, value: isize) -> isize {
    windows::Win32::UI::WindowsAndMessaging::SetWindowLongW(hwnd, index, value as i32) as isize
}

#[cfg(target_pointer_width = "64")]
pub unsafe fn get_window_long_ptr(hwnd: HWND, index: WINDOW_LONG_PTR_INDEX) -> isize {
    windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, index)
}

#[cfg(target_pointer_width = "32")]
pub unsafe fn get_window_long_ptr(hwnd: HWND, index: WINDOW_LONG_PTR_INDEX) -> isize {
    windows::Win32::UI::WindowsAndMessaging::GetWindowLongW(hwnd, index) as isize
}

/// Returns window DPI via `GetDpiForWindow` on Windows 10 1607+, falling back to `96` on Windows 7/8.
pub unsafe fn dpi_for_window(hwnd: HWND) -> i32 {
    type GetDpiFn = unsafe extern "system" fn(HWND) -> u32;
    if let Ok(user32) = GetModuleHandleW(w!("user32.dll")) {
        if let Some(proc) = GetProcAddress(user32, s!("GetDpiForWindow")) {
            let f: GetDpiFn = std::mem::transmute(proc);
            let dpi = f(hwnd);
            if dpi >= 48 {
                return dpi as i32;
            }
        }
    }
    96
}

/// Enables Per-Monitor V2 DPI awareness on Windows 10 1703+, falling back to `SetProcessDPIAware` on Windows 7/8.
pub unsafe fn enable_dpi_awareness() {
    type SetDpiCtxFn = unsafe extern "system" fn(isize) -> i32;
    const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
    if let Ok(user32) = GetModuleHandleW(w!("user32.dll")) {
        if let Some(proc) = GetProcAddress(user32, s!("SetProcessDpiAwarenessContext")) {
            let f: SetDpiCtxFn = std::mem::transmute(proc);
            let _ = f(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            return;
        }
    }
    let _ = SetProcessDPIAware();
}
