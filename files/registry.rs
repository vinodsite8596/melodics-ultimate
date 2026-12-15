//! Windows registry read helpers for Melodics Ultimate.

pub const APP_KEY: &str = "Software\\Melodics\\Melodics Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Melodics Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Melodics Ultimate") },
        RegValue { name: "Version",     value: String::from("v4.6.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Melodics Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Melodics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Melodics Ultimate\\uninstall.exe\"") },
    ]
}
