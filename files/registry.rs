//! Windows registry read helpers for Initial Audio Heatup 3.

pub const APP_KEY: &str = "Software\\Initial\\Initial Audio Heatup 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Initial Audio Heatup 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Initial Audio Heatup 3") },
        RegValue { name: "Version",     value: String::from("v1.0.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Initial Audio Heatup 3") },
        RegValue { name: "Publisher",       value: String::from("Initial") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Initial Audio Heatup 3\\uninstall.exe\"") },
    ]
}
