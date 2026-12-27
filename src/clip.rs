#![cfg(windows)]
use crate::ffi::*;
use std::ptr;

unsafe fn open() -> bool {
    for _ in 0..20 {
        if OpenClipboard(ptr::null_mut()) != 0 { return true; }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

pub fn get_text() -> Option<String> {
    unsafe {
        if !open() { return None; }
        let h = GetClipboardData(CF_UNICODETEXT);
        let out = if h.is_null() { None } else {
            let p = GlobalLock(h) as *const u16;
            if p.is_null() { None } else {
                let mut n = 0; while *p.add(n) != 0 { n += 1; }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                GlobalUnlock(h); Some(s)
            }
        };
        CloseClipboard(); out
    }
}

pub fn set_text(s: &str) -> bool {
    unsafe {
        if !open() { return false; }
        let w = wide(s);
        let h = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2);
        if h.is_null() { CloseClipboard(); return false; }
        let p = GlobalLock(h) as *mut u16;
        if p.is_null() { GlobalFree(h); CloseClipboard(); return false; }
        ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
        GlobalUnlock(h);
        EmptyClipboard();
        let ok = !SetClipboardData(CF_UNICODETEXT, h).is_null();
        if !ok { GlobalFree(h); }
        CloseClipboard(); ok
    }
}

pub fn has_text() -> bool { unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) != 0 } }

pub fn empty() -> bool {
    unsafe { if open() { let r = EmptyClipboard() != 0; CloseClipboard(); r } else { false } }
}