//! Windows registry read helpers for Arcade Ai.

pub const APP_KEY: &str = "Software\\Arcade\\Arcade Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arcade Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arcade Ai") },
        RegValue { name: "Version",     value: String::from("v1.4.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arcade Ai") },
        RegValue { name: "Publisher",       value: String::from("Arcade") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arcade Ai\\uninstall.exe\"") },
    ]
}
