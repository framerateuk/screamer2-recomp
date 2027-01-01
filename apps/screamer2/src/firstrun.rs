//! Message boxes (the program has no console in release builds): what is missing when no game is
//! found beside the program, and argument errors.

use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MessageBoxW};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Show a message box.
pub fn message(text: &str, error: bool) {
    let (t, c) = (wide(text), wide(crate::NAME));
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), MB_OK | if error { MB_ICONERROR } else { MB_ICONINFORMATION }) };
}
