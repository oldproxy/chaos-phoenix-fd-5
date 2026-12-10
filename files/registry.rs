//! Windows registry read helpers for Chaos Phoenix Fd 5.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos Phoenix Fd 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos Phoenix Fd 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos Phoenix Fd 5") },
        RegValue { name: "Version",     value: String::from("v1.7.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos Phoenix Fd 5") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos Phoenix Fd 5\\uninstall.exe\"") },
    ]
}
