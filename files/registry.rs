//! Windows registry read helpers for Jing Portable.

pub const APP_KEY: &str = "Software\\Jing\\Jing Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Jing Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Jing Portable") },
        RegValue { name: "Version",     value: String::from("v2.7.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Jing Portable") },
        RegValue { name: "Publisher",       value: String::from("Jing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Jing Portable\\uninstall.exe\"") },
    ]
}
