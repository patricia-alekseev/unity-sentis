//! Windows registry read helpers for Unity Sentis.

pub const APP_KEY: &str = "Software\\Unity\\Unity Sentis";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unity Sentis";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unity Sentis") },
        RegValue { name: "Version",     value: String::from("v1.2.0") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unity Sentis") },
        RegValue { name: "Publisher",       value: String::from("Unity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unity Sentis\\uninstall.exe\"") },
    ]
}
