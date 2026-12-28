use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub auto_switch: bool,
    pub double_tap_ms: u64,
    pub exclusions: Vec<String>,
    pub autostart: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_switch: true,
            double_tap_ms: 300,
            // Консоли исключены сразу: наш Ctrl+C иначе убивает процесс (STATUS_CONTROL_C_EXIT).
            exclusions: ["powershell.exe", "pwsh.exe", "cmd.exe", "windowsterminal.exe", "openconsole.exe", "conhost.exe"]
                .iter().map(|s| s.to_string()).collect(),
            autostart: false,
        }
    }
}

impl Config {
    /// Чистая функция: разбираем строго свой формат, при любой ошибке — дефолты.
    pub fn parse(s: &str) -> Config {
        let d = Config::default();
        let v: Value = match serde_json::from_str(s) { Ok(v) => v, Err(_) => return d };
        let exclusions = v.get("exclusions").and_then(|x| x.as_array()).map(|a| {
            a.iter().filter_map(|x| x.as_str())
                .map(|s| s.trim().to_lowercase())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        }).unwrap_or_else(|| d.exclusions.clone());
        Config {
            auto_switch: v.get("auto_switch").and_then(|x| x.as_bool()).unwrap_or(d.auto_switch),
            double_tap_ms: v.get("double_tap_ms").and_then(|x| x.as_u64())
                .filter(|n| (50..=2000).contains(n)).unwrap_or(d.double_tap_ms),
            exclusions,
            autostart: v.get("autostart").and_then(|x| x.as_bool()).unwrap_or(d.autostart),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&json!({
            "auto_switch": self.auto_switch,
            "double_tap_ms": self.double_tap_ms,
            "exclusions": self.exclusions,
            "autostart": self.autostart,
        })).unwrap_or_default()
    }

    pub fn path() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        Some(exe.parent()?.join("config.json"))
    }

    pub fn load() -> Config {
        match Self::path().and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(s) => Self::parse(&s),
            None => Config::default(),
        }
    }

    pub fn save(&self) {
        if let Some(p) = Self::path() { let _ = std::fs::write(p, self.to_json()); }
    }

    pub fn is_excluded(&self, exe: &str) -> bool {
        let e = exe.to_lowercase();
        self.exclusions.iter().any(|x| *x == e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn мусор_даёт_дефолты() {
        assert_eq!(Config::parse("{ не json"), Config::default());
        assert_eq!(Config::parse(""), Config::default());
    }
    #[test] fn отсутствующие_поля_дают_дефолты() {
        assert_eq!(Config::parse("{}"), Config::default());
        let c = Config::parse(r#"{"auto_switch":false}"#);
        assert!(!c.auto_switch);
        assert_eq!(c.double_tap_ms, 300);
    }
    #[test] fn круговой_прогон() {
        let c = Config { auto_switch: false, double_tap_ms: 250, exclusions: vec!["game.exe".into()], autostart: true };
        assert_eq!(Config::parse(&c.to_json()), c);
    }
    #[test] fn пороги_и_регистр() {
        assert_eq!(Config::parse(r#"{"double_tap_ms":5}"#).double_tap_ms, 300);
        assert_eq!(Config::parse(r#"{"double_tap_ms":99999}"#).double_tap_ms, 300);
        assert_eq!(Config::parse(r#"{"double_tap_ms":200}"#).double_tap_ms, 200);
        let c = Config::parse(r#"{"exclusions":["  GAME.EXE  ",""]}"#);
        assert_eq!(c.exclusions, vec!["game.exe".to_string()]);
    }
    #[test] fn исключения_по_имени() {
        let c = Config::default();
        assert!(c.is_excluded("PowerShell.exe"));
        assert!(!c.is_excluded("notepad.exe"));
    }
}