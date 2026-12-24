mod hook;
mod settings;
mod tray;

use std::ptr::null;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, TranslateMessage, MSG};

/// UTF-16, oxirida nol.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn run() {
    unsafe {
        // Ikkinchi nusxa harflarni ikki marta o'girib yubormasin.
        CreateMutexW(null(), 0, wide("Harfchi.SingleInstance").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }

        settings::first_run();
        let window = tray::create();
        if !hook::install() {
            tray::error(window, "Klaviaturani kuzatib bo'lmadi.");
            return;
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        tray::remove(window);
    }
}
