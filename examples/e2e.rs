//! Uchdan-uchga sinov: harfchi.exe ishlab turganda shu dasturni ishga tushiring.
//! Oyna ochadi, haqiqiy tugma bosishlarini yuboradi va natijani tekshiradi.

#[cfg(windows)]
fn main() {
    use std::{ptr::null, ptr::null_mut, time::Duration, time::Instant};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    unsafe fn pump(ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        let mut msg: MSG = std::mem::zeroed();
        while Instant::now() < end {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    unsafe fn key(vk: u16, up: bool) {
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: MapVirtualKeyW(vk as u32, 0) as u16,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }

    // Katta harf = Shift bilan, '<' = Backspace.
    unsafe fn type_keys(text: &str) {
        for c in text.chars() {
            let (vk, shift) = match c {
                'a'..='z' => (c.to_ascii_uppercase() as u16, false),
                'A'..='Z' => (c as u16, true),
                ' ' => (VK_SPACE, false),
                '\'' => (VK_OEM_7, false),
                '<' => (VK_BACK, false),
                _ => panic!("noma'lum belgi: {c}"),
            };
            if shift {
                key(VK_SHIFT, false);
            }
            key(vk, false);
            key(vk, true);
            if shift {
                key(VK_SHIFT, true);
            }
            pump(40);
        }
    }

    unsafe {
        let edit = CreateWindowExW(
            0, wide("EDIT").as_ptr(), null(), WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            0, 0, 500, 100, null_mut(), null_mut(), null_mut(), null(),
        );
        SetForegroundWindow(edit);
        SetFocus(edit);
        pump(500);

        let mut failed = 0;
        for (typed, expected) in [
            ("shahar choy", "şahar çoy"),
            ("o'zbek tog'", "özbek toğ"),
            ("Shox CHOY", "Şox ÇOY"),
            ("sh<", "sh"),
            ("Ish<oq", "Ishoq"),
            ("ma'no", "ma'no"),
        ] {
            SetWindowTextW(edit, wide("").as_ptr());
            type_keys(" ");
            SetWindowTextW(edit, wide("").as_ptr());
            type_keys(typed);
            pump(200);
            let mut buffer = [0u16; 128];
            let n = GetWindowTextW(edit, buffer.as_mut_ptr(), 128);
            let got = String::from_utf16_lossy(&buffer[..n as usize]);
            let ok = got == expected;
            failed += i32::from(!ok);
            println!("{} {typed:?} -> {got:?} (kutilgan {expected:?})", if ok { "OK  " } else { "XATO" });
        }
        std::process::exit(failed);
    }
}

#[cfg(not(windows))]
fn main() {}
