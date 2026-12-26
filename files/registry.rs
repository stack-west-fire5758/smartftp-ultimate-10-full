//! Windows registry read helpers for Smartftp Ultimate 10 Full.

pub const APP_KEY: &str = "Software\\Smartftp\\Smartftp Ultimate 10 Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Smartftp Ultimate 10 Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Smartftp Ultimate 10 Full") },
        RegValue { name: "Version",     value: String::from("v1.0.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Smartftp Ultimate 10 Full") },
        RegValue { name: "Publisher",       value: String::from("Smartftp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Smartftp Ultimate 10 Full\\uninstall.exe\"") },
    ]
}
