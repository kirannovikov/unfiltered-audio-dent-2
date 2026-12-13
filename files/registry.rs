//! Windows registry read helpers for Unfiltered Audio Dent 2.

pub const APP_KEY: &str = "Software\\Unfiltered\\Unfiltered Audio Dent 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unfiltered Audio Dent 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unfiltered Audio Dent 2") },
        RegValue { name: "Version",     value: String::from("v2.3.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unfiltered Audio Dent 2") },
        RegValue { name: "Publisher",       value: String::from("Unfiltered") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unfiltered Audio Dent 2\\uninstall.exe\"") },
    ]
}
