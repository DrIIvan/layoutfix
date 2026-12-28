#![cfg(windows)]
//! Автозапуск через HKCU\Run — без админа, без установщика.
use crate::ffi::*;
use std::ptr;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "LayoutFix";

pub fn set(enabled: bool) -> bool {
    unsafe {
        let sub = wide(RUN_KEY);
        let name = wide(VALUE_NAME);
        let mut key: HKEY = ptr::null_mut();
        if RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, ptr::null(), 0,
                           KEY_SET_VALUE | KEY_QUERY_VALUE, ptr::null_mut(), &mut key, ptr::null_mut()) != 0 { return false; }
        let ok = if enabled {
            let exe = match std::env::current_exe() { Ok(p) => p, Err(_) => { RegCloseKey(key); return false; } };
            let cmd = wide(&format!("\"{}\"", exe.display()));
            let bytes = std::slice::from_raw_parts(cmd.as_ptr() as *const u8, cmd.len() * 2);
            RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, bytes.as_ptr(), bytes.len() as u32) == 0
        } else {
            let r = RegDeleteValueW(key, name.as_ptr());
            r == 0 || r == 2 // 2 = ERROR_FILE_NOT_FOUND: уже удалён
        };
        RegCloseKey(key);
        ok
    }
}

pub fn is_enabled() -> bool {
    unsafe {
        let sub = wide(RUN_KEY);
        let name = wide(VALUE_NAME);
        let mut key: HKEY = ptr::null_mut();
        if RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, ptr::null(), 0,
                           KEY_QUERY_VALUE, ptr::null_mut(), &mut key, ptr::null_mut()) != 0 { return false; }
        let mut ty = 0u32; let mut cb = 0u32;
        let r = RegQueryValueExW(key, name.as_ptr(), ptr::null_mut(), &mut ty, ptr::null_mut(), &mut cb);
        RegCloseKey(key);
        r == 0 && ty == REG_SZ && cb > 0
    }
}