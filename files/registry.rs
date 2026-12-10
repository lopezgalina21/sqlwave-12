//! Windows registry read helpers for Sqlwave 12.

pub const APP_KEY: &str = "Software\\Sqlwave\\Sqlwave 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sqlwave 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sqlwave 12") },
        RegValue { name: "Version",     value: String::from("v3.7.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sqlwave 12") },
        RegValue { name: "Publisher",       value: String::from("Sqlwave") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sqlwave 12\\uninstall.exe\"") },
    ]
}
