//! Windows registry read helpers for Nitro Sign Premium.

pub const APP_KEY: &str = "Software\\Nitro\\Nitro Sign Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nitro Sign Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nitro Sign Premium") },
        RegValue { name: "Version",     value: String::from("v4.8.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nitro Sign Premium") },
        RegValue { name: "Publisher",       value: String::from("Nitro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nitro Sign Premium\\uninstall.exe\"") },
    ]
}
