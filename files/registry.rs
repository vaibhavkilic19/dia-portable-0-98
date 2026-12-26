//! Windows registry read helpers for Dia Portable 0 98.

pub const APP_KEY: &str = "Software\\Dia\\Dia Portable 0 98";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dia Portable 0 98";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dia Portable 0 98") },
        RegValue { name: "Version",     value: String::from("v3.6.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dia Portable 0 98") },
        RegValue { name: "Publisher",       value: String::from("Dia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dia Portable 0 98\\uninstall.exe\"") },
    ]
}
