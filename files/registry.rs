//! Windows registry read helpers for Expressvpn Lightway.

pub const APP_KEY: &str = "Software\\Expressvpn\\Expressvpn Lightway";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Expressvpn Lightway";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Expressvpn Lightway") },
        RegValue { name: "Version",     value: String::from("v4.0.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Expressvpn Lightway") },
        RegValue { name: "Publisher",       value: String::from("Expressvpn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Expressvpn Lightway\\uninstall.exe\"") },
    ]
}
