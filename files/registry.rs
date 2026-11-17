//! Windows registry read helpers for Valorant Cosmetic Helper.

pub const APP_KEY: &str = "Software\\Valorant\\Valorant Cosmetic Helper";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valorant Cosmetic Helper";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valorant Cosmetic Helper") },
        RegValue { name: "Version",     value: String::from("v2.0.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valorant Cosmetic Helper") },
        RegValue { name: "Publisher",       value: String::from("Valorant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valorant Cosmetic Helper\\uninstall.exe\"") },
    ]
}
