use layoutfix::{Direction, LayoutTable};
use std::io::Read;

fn main() {
    let mut dir = Direction::Auto;
    let mut use_system = false;
    let mut dump = false;
    let mut text_parts = Vec::new();

    // main.rs — в начало main(), до разбора аргументов:
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        #[cfg(windows)]
        std::process::exit(layoutfix::app::run());
        #[cfg(not(windows))]
        { eprintln!("трей-режим только под Windows"); std::process::exit(1); }
    }
    // дальше существующий CLI-код, но используй уже собранный `args`

    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--to-ru" => dir = Direction::ToRu,
            "--to-en" => dir = Direction::ToEn,
            "--swap" => dir = Direction::Swap,
            "--system" => use_system = true,
            "--dump-table" => dump = true,
            _ => text_parts.push(a),
        }
    }

    let table = if use_system {
        #[cfg(windows)]
        {
            layoutfix::win::build_from_system().unwrap_or_else(LayoutTable::builtin_ru_en)
        }
        #[cfg(not(windows))]
        {
            LayoutTable::builtin_ru_en()
        }
    } else {
        LayoutTable::builtin_ru_en()
    };

    if dump {
        let mut pairs: Vec<_> = table.en_to_ru.iter().collect();
        pairs.sort_by_key(|(a, _)| *a);
        for (a, b) in pairs {
            println!("{a} -> {b}");
        }
        return;
    }

    let text = if text_parts.is_empty() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        s.trim_end().to_string()
    } else {
        text_parts.join(" ")
    };

    println!("{}", table.convert(&text, dir));
}