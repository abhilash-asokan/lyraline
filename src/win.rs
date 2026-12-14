//! Windows console plumbing: ANSI/UTF-8 output, raw key input, window size
//! and local time. Everything else in LyraLine speaks plain ANSI.

use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::Foundation::{FILETIME, HANDLE, SYSTEMTIME};
use windows_sys::Win32::System::Console::{
    GetConsoleMode, GetConsoleScreenBufferInfo, GetStdHandle, SetConsoleMode, SetConsoleOutputCP, CONSOLE_MODE,
    CONSOLE_SCREEN_BUFFER_INFO, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT,
    ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

/// Let the console interpret ANSI escapes and print UTF-8 (the glyphs, the art).
pub fn enable_vt() {
    unsafe {
        SetConsoleOutputCP(65001);
        for std in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            let h = GetStdHandle(std);
            let mut mode: CONSOLE_MODE = 0;
            if GetConsoleMode(h, &mut mode) != 0 {
                SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }
}

/// Visible window size in cells (columns, rows).
pub fn console_size() -> Option<(usize, usize)> {
    unsafe {
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info) == 0 {
            return None;
        }
        let w = info.srWindow.Right - info.srWindow.Left + 1;
        let h = info.srWindow.Bottom - info.srWindow.Top + 1;
        (w > 0 && h > 0).then_some((w as usize, h as usize))
    }
}

/// Key-at-a-time console input that arrives as ANSI sequences (arrows are
/// `ESC [ A`…), like a Unix tty in raw mode. Restores the mode on drop.
pub struct RawInput {
    handle: HANDLE,
    saved: CONSOLE_MODE,
}

impl RawInput {
    pub fn new(input: &std::fs::File) -> std::io::Result<RawInput> {
        let handle = input.as_raw_handle() as HANDLE;
        let mut saved: CONSOLE_MODE = 0;
        unsafe {
            if GetConsoleMode(handle, &mut saved) == 0 {
                return Err(std::io::Error::last_os_error());
            }
            let raw = (saved & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT)) | ENABLE_VIRTUAL_TERMINAL_INPUT;
            if SetConsoleMode(handle, raw) == 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(RawInput { handle, saved })
    }
}

impl Drop for RawInput {
    fn drop(&mut self) {
        unsafe { SetConsoleMode(self.handle, self.saved) };
    }
}

/// Unix seconds to local calendar time, using Windows' time-zone rules.
pub fn local(t: i64) -> Option<crate::time::Local> {
    // FILETIME counts 100 ns ticks since 1601-01-01.
    let ticks = (t + 11_644_473_600) as u64 * 10_000_000;
    let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    unsafe {
        let mut utc: SYSTEMTIME = std::mem::zeroed();
        let mut lt: SYSTEMTIME = std::mem::zeroed();
        if FileTimeToSystemTime(&ft, &mut utc) == 0 || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut lt) == 0 {
            return None;
        }
        Some(crate::time::Local {
            year: lt.wYear as i32,
            month: lt.wMonth as u32,
            day: lt.wDay as u32,
            hour: lt.wHour as u32,
            minute: lt.wMinute as u32,
            wday: lt.wDayOfWeek as u32,
        })
    }
}
