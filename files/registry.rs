//! Windows registry read helpers for Copilot Instructions.

pub const APP_KEY: &str = "Software\\Copilot\\Copilot Instructions";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Copilot Instructions";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Copilot Instructions") },
        RegValue { name: "Version",     value: String::from("v1.6.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Copilot Instructions") },
        RegValue { name: "Publisher",       value: String::from("Copilot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Copilot Instructions\\uninstall.exe\"") },
    ]
}
