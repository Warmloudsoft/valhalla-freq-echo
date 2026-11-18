//! Windows registry read helpers for Valhalla Freq Echo.

pub const APP_KEY: &str = "Software\\Valhalla\\Valhalla Freq Echo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valhalla Freq Echo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valhalla Freq Echo") },
        RegValue { name: "Version",     value: String::from("v1.2.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valhalla Freq Echo") },
        RegValue { name: "Publisher",       value: String::from("Valhalla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valhalla Freq Echo\\uninstall.exe\"") },
    ]
}
