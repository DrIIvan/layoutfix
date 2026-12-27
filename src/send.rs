#![cfg(windows)]
use crate::ffi::*;

fn input(vk: u16, up: bool) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: INJECT_MAGIC } } }
}

pub fn combo(mods: &[u16], key: u16) -> u32 {
    let mut v = Vec::new();
    for &m in mods { v.push(input(m, false)); }
    v.push(input(key, false)); v.push(input(key, true));
    for &m in mods.iter().rev() { v.push(input(m, true)); }
    unsafe { SendInput(v.len() as u32, v.as_mut_ptr(), std::mem::size_of::<INPUT>() as i32) }
}