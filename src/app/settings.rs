//! Istisnolar ro'yxati (matn fayli) va avtoyuklash (registr).

use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{CloseHandle, HWND};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

use super::wide;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP: &str = "Harfchi";

const DEFAULT_EXCLUDED: &str = "\
# Har qatorda bitta dastur. Bu dasturlarda harflar o'girilmaydi.
Code.exe
Cursor.exe
devenv.exe
idea64.exe
webstorm64.exe
phpstorm64.exe
pycharm64.exe
rustrover64.exe
studio64.exe
WindowsTerminal.exe
cmd.exe
powershell.exe
pwsh.exe
conhost.exe
# Brauzerlar (ularda ham o'girilsin desangiz, qatorni o'chiring)
chrome.exe
msedge.exe
firefox.exe
brave.exe
opera.exe
browser.exe
";

pub fn exclude_file() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    base.join(APP).join("istisnolar.txt")
}

/// Birinchi ishga tushishda ro'yxatni yaratadi va avtoyuklashni yoqadi.
pub fn first_run() {
    let file = exclude_file();
    if file.exists() {
        // Ilova boshqa papkaga ko'chirilgan bo'lsa, avtoyuklash yo'lini yangilaymiz.
        if autostart_enabled() {
            set_autostart(true);
        }
        return;
    }
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(file, DEFAULT_EXCLUDED);
    set_autostart(true);
}

pub unsafe fn is_excluded(window: HWND) -> bool {
    let Some(name) = process_name(window) else { return false };
    let list = std::fs::read_to_string(exclude_file()).unwrap_or_else(|_| DEFAULT_EXCLUDED.into());
    list.lines()
        .map(|line| line.trim().trim_start_matches('\u{feff}'))
        .any(|line| !line.starts_with('#') && line.eq_ignore_ascii_case(&name))
}

unsafe fn process_name(window: HWND) -> Option<String> {
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return None;
    }
    let mut buffer = [0u16; 1024];
    let mut len = buffer.len() as u32;
    let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut len);
    CloseHandle(process);
    if ok == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buffer[..len as usize]);
    path.rsplit('\\').next().map(str::to_owned)
}

pub fn autostart_enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(APP).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == 0
    }
}

pub fn set_autostart(on: bool) {
    unsafe {
        let mut key: HKEY = null_mut();
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            0,
            null(),
            0,
            KEY_SET_VALUE,
            null(),
            &mut key,
            null_mut(),
        );
        if status != 0 {
            return;
        }
        if !on {
            RegDeleteValueW(key, wide(APP).as_ptr());
        } else if let Ok(exe) = std::env::current_exe() {
            let value = wide(&format!("\"{}\"", exe.display()));
            RegSetValueExW(
                key,
                wide(APP).as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            );
        }
        RegCloseKey(key);
    }
}
