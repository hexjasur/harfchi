//! Past darajali klaviatura va sichqoncha ilgaklari.

use std::cell::RefCell;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use harfchi::engine::{Edit, Engine, Key};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::settings;

pub static ENABLED: AtomicBool = AtomicBool::new(true);

/// O'zimiz yuborgan tugmalarni tanib olish belgisi.
const OURS: usize = 0x4841_5246;

struct State {
    engine: Engine,
    window: isize,
    excluded: bool,
}

// Ikkala ilgak ham bitta (asosiy) oqimda chaqiriladi.
thread_local! {
    static STATE: RefCell<State> =
        const { RefCell::new(State { engine: Engine::new(), window: 0, excluded: false }) };
}

pub fn reset() {
    STATE.with_borrow_mut(|s| {
        s.engine.reset();
        s.window = 0;
    });
}

pub unsafe fn install() -> bool {
    let module = GetModuleHandleW(std::ptr::null());
    !SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0).is_null()
        && !SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0).is_null()
}

unsafe extern "system" fn mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Sichqoncha bosilsa kursor joyi o'zgargan bo'lishi mumkin.
    if code >= 0 && matches!(wparam as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        STATE.with_borrow_mut(|s| s.engine.reset());
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let event = &*(lparam as *const KBDLLHOOKSTRUCT);
        if event.dwExtraInfo != OURS {
            if let Some(edit) = handle(event) {
                send(&edit);
                return 1; // asl tugma dasturga bormaydi
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe fn handle(event: &KBDLLHOOKSTRUCT) -> Option<Edit> {
    let window = GetForegroundWindow();
    STATE.with_borrow_mut(|s| {
        if s.window != window as isize {
            s.window = window as isize;
            s.excluded = settings::is_excluded(window);
            s.engine.reset();
        }
        if !ENABLED.load(Ordering::Relaxed) || s.excluded {
            s.engine.reset();
            return None;
        }
        let key = read_key(event, window)?;
        s.engine.press(key)
    })
}

/// `None`: matnga ta'siri yo'q tugma (Shift, CapsLock va h.k.).
unsafe fn read_key(event: &KBDLLHOOKSTRUCT, window: windows_sys::Win32::Foundation::HWND) -> Option<Key> {
    let vk = event.vkCode as u16;
    if matches!(
        vk,
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CAPITAL | VK_CONTROL | VK_LCONTROL | VK_RCONTROL
            | VK_MENU | VK_LMENU | VK_RMENU
    ) {
        return None;
    }
    let down = |key: u16| GetAsyncKeyState(key as i32) < 0;
    if down(VK_CONTROL) || down(VK_MENU) || down(VK_LWIN) || down(VK_RWIN) {
        return Some(Key::Other);
    }
    if vk == VK_BACK {
        return Some(Key::Backspace);
    }
    // Ekran klaviaturasi kabi vositalar belgini to'g'ridan-to'g'ri yuboradi.
    if vk == VK_PACKET {
        return Some(char::from_u32(event.scanCode).map_or(Key::Other, Key::Char));
    }

    let mut keys = [0u8; 256];
    if down(VK_SHIFT) {
        keys[VK_SHIFT as usize] = 0x80;
    }
    keys[VK_CAPITAL as usize] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;

    let layout = GetKeyboardLayout(GetWindowThreadProcessId(window, null_mut()));
    let mut buffer = [0u16; 4];
    // 4-bayroq: tizimdagi "dead key" holatini o'zgartirma.
    let n = ToUnicodeEx(event.vkCode, event.scanCode, keys.as_ptr(), buffer.as_mut_ptr(), 4, 4, layout);
    let ch = (n == 1).then(|| char::from_u32(buffer[0] as u32)).flatten();
    Some(match ch {
        Some(c) if !c.is_control() => Key::Char(c),
        _ => Key::Other,
    })
}

fn input(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: OURS },
        },
    }
}

unsafe fn send(edit: &Edit) {
    let mut inputs = Vec::new();
    for _ in 0..edit.erase {
        inputs.push(input(VK_BACK, 0, 0));
        inputs.push(input(VK_BACK, 0, KEYEVENTF_KEYUP));
    }
    for unit in edit.insert.encode_utf16() {
        inputs.push(input(0, unit, KEYEVENTF_UNICODE));
        inputs.push(input(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
}
