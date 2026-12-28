#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use layoutfix::{Direction, LayoutTable};
use std::io::{Read, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        #[cfg(windows)]
        std::process::exit(layoutfix::app::run());
        #[cfg(not(windows))]
        { eprintln!("трей-режим только под Windows"); std::process::exit(1); }
    }

    // GUI-подсистема не имеет stdout — возвращаем консоль родителя для CLI-режима.
    #[cfg(windows)]
    unsafe { layoutfix::ffi::AttachConsole(layoutfix::ffi::ATTACH_PARENT_PROCESS); }

    let mut dir = Direction::Auto;
    let mut use_system = false;
    let mut dump = false;
    let mut text_parts = Vec::new();
    for a in &args {
        match a.as_str() {
            "--to-ru" => dir = Direction::ToRu,
            "--to-en" => dir = Direction::ToEn,
            "--system" => use_system = true,
            "--dump-table" => dump = true,
            _ => text_parts.push(a.clone()),
        }
    }

    let table = if use_system {
        #[cfg(windows)]
        { layoutfix::win::build_from_system().unwrap_or_else(LayoutTable::builtin_ru_en) }
        #[cfg(not(windows))]
        { LayoutTable::builtin_ru_en() }
    } else {
        LayoutTable::builtin_ru_en()
    };

    #[cfg(windows)]
    let mut out: Box<dyn Write> = match std::fs::OpenOptions::new().write(true).open("CONOUT$") {
        Ok(f) => Box::new(f),
        Err(_) => Box::new(std::io::stdout()),
    };
    #[cfg(not(windows))]
    let mut out: Box<dyn Write> = Box::new(std::io::stdout());

    if dump {
        let mut pairs: Vec<_> = table.en_to_ru.iter().collect();
        pairs.sort_by_key(|(a, _)| *a);
        for (a, b) in pairs { let _ = writeln!(out, "{a} -> {b}"); }
        return;
    }

    let text = if text_parts.is_empty() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        s.trim_end().to_string()
    } else { text_parts.join(" ") };

    let _ = writeln!(out, "{}", table.convert(&text, dir));
}