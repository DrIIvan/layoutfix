use std::io::Write;

pub fn on() -> bool { std::env::var_os("LAYOUTFIX_DEBUG").is_some() }

pub fn log(msg: &str) {
    if !on() { return; }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("layoutfix.log") {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        let _ = writeln!(f, "[{ms}] {msg}");
    }
}