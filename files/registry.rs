//! Windows registry read helpers for Devolutions Remote Desktop Manager.

pub const APP_KEY: &str = "Software\\Devolutions\\Devolutions Remote Desktop Manager";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Devolutions Remote Desktop Manager";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Devolutions Remote Desktop Manager") },
        RegValue { name: "Version",     value: String::from("v1.7.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Devolutions Remote Desktop Manager") },
        RegValue { name: "Publisher",       value: String::from("Devolutions") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Devolutions Remote Desktop Manager\\uninstall.exe\"") },
    ]
}
