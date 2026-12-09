//! Windows registry read helpers for Leica Captivate.

pub const APP_KEY: &str = "Software\\Leica\\Leica Captivate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Leica Captivate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Leica Captivate") },
        RegValue { name: "Version",     value: String::from("v4.1.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Leica Captivate") },
        RegValue { name: "Publisher",       value: String::from("Leica") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Leica Captivate\\uninstall.exe\"") },
    ]
}
