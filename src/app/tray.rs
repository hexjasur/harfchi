//! Treydagi belgi, menyu va Ctrl+Alt+U.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{hook, settings, wide};

const WM_TRAY: u32 = WM_APP + 1;
const TOGGLE: usize = 1;
const AUTOSTART: usize = 2;
const EXCLUSIONS: usize = 3;
const EXIT: usize = 4;
const ABOUT: usize = 5;

const REPO: &str = env!("CARGO_PKG_REPOSITORY");

/// Explorer qayta ishga tushganda (yoki kech yonganda) keladigan xabar.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub unsafe fn create() -> HWND {
    let instance = GetModuleHandleW(null());
    let class = wide("HarfchiWindow");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(procedure);
    wc.hInstance = instance;
    wc.lpszClassName = class.as_ptr();
    RegisterClassW(&wc);
    TASKBAR_CREATED.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), Ordering::Relaxed);

    let window = CreateWindowExW(
        0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0,
        null_mut(), null_mut(), instance, null(),
    );
    RegisterHotKey(window, TOGGLE as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, u32::from(b'U'));
    show(window, NIM_ADD);
    window
}

unsafe fn data(window: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = std::mem::zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = window;
    data.uID = 1;
    data
}

unsafe fn show(window: HWND, action: u32) {
    let on = hook::ENABLED.load(Ordering::Relaxed);
    let mut data = data(window);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = WM_TRAY;
    data.hIcon = icon(on);
    let tip = if on { "Harfchi: yoqilgan (Ctrl+Alt+U)" } else { "Harfchi: o'chirilgan (Ctrl+Alt+U)" };
    for (slot, unit) in data.szTip.iter_mut().zip(wide(tip)) {
        *slot = unit;
    }
    Shell_NotifyIconW(action, &data);
    DestroyIcon(data.hIcon);
}

pub unsafe fn remove(window: HWND) {
    Shell_NotifyIconW(NIM_DELETE, &data(window));
}

pub unsafe fn error(window: HWND, text: &str) {
    MessageBoxW(window, wide(text).as_ptr(), wide("Harfchi").as_ptr(), MB_ICONERROR);
}

/// "Ş" harfli belgini ish paytida chizadi: yoqilganda ko'k, o'chirilganda kulrang.
unsafe fn icon(on: bool) -> HICON {
    const SIZE: i32 = 32;
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let color = CreateCompatibleBitmap(screen, SIZE, SIZE);
    let mask = CreateBitmap(SIZE, SIZE, 1, 1, null());
    let old = SelectObject(dc, color);

    // COLORREF tartibi: 0x00BBGGRR
    let brush = CreateSolidBrush(if on { 0x00E5_464F } else { 0x0080_8080 });
    let rect = RECT { left: 0, top: 0, right: SIZE, bottom: SIZE };
    FillRect(dc, &rect, brush);

    let font = CreateFontW(
        30, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0,
        ANTIALIASED_QUALITY as u32, 0, wide("Segoe UI").as_ptr(),
    );
    let old_font = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, 0x00FF_FFFF);
    let mut letter = rect;
    DrawTextW(dc, wide("Ş").as_ptr(), 1, &mut letter, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    // Niqob to'liq qora: belgi shaffof emas.
    SelectObject(dc, mask);
    PatBlt(dc, 0, 0, SIZE, SIZE, BLACKNESS);

    SelectObject(dc, old_font);
    SelectObject(dc, old);
    let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
    let icon = CreateIconIndirect(&info);

    DeleteObject(font);
    DeleteObject(brush);
    DeleteObject(color);
    DeleteObject(mask);
    DeleteDC(dc);
    ReleaseDC(null_mut(), screen);
    icon
}

unsafe fn menu(window: HWND) {
    let menu = CreatePopupMenu();
    let check = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
    let add = |flags: u32, id: usize, text: &str| {
        AppendMenuW(menu, flags, id, wide(text).as_ptr());
    };
    add(check(hook::ENABLED.load(Ordering::Relaxed)), TOGGLE, "Yoqilgan\tCtrl+Alt+U");
    add(check(settings::autostart_enabled()), AUTOSTART, "Windows bilan birga yonsin");
    add(MF_STRING, EXCLUSIONS, "Istisnolar ro'yxati...");
    add(MF_SEPARATOR, 0, "");
    add(MF_STRING, ABOUT, "Dastur haqida");
    add(MF_STRING, EXIT, "Chiqish");

    let mut point = POINT { x: 0, y: 0 };
    GetCursorPos(&mut point);
    SetForegroundWindow(window); // aks holda menyu tashqariga bosganda yopilmaydi
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, point.x, point.y, 0, window, null());
    DestroyMenu(menu);
}

unsafe fn about(window: HWND) {
    let text = format!(
        "Harfchi {}\n\
         Yangi o'zbek alifbosida tez yozish uchun.\n\n\
         Muallif: {}\n\
         Yil: 2026\n\
         Kod: {REPO}\n\n\
         GitHub sahifasini ochaymi?",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_AUTHORS"),
    );
    let answer = MessageBoxW(
        window, wide(&text).as_ptr(), wide("Dastur haqida").as_ptr(),
        MB_YESNO | MB_ICONINFORMATION | MB_DEFBUTTON2 | MB_SETFOREGROUND,
    );
    if answer == IDYES {
        ShellExecuteW(window, wide("open").as_ptr(), wide(REPO).as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

unsafe fn command(window: HWND, id: usize) {
    match id {
        TOGGLE => {
            hook::ENABLED.fetch_xor(true, Ordering::Relaxed);
            hook::reset();
            show(window, NIM_MODIFY);
        }
        AUTOSTART => settings::set_autostart(!settings::autostart_enabled()),
        EXCLUSIONS => {
            let file = format!("\"{}\"", settings::exclude_file().display());
            ShellExecuteW(
                window, wide("open").as_ptr(), wide("notepad.exe").as_ptr(),
                wide(&file).as_ptr(), null(), SW_SHOWNORMAL,
            );
        }
        ABOUT => about(window),
        EXIT => PostQuitMessage(0),
        _ => {}
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_TRAY if matches!(lparam as u32, WM_LBUTTONUP) => command(window, TOGGLE),
        WM_TRAY if matches!(lparam as u32, WM_RBUTTONUP) => menu(window),
        WM_COMMAND => command(window, wparam & 0xFFFF),
        WM_HOTKEY => command(window, TOGGLE),
        m if m == TASKBAR_CREATED.load(Ordering::Relaxed) => show(window, NIM_ADD),
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}
