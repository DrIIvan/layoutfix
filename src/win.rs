#![cfg(windows)]
//! Построитель таблицы из установленных раскладок Windows.
//! Для каждой виртуальной клавиши × {без Shift, с Shift} спрашиваем у ОС,
//! какой символ она даёт в EN и в RU. Пары различающихся символов = таблица.

use crate::table::LayoutTable;
use std::ptr;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayoutList, MapVirtualKeyExW, ToUnicodeEx, HKL, MAPVK_VK_TO_VSC, VK_SHIFT,
};

const LANG_EN: u32 = 0x0409;
const LANG_RU: u32 = 0x0419;

pub fn find_hkl(lang: u32) -> Option<HKL> {
    unsafe {
        // В 0.58 один аргумент: None = узнать количество, Some(&mut [HKL]) = заполнить.
        let n = GetKeyboardLayoutList(None);
        if n <= 0 {
            return None;
        }
        let mut list = vec![HKL(ptr::null_mut()); n as usize];
        let got = GetKeyboardLayoutList(Some(&mut list));
        list.into_iter()
            .take(got as usize)
            .find(|h| (h.0 as usize & 0xFFFF) as u32 == lang)
    }
}

fn char_for(vk: u32, shift: bool, hkl: HKL) -> Option<char> {
    unsafe {
        let sc = MapVirtualKeyExW(vk, MAPVK_VK_TO_VSC, hkl);
        let mut state = [0u8; 256];
        if shift {
            state[VK_SHIFT.0 as usize] = 0x80;
        }
        let mut buf = [0u16; 8];
        // lpkeystate в 0.58 — &[u8; 256], не сырой указатель.
        // wFlags = 1: не менять состояние клавиатуры.
        // Второй вызов сбрасывает буфер dead-key.
        let n = ToUnicodeEx(vk, sc, &state, &mut buf, 1, hkl);
        let _ = ToUnicodeEx(vk, sc, &state, &mut buf, 1, hkl);
        if n == 1 {
            char::from_u32(buf[0] as u32)
        } else {
            None
        }
    }
}

pub fn build_from_system() -> Option<LayoutTable> {
    let en = find_hkl(LANG_EN)?;
    let ru = find_hkl(LANG_RU)?;
    let mut pairs = Vec::new();
    for vk in 0x08u32..=0xFE {
        for shift in [false, true] {
            if let (Some(a), Some(b)) = (char_for(vk, shift, en), char_for(vk, shift, ru)) {
                if a != b {
                    pairs.push((a, b));
                }
            }
        }
    }
    if pairs.is_empty() {
        None
    } else {
        Some(LayoutTable::from_pairs(&pairs))
    }
}