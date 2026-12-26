//! Windows registry read helpers for Icloud For Windows 16.

pub const APP_KEY: &str = "Software\\Icloud\\Icloud For Windows 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Icloud For Windows 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Icloud For Windows 16") },
        RegValue { name: "Version",     value: String::from("v1.3.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Icloud For Windows 16") },
        RegValue { name: "Publisher",       value: String::from("Icloud") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Icloud For Windows 16\\uninstall.exe\"") },
    ]
}
