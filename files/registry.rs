//! Windows registry read helpers for Privateinternetaccess Business.

pub const APP_KEY: &str = "Software\\Privateinternetaccess\\Privateinternetaccess Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Privateinternetaccess Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Privateinternetaccess Business") },
        RegValue { name: "Version",     value: String::from("v4.6.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Privateinternetaccess Business") },
        RegValue { name: "Publisher",       value: String::from("Privateinternetaccess") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Privateinternetaccess Business\\uninstall.exe\"") },
    ]
}
