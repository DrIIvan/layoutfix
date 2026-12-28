#![cfg(windows)]
use crate::ffi::*;

/// Стрелки и навигация — «расширенные» клавиши. Без KEYEVENTF_EXTENDEDKEY
/// SendInput подставляет скан-код нампада (0x4B вместо 0xE04B),
/// и приложение не видит настоящую стрелку.
fn is_extended(vk: u16) -> bool {
    matches!(vk,
        0x21..=0x28      // PgUp PgDn End Home Left Up Right Down
        | 0x2D | 0x2E    // Insert Delete
        | 0x5B | 0x5C    // LWin RWin
        | 0x6F           // Numpad Divide
        | 0xA3 | 0xA5    // RCtrl RAlt
    )
}

fn input(vk: u16, up: bool) -> INPUT {
    let mut flags = if up { KEYEVENTF_KEYUP } else { 0 };
    if is_extended(vk) { flags |= KEYEVENTF_EXTENDEDKEY; }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: INJECT_MAGIC } } }
}

pub fn combo(mods: &[u16], key: u16) -> u32 {
    let mut v = Vec::new();
    for &m in mods { v.push(input(m, false)); }
    v.push(input(key, false)); v.push(input(key, true));
    for &m in mods.iter().rev() { v.push(input(m, true)); }
    unsafe { SendInput(v.len() as u32, v.as_mut_ptr(), std::mem::size_of::<INPUT>() as i32) }
}

pub fn tap_mods(mods: &[u16]) -> u32 {
    let mut v = Vec::new();
    for &m in mods { v.push(input(m, false)); }
    for &m in mods.iter().rev() { v.push(input(m, true)); }
    unsafe { SendInput(v.len() as u32, v.as_mut_ptr(), std::mem::size_of::<INPUT>() as i32) }
}