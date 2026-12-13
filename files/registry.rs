//! Windows registry read helpers for Royal Render.

pub const APP_KEY: &str = "Software\\Royal\\Royal Render";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Royal Render";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Royal Render") },
        RegValue { name: "Version",     value: String::from("v1.6.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Royal Render") },
        RegValue { name: "Publisher",       value: String::from("Royal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Royal Render\\uninstall.exe\"") },
    ]
}
