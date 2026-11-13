//! Windows registry read helpers for Privateinternetaccess Pro.

pub const APP_KEY: &str = "Software\\Privateinternetaccess\\Privateinternetaccess Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Privateinternetaccess Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Privateinternetaccess Pro") },
        RegValue { name: "Version",     value: String::from("v2.7.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Privateinternetaccess Pro") },
        RegValue { name: "Publisher",       value: String::from("Privateinternetaccess") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Privateinternetaccess Pro\\uninstall.exe\"") },
    ]
}
