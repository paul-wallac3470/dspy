//! Windows registry read helpers for Dspy.

pub const APP_KEY: &str = "Software\\Dspy\\Dspy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dspy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dspy") },
        RegValue { name: "Version",     value: String::from("v2.8.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dspy") },
        RegValue { name: "Publisher",       value: String::from("Dspy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dspy\\uninstall.exe\"") },
    ]
}
