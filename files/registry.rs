//! Windows registry read helpers for Proteus Design Suite.

pub const APP_KEY: &str = "Software\\Proteus\\Proteus Design Suite";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Proteus Design Suite";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Proteus Design Suite") },
        RegValue { name: "Version",     value: String::from("v1.2.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Proteus Design Suite") },
        RegValue { name: "Publisher",       value: String::from("Proteus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Proteus Design Suite\\uninstall.exe\"") },
    ]
}
