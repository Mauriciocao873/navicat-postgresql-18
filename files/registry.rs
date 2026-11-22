//! Windows registry read helpers for Navicat Postgresql 18.

pub const APP_KEY: &str = "Software\\Navicat\\Navicat Postgresql 18";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Navicat Postgresql 18";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Navicat Postgresql 18") },
        RegValue { name: "Version",     value: String::from("v3.6.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Navicat Postgresql 18") },
        RegValue { name: "Publisher",       value: String::from("Navicat") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Navicat Postgresql 18\\uninstall.exe\"") },
    ]
}
