//! Windows registry read helpers for Honeyhive.

pub const APP_KEY: &str = "Software\\Honeyhive\\Honeyhive";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Honeyhive";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Honeyhive") },
        RegValue { name: "Version",     value: String::from("v2.7.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Honeyhive") },
        RegValue { name: "Publisher",       value: String::from("Honeyhive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Honeyhive\\uninstall.exe\"") },
    ]
}
